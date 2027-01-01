//! Arguments that are paths, sent by value from the interpreter loop.
//!
//! ```php
//! $this->log($this->name);          // SendPath $this->name
//! format($row['title'], $options);  // SendPath $row['title']
//! ```
//!
//! The compiler sends a path as `SendPath` whenever it cannot know whether
//! the parameter takes a reference. When the prepared call says that it
//! takes a value (a PHP function's facts, or a described native callee),
//! the argument is the value the path holds, read as a read of it is: a
//! declared property through the instruction's property site or by a name
//! from a variable (`fast_properties`), an element of an array property
//! (`fast_property_elements`), an element of a local array, a static
//! property, a superglobal or an element of one (`fast_globals`), or
//! `$this`. Then it is sent as `SendValue` sends it (`fast_calls`). A
//! missing element (which warns) and anything the reads leave to the VM
//! answer [`Step::Slow`] with nothing changed.
//!
//! A by-reference parameter takes a reference to the place
//! (`array_pop($this->stack)`): the property's slot or the element becomes
//! the reference, as the general send makes it (`fast_places`).

use phera_bytecode::{PathBase, PathId, Step as PathStep};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::prepared_call::{CallFlags, PreparedCallee};

impl Machine<'_> {
    /// `SendPath` of a path whose value the callee takes, or else of a
    /// property to a parameter that takes a reference.
    #[inline(never)]
    pub(super) fn send_path_value(&mut self, position: Position, path: PathId) -> Step {
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        if call.flags.contains(CallFlags::NAMED) {
            return Step::Slow;
        }
        let index = call.sent as usize;
        let takes_value = match call.callee {
            PreparedCallee::Php(function) => {
                !call.flags.contains(CallFlags::SIDE_ENTRIES)
                    && self.code.facts(function).takes_value(index)
            }
            PreparedCallee::General | PreparedCallee::Native(_) => {
                !self.takes_reference(&call, index)
            }
            PreparedCallee::Constructed => false,
        };
        if !takes_value {
            return self.send_property_reference(position, path);
        }
        let Some(mut value) = self.path_value(position, path) else {
            return Step::Slow;
        };
        let accepted = match call.callee {
            PreparedCallee::Php(function) => {
                self.accepts_argument(function, index, &value)
                    || self.accepts_on_second_look(function, index, &mut value)
            }
            _ => self.accept_native_send(call, index, &value),
        };
        if !accepted {
            drop(value);
            return Step::Slow;
        }
        let Some(call) = self.stack.last_call_mut() else {
            return Step::Slow;
        };
        self.registers.put(call.base() + index, value);
        call.mark_sent(index, true);
        Step::Done(position.ip)
    }

    /// A bare `$this` is already in the frame prefix. Borrow its argument
    /// slot for calls that can finish before the next instruction.
    #[inline]
    pub(super) fn this_argument(&self, position: Position, path: PathId) -> Option<&Option<Value>> {
        let path = self
            .code
            .path(self.code.facts(position.frame.function), path)?;
        if !matches!(path.base, PathBase::This { .. })
            || !path.steps.is_empty()
            || position.frame.kind() == super::prepared_call::CallKind::Function
        {
            return None;
        }
        let slot = self.registers.stored_at(position.frame.base() - 1)?;
        matches!(slot, Some(Value::Object(_))).then_some(slot)
    }

    /// The value `path` holds, when a plain read of it gives one.
    pub(super) fn path_value(&self, position: Position, path: PathId) -> Option<Value> {
        let body = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())?;
        if body
            .steps
            .iter()
            .any(|step| matches!(step, PathStep::Property(_) | PathStep::DynamicProperty(_)))
        {
            return self.read_path_fast(position, path, false);
        }
        match (body.base, body.steps.as_slice()) {
            (PathBase::Register(_), [PathStep::Index(_), ..]) => {
                self.local_element(position, path)?
            }
            (PathBase::This { .. }, []) => self
                .property_object(position, body.base)
                .cloned()
                .map(Value::Object),
            (PathBase::NamedStaticProperty { .. }, _) => self.static_value(position, body)?,
            (PathBase::GlobalNamed { .. }, _) => self.global_value(position, body.into()),
            _ => None,
        }
    }

    /// `SendPath` of a property or an element (see `fast_places`) to a
    /// parameter that takes a reference.
    #[inline(never)]
    pub(super) fn send_property_reference(&mut self, position: Position, path: PathId) -> Step {
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        let index = call.sent as usize;
        if !self.takes_reference(&call, index) {
            return Step::Slow;
        }
        let Some(reference) = self.sent_place_reference(position, path, (call.callee, index))
        else {
            return Step::Slow;
        };
        self.registers.put(call.base() + index, reference);
        if let Some(call) = self.stack.last_call_mut() {
            call.mark_sent(index, true);
        }
        Step::Done(position.ip)
    }

    /// The reference to a property or an element that such a send gives
    /// parameter `index` of `callee`.
    pub(super) fn sent_place_reference(
        &mut self,
        position: Position,
        path: PathId,
        (callee, index): (PreparedCallee, usize),
    ) -> Option<Value> {
        let body = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())?;
        if body.steps.is_empty() && !matches!(body.base, PathBase::NamedStaticProperty { .. }) {
            return None;
        }
        let reference = self.reference_at(position, body)?;
        reference
            .try_deref()
            .is_ok_and(|value| self.accepts_reference(callee, index, &value))
            .then_some(reference)
    }
}
