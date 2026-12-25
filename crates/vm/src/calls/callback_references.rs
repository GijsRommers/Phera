//! A callback called by native code gets values, not variables. A parameter
//! declared by reference then warns and works on a temporary:
//!
//! ```php
//! call_user_func('array_pop', [1, 2]);
//! // Warning: array_pop(): Argument #1 ($array) must be passed by reference, value given
//! // and the result is 2: array_pop ran on a copy that is then dropped
//! ```
//!
//! Reference cells the native caller supplied on purpose (`array_walk`,
//! `preg_match`'s `$matches`) are kept as they are.

use std::cell::RefCell;
use std::rc::Rc;

use phera_value::Value;

use crate::Vm;
use crate::calls::call_view::CallView;
use crate::calls::prepared_call::{CallFlags, PreparedCallee};

impl Vm {
    /// Warn about each value given to a by-reference parameter, and put it
    /// in a reference cell of its own, so that the callee finds a reference
    /// there as it does on every other path.
    pub(crate) fn warn_callback_references(&mut self) {
        // The common callback, a PHP function whose parameters all take
        // values, has nothing to warn about.
        if let Some(call) = self.call_stack.last_call()
            && let PreparedCallee::Php(function) = call.callee
            && self.code.facts(function).takes_values_only()
        {
            return;
        }
        let Ok(view) = CallView::top(&self.code, &self.call_stack) else {
            return;
        };
        let warnings: Vec<_> = (0..view.call.sent as usize)
            .filter_map(|index| self.callback_reference_warning(view, index))
            .collect();
        for (slot, warning) in warnings {
            self.make_callback_reference(slot, warning);
        }
    }

    /// A direct callback send warns before evaluating the next argument.
    pub(crate) fn warn_callback_reference_at(&mut self, index: usize) {
        let Ok(view) = CallView::top(&self.code, &self.call_stack) else {
            return;
        };
        if let Some((slot, warning)) = self.callback_reference_warning(view, index) {
            self.make_callback_reference(slot, warning);
        }
    }

    fn callback_reference_warning(
        &self,
        view: CallView<'_>,
        index: usize,
    ) -> Option<(usize, String)> {
        let parameters = view.parameters();
        let parameter = parameters.receiving(index)?;
        let slot = view.slots().slot(index);
        let operand = self.registers.one(slot);
        let [Some(value)] = operand.as_slice() else {
            return None;
        };
        (parameters.requires_reference(parameter) && !value.is_reference()).then(|| {
            (
                slot,
                format!(
                    "{}(): Argument #{} (${}) must be passed by reference, value given",
                    self.warned_callee(view),
                    index + 1,
                    parameters.name(parameter),
                ),
            )
        })
    }

    /// The callee as the warning spells it: a closure with its class.
    fn warned_callee(&self, view: CallView<'_>) -> String {
        match view.call.callee {
            PreparedCallee::Php(function) if !view.call.flags.contains(CallFlags::INVOKE) => {
                let context = self.prepared_context(function, &view.call).method();
                let scope = context.as_ref().map(|context| context.scope.name.as_str());
                crate::types::return_function_name(self.code.function_name(function), scope)
                    .into_owned()
            }
            _ => view.name().to_owned(),
        }
    }

    fn make_callback_reference(&mut self, slot: usize, warning: String) {
        self.diagnostic("Warning", warning);
        let temporary = Rc::new(RefCell::new(self.registers.take(slot)));
        self.registers.put(slot, Value::Reference(temporary));
    }
}
