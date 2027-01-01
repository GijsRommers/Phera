//! `$object->missing(1, second: 2)` calls __call with the written name and
//! an array that preserves positional and named arguments.

use phera_value::Shared;
use std::rc::Rc;

use phera_extension_api::NativeError;
use phera_value::{ArrayKey, PhpArray, Value};

use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::call_view::CallView;
use crate::classes::{Method, MethodContext};

/// A callable trampoline keeps the missing name independent of the handler.
#[derive(Clone)]
pub(crate) struct MagicCall {
    pub(crate) written: String,
    pub(crate) method: Rc<Method>,
    pub(crate) context: MethodContext,
    /// Called through a closure (`$object->missing(...)`), whose wrapper
    /// takes values. `[$object, 'missing']` keeps the references in an array
    /// of arguments.
    pub(crate) wrapped: bool,
}

impl MagicCall {
    fn argument(&self, value: Value) -> Value {
        match value {
            Value::Reference(_) if self.wrapped => value.deref().clone(),
            value => value,
        }
    }
}

impl Vm {
    /// Replace the trampoline window with an ordinary call on the heap frame
    /// stack. In particular, recursive __call dispatch uses PHP frame limits.
    pub(crate) fn expand_magic_call(&mut self) -> Result<(), NativeError> {
        let Some(Callee {
            target: CallTarget::Magic(_),
            ..
        }) = self.call_stack.top_callee()
        else {
            return Ok(());
        };
        let slots = CallView::top(&self.code, &self.call_stack)?.slots();
        let (call, details) = self.call_stack.pop_call()?;
        let details = details.ok_or_else(|| internal_error!("magic call details"))?;
        let Some(Callee {
            argument_binding,
            target: CallTarget::Magic(magic),
            ..
        }) = details.callee
        else {
            return Err(internal_error!("magic call target"));
        };
        let named = details.named.extra;
        let mut arguments = PhpArray::new();
        // The names follow the positions, also when an unpacked list with
        // positions came after one with names.
        for index in 0..call.sent as usize {
            if !named.iter().any(|(offset, _)| *offset == index) {
                let value = self.registers.take(slots.slot(index));
                arguments.push(magic.argument(value))?;
            }
        }
        for (offset, key) in named {
            let value = self.registers.take(slots.slot(offset));
            arguments.insert(ArrayKey::String(key), magic.argument(value));
        }
        self.registers.truncate(call.start());
        let signature = magic.method.signature(&self.code);
        self.prepare_call(Callee {
            argument_binding,
            name: signature.name.clone(),
            parameters: signature.parameters.clone(),
            target: CallTarget::Method {
                method: magic.method.clone(),
                context: magic.context.clone(),
            },
        })?;
        self.store_sent_value(0, Value::from(magic.written.as_str()))?;
        self.store_sent_value(1, Value::Array(Shared::new(arguments)))
    }
}
