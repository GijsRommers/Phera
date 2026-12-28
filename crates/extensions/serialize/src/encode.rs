//! `serialize([$object, $object])` emits `r:2;` for the second object occurrence.

mod objects;
pub(crate) mod sequence;

use phera_extension_api::value::Shared;
use std::collections::HashMap;

use phera_extension_api::value::with_float_repr;
use phera_extension_api::{
    ArrayKey, Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, PropertyPurpose,
    PropertyView, PropertyViewContinuation, PropertyViewRequest, Value,
};
use phera_extension_api::{MethodEnv, NativeEnv};

use crate::wire::Writer;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Identity {
    Reference(usize),
    Object(usize),
}

struct Frame {
    entries: Shared<PhpArray>,
    position: usize,
    kind: Contents,
}

#[derive(Clone, Copy)]
enum Contents {
    Array,
    Object,
}

#[derive(Default)]
struct Encoder {
    output: Writer,
    frames: Vec<Frame>,
    slots: SerializationSlots,
    precision: Option<i32>,
    restore_slots: bool,
}

/// Serializable methods may call serialize() with the parent's slot table.
#[derive(Default)]
pub(crate) struct SerializationSlots {
    identities: HashMap<Identity, (usize, Value)>,
    count: usize,
}

/// Keep the same iterative writer and identity table. Until completion all
/// writes are private, so references, hooks and lazy views can retry safely.
pub(crate) fn quiet(env: &mut dyn MethodEnv, arguments: &[Option<Value>]) -> Option<Value> {
    let [Some(value)] = arguments else {
        return None;
    };
    if env.native().state().get::<SerializationSlots>().is_some() {
        return None;
    }
    let mut encoder = Encoder::default();
    let mut value = value.clone();
    loop {
        if value.is_reference() {
            return None;
        }
        if let Some(object) = encoder.value(env.native(), value).ok()? {
            let fields = env.plain_fields(&object)?;
            if !encoder.write_fields(env.native(), &object, &fields).ok()? {
                return None;
            }
        }
        let Some(next) = encoder.next_value(env.native()) else {
            break;
        };
        value = next;
    }
    Some(Value::from(encoder.output.finish()))
}

pub async fn serialize(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let Some(value) = arguments.first() else {
        return Err(NativeError::argument_count_error(
            "serialize() expects exactly 1 argument, 0 given",
        ));
    };
    let value = value.try_deref()?.clone();
    let inherited = context.state().take::<SerializationSlots>();
    let encoder = Encoder {
        restore_slots: inherited.is_some(),
        slots: inherited.unwrap_or_default(),
        ..Encoder::default()
    };
    encoder.write_value(context, Some(value)).await
}

/// Serializes a single value inline (without suspending for property views)
/// and returns its PHP wire bytes.
pub async fn encode_value(
    context: &mut dyn Context,
    value: &Value,
) -> Result<Vec<u8>, NativeError> {
    let value = value.try_deref()?.clone();
    let inherited = context.state().take::<SerializationSlots>();
    let mut encoder = Encoder {
        restore_slots: inherited.is_some(),
        slots: inherited.unwrap_or_default(),
        ..Encoder::default()
    };
    let result = encoder.write_values(context, value, Views::Inline).await;
    encoder.finish_step(context, result)?;
    encoder.restore_slots(context);
    Ok(encoder.output.finish())
}

struct PendingProperties {
    encoder: Encoder,
    object: Shared<Object>,
    names: Option<Shared<PhpArray>>,
}

impl PropertyViewContinuation for PendingProperties {
    fn resume(
        self: Box<Self>,
        context: &mut dyn Context,
        properties: Shared<PhpArray>,
    ) -> LocalFuture<'_, NativeResult> {
        Box::pin(async move {
            let Self {
                mut encoder,
                object,
                names,
            } = *self;
            let result = encoder
                .write_object_properties(context, &object, properties, names)
                .await;
            encoder.finish_step(context, result)?;
            encoder.precision = None;
            encoder.write_value(context, None).await
        })
    }

    fn abandon(mut self: Box<Self>, context: &mut dyn Context) {
        self.encoder.restore_slots(context);
    }
}

struct PendingView {
    object: Shared<Object>,
    names: Option<Shared<PhpArray>>,
}

#[derive(Clone, Copy)]
enum Views {
    Inline,
    Defer,
}

impl Encoder {
    async fn write_value(
        mut self,
        context: &mut dyn Context,
        value: Option<Value>,
    ) -> NativeResult {
        let Some(value) = value.or_else(|| self.next_value(context)) else {
            return Ok(self.finish(context));
        };
        let result = self.write_values(context, value, Views::Defer).await;
        let Some(PendingView { object, names }) = self.finish_step(context, result)? else {
            return Ok(self.finish(context));
        };
        Err(PropertyViewRequest {
            object: object.clone(),
            purpose: PropertyPurpose::Serialize,
            function: "serialize",
            arguments: Vec::new(),
            continuation: Box::new(PendingProperties {
                encoder: self,
                object,
                names,
            }),
        }
        .suspend())
    }

    async fn write_values(
        &mut self,
        context: &mut dyn Context,
        mut value: Value,
        views: Views,
    ) -> Result<Option<PendingView>, NativeError> {
        loop {
            if let Some(object) = self.value(context, value)?
                && !self.write_plain_object(context, &object)?
            {
                if let Some(names) = self.object(context, &object).await? {
                    if matches!(views, Views::Defer)
                        && context.property_view_can_suspend(&object, PropertyPurpose::Serialize)
                    {
                        return Ok(Some(PendingView { object, names }));
                    }
                    let properties =
                        if context.property_view_runs_code(&object, PropertyPurpose::Serialize) {
                            match context
                                .property_view(
                                    object.clone(),
                                    PropertyPurpose::Serialize,
                                    "serialize",
                                    &[],
                                )
                                .await?
                            {
                                PropertyView::Snapshot(properties)
                                | PropertyView::DebugInfo(properties)
                                | PropertyView::DebugSlots {
                                    slots: properties, ..
                                } => properties,
                                PropertyView::Recursive => Shared::new(PhpArray::new()),
                            }
                        } else {
                            Shared::new(context.serialization_properties(&object)?)
                        };
                    self.write_object_properties(context, &object, properties, names)
                        .await?;
                }
                // A hook can change the request's serialization precision.
                self.precision = None;
            }
            let Some(next) = self.next_value(context) else {
                return Ok(None);
            };
            value = next;
        }
    }

    fn finish(mut self, context: &mut dyn Context) -> Value {
        self.restore_slots(context);
        Value::from(self.output.finish())
    }

    fn restore_slots(&mut self, context: &mut dyn Context) {
        if self.restore_slots {
            *context.state().get_or_default::<SerializationSlots>() =
                std::mem::take(&mut self.slots);
        }
    }

    fn finish_step<T>(
        &mut self,
        context: &mut dyn Context,
        result: Result<T, NativeError>,
    ) -> Result<T, NativeError> {
        if result.is_err() {
            self.restore_slots(context);
        }
        result
    }

    fn next_value(&mut self, context: &mut dyn NativeEnv) -> Option<Value> {
        while let Some(frame) = self.frames.last_mut() {
            if let Some((position, key, value)) = frame.entries.live_entry(frame.position) {
                frame.position = position + 1;
                match key {
                    ArrayKey::Int(key) => self.output.integer(key),
                    ArrayKey::Interned(key) => self.output.string(key.as_bytes()),
                    ArrayKey::String(key) => self.output.string(key.as_bytes()),
                }
                if write_scalar(&mut self.output, &mut self.precision, context, value) {
                    self.slots.count += 1;
                    continue;
                }
                let value = match value {
                    Value::Reference(reference) if Shared::strong_count(reference) == 1 => {
                        reference
                            .try_borrow()
                            .map_or_else(|_| value.clone(), |inner| inner.clone())
                    }
                    _ => value.clone(),
                };
                if let Value::Array(array) = &value
                    && matches!(frame.kind, Contents::Array)
                    && Shared::ptr_eq(array, &frame.entries)
                {
                    return Some(Value::Null);
                }
                return Some(value);
            }
            self.frames.pop();
            self.output.close();
        }
        None
    }

    fn entries(&mut self, entries: Shared<PhpArray>, kind: Contents) {
        self.frames.push(Frame {
            position: 0,
            entries,
            kind,
        });
    }

    fn seen(&mut self, value: &Value, resolved: &Value) -> bool {
        let is_reference = value.is_reference();
        let identity = match (resolved, value) {
            (Value::Object(object), _) => Identity::Object(Shared::as_ptr(object) as usize),
            (_, Value::Reference(reference)) => {
                Identity::Reference(Shared::as_ptr(reference) as usize)
            }
            _ => {
                self.slots.count += 1;
                return false;
            }
        };
        if let Some((slot, _)) = self.slots.identities.get(&identity) {
            if *slot == 0 {
                self.slots.count += 1;
                self.output.null();
            } else if is_reference {
                self.output.reference(*slot);
            } else {
                self.slots.count += 1;
                self.output.object_reference(*slot);
            }
            true
        } else {
            self.slots.count += 1;
            let retained = if matches!(resolved, Value::Object(_)) {
                resolved
            } else {
                value
            };
            self.slots
                .identities
                .insert(identity, (self.slots.count, retained.clone()));
            false
        }
    }

    fn value(
        &mut self,
        context: &mut dyn NativeEnv,
        value: Value,
    ) -> Result<Option<Shared<Object>>, NativeError> {
        let resolved = if matches!(value, Value::Reference(_) | Value::Object(_)) {
            let resolved = value.try_deref()?.clone();
            if self.seen(&value, &resolved) {
                return Ok(None);
            }
            resolved
        } else {
            self.slots.count += 1;
            value
        };
        match resolved {
            Value::Array(array) => {
                self.output.array(array.len());
                self.entries(array, Contents::Array);
            }
            Value::Object(object) => return Ok(Some(object)),
            scalar => {
                if !write_scalar(&mut self.output, &mut self.precision, context, &scalar) {
                    return Err(NativeError::error("Invalid nested PHP reference"));
                }
            }
        }
        Ok(None)
    }
}

fn write_scalar(
    output: &mut Writer,
    cached_precision: &mut Option<i32>,
    context: &mut dyn NativeEnv,
    value: &Value,
) -> bool {
    match value {
        Value::Null => output.null(),
        Value::Boolean(boolean) => output.boolean(boolean.get()),
        Value::Int(integer) => output.integer(*integer),
        Value::Double(float) => {
            let precision =
                *cached_precision.get_or_insert_with(|| context.serialization_precision());
            if precision >= 0 || !output.short_float(float.get()) {
                with_float_repr(float.get(), precision, |decimal| output.float(decimal));
            }
        }
        Value::InternedStr(string) => output.string(string.as_bytes()),
        Value::String(string) => output.string(string.as_bytes()),
        Value::Resource(_) => output.integer(0),
        _ => return false,
    }
    true
}
