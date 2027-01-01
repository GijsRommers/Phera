//! JSON object views. `json_encode($obj)` writes public properties unless
//! the object provides `JsonSerializable::jsonSerialize()`.

use phera_extension_api::value::Shared;

use phera_extension_api::{
    ArrayKey, Context, NativeError, Object, PhpArray, PropertyPurpose, Value,
};

use super::{Encoder, EncodingView, Error, Owner, Work, is_plain};
use crate::recursion::Serializing;

pub(super) const SERIALIZE: &str = "jsonSerialize";

/// What an object is written as.
pub(super) enum Opened {
    /// It is written, or waits on the encoder's stack.
    Written,
    /// What its `jsonSerialize()` returns.
    Serialized(Serializing),
    /// Its properties.
    Properties,
}

impl Encoder {
    /// Decides how `object` is written, and opens it when that is enough.
    pub(super) fn open(
        &mut self,
        context: &mut dyn Context,
        object: &Shared<Object>,
        level: usize,
    ) -> Result<Opened, NativeError> {
        if object.class.is_instance_of("JsonSerializable") {
            let Some(guard) = Serializing::start(context, object.clone()) else {
                self.failure(Error::Recursion);
                return Ok(Opened::Written);
            };
            context.nested_call(level + self.work.serializers(), self.output.len())?;
            return Ok(Opened::Serialized(guard));
        }
        if object.class.is_enum() {
            if let Some(value) = object.get(&ArrayKey::str("value")) {
                self.work.push(Work::value(value, level));
            } else {
                self.failure(Error::NonBackedEnum);
            }
            return Ok(Opened::Written);
        }
        Ok(Opened::Properties)
    }

    /// Opens what `jsonSerialize()` of `object` returned. `false` when that
    /// is the object itself, whose properties are written.
    pub(super) fn open_serialized(
        &mut self,
        object: &Shared<Object>,
        guard: Serializing,
        value: Value,
        level: usize,
    ) -> bool {
        if matches!(&*value.deref(), Value::Object(result) if Shared::ptr_eq(object, result)) {
            return false;
        }
        match &value {
            Value::Array(array) if is_plain(array) => self.encode_array_borrowed(array, level),
            Value::Array(_) | Value::Object(_) | Value::Reference(_) => {
                self.work.push_serialized(guard, value, level);
            }
            _ => self.primitive(&value),
        }
        true
    }

    /// Whether `object` is being written already, which is an error.
    pub(super) fn recurses(&mut self, object: &Shared<Object>) -> bool {
        let recurses = self.work.contains(Shared::as_ptr(object) as usize);
        if recurses {
            self.failure(Error::Recursion);
        }
        recurses
    }

    pub(super) async fn object(
        &mut self,
        context: &mut dyn Context,
        object: Shared<Object>,
        level: usize,
    ) -> Result<Option<EncodingView>, NativeError> {
        match self.open(context, &object, level)? {
            Opened::Written => return Ok(None),
            Opened::Serialized(guard) => {
                let value = context
                    .call_protocol_method(object.clone(), SERIALIZE, Vec::new())
                    .await?;
                if self.open_serialized(&object, guard, value, level) {
                    return Ok(None);
                }
            }
            Opened::Properties => {}
        }
        if self.recurses(&object) {
            return Ok(None);
        }
        if context.property_view_can_suspend(&object, PropertyPurpose::Json) {
            return Ok(Some(EncodingView { object, level }));
        }
        let properties = if context.property_view_runs_code(&object, PropertyPurpose::Json) {
            match context
                .property_view(object.clone(), PropertyPurpose::Json, "json_encode", &[])
                .await?
            {
                phera_extension_api::PropertyView::Snapshot(properties)
                | phera_extension_api::PropertyView::DebugInfo(properties) => properties,
                phera_extension_api::PropertyView::DebugSlots { slots, .. } => slots,
                phera_extension_api::PropertyView::Recursive => {
                    self.failure(Error::Recursion);
                    return Ok(None);
                }
            }
        } else {
            Shared::new(context.object_properties(&object, PropertyPurpose::Json)?)
        };
        self.object_entries(object, level, properties);
        Ok(None)
    }

    pub(super) fn object_entries(
        &mut self,
        object: Shared<Object>,
        level: usize,
        properties: Shared<PhpArray>,
    ) {
        self.container(Owner::Object(object, properties), true, level);
    }
}
