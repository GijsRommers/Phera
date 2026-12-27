//! The place that an assignment has found, held while PHP code runs before
//! the write.
//!
//! ```php
//! set_error_handler(function () use (&$box) { $box = new Box; return true; });
//! $box->int = 2.5;     // the first box gets the 2
//! ```
//!
//! PHP finds the place first. What a declared type then says of the value
//! can call the error handler, which may give the variables on the way to
//! the place other values. Only a property and a reference to one have a
//! declared type, so it is enough to hold the object or the reference.

use std::cell::RefCell;
use std::rc::Rc;

use phera_bytecode::Reg;
use phera_extension_api::NativeError;
use phera_value::{ArrayKey, Object, Value};

use crate::Vm;
use crate::access_mode::Mutation;
use crate::classes::Class;
use crate::inline_stack::InlineStack;
use crate::path_update::{PathKey, property_name, update};
use crate::typed_references::path_reference;
use crate::types::{converted, own_type};

pub(crate) struct HeldPlace {
    /// The object whose property `keys` names, or a reference without keys.
    root: Value,
    keys: InlineStack<PathKey>,
    /// Whether the write is that of `$box->int += 2.5` or `$box->int++`.
    pub(crate) updates: bool,
}

impl HeldPlace {
    pub(crate) fn reference(cell: Rc<RefCell<Value>>) -> Self {
        Self {
            root: Value::Reference(cell),
            keys: InlineStack::new(),
            updates: false,
        }
    }

    /// What `keys` name below `root`: the property of an object, or else a
    /// reference. `None` for a place that is neither.
    pub(crate) fn find(root: &Value, keys: &InlineStack<PathKey>) -> Option<Self> {
        let Some(last @ PathKey::Property(_)) = keys.iter().last() else {
            return path_reference(root, keys).map(Self::reference);
        };
        let mut holder = root.deref().clone();
        for key in keys.iter().take(keys.len() - 1) {
            let next = match (&holder, key) {
                (Value::Object(object), PathKey::Property(key)) => {
                    crate::property_storage::read(object, key)?
                }
                (Value::Array(array), PathKey::Index(Some(key))) => array.get(key)?.clone(),
                _ => return None,
            };
            holder = next.deref().clone();
        }
        if !holder.is_object() {
            return None;
        }
        let mut keys = InlineStack::new();
        keys.push(last.clone());
        Some(Self {
            root: holder,
            keys,
            updates: false,
        })
    }

    /// The same for an update, which PHP does not refuse for an object that
    /// is gone.
    pub(crate) fn of_update(self) -> Self {
        Self {
            updates: true,
            ..self
        }
    }
}

impl Vm {
    /// Runs the error handlers for what `converted` a value raised on top of
    /// `raised` diagnostics, and gives the place that `keys` named below
    /// `register` before that. `None` when no handler runs, and for a static
    /// property.
    pub(crate) async fn run_handlers_first(
        &mut self,
        raised: usize,
        converted: &Option<Value>,
        (register, keys): (Reg, &InlineStack<PathKey>),
    ) -> Result<Option<HeldPlace>, NativeError> {
        if !self.reports_first(raised, converted) {
            return Ok(None);
        }
        let held = match keys.is_empty() {
            true => None,
            false => HeldPlace::find(&self.raw_local(register), keys),
        };
        self.drain_error_handlers().await?;
        Ok(held)
    }

    /// Writes `value` at a place found before. A reference there keeps to its
    /// own types: the answer is the value that they converted, whose write
    /// waits in turn when that called for the error handler.
    pub(crate) fn write_held(
        &mut self,
        mut place: HeldPlace,
        mut value: Value,
    ) -> Result<Option<Value>, NativeError> {
        let given = own_type(&value);
        // PHP code released every other owner: the object goes unchanged.
        if let Value::Object(object) = &place.root
            && Rc::strong_count(object) == 1
        {
            return match (place.updates, place.keys.iter().last()) {
                (false, Some(PathKey::Property(key))) => Err(released(object, key)),
                _ => Ok(None),
            };
        }
        if let Some(reference) = path_reference(&place.root, &place.keys) {
            let raised = self.error_handlers.pending.len();
            value = self.check_reference_assignment(&reference, value)?;
            let converted = converted(given, &value);
            if self.reports_first(raised, &converted) {
                self.write_after_handlers(HeldPlace::reference(reference), value);
                return Ok(converted);
            }
        }
        let converted = converted(given, &value);
        if let (Value::Reference(reference), true) = (&place.root, place.keys.is_empty()) {
            let old = {
                let mut held = reference
                    .try_borrow_mut()
                    .map_err(|_| internal_error!("borrowed reference"))?;
                std::mem::replace(&mut *held, value)
            };
            drop(old);
            return Ok(converted);
        }
        let mut diagnostics = crate::diagnostics::OperatorDiagnostics::new(self);
        update(
            &mut place.root,
            &place.keys,
            value,
            Mutation::Assign,
            &mut diagnostics.buffer,
            &diagnostics.vm.property_references,
        )?;
        Ok(converted)
    }
}

fn released(object: &Object, key: &ArrayKey) -> NativeError {
    let class = object.class.as_any().downcast_ref::<Class>();
    let declaring = class
        .and_then(|class| class.default_keyed(key, |_| true))
        .map_or(object.class.display_name(), |property| {
            phera_value::class_display_name(&property.declaring)
        });
    NativeError::error(format!(
        "Object was released while assigning to property {declaring}::${}",
        property_name(key)
    ))
}
