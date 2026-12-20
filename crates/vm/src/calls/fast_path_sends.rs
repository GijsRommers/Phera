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
//! declared property through the instruction's property site
//! (`fast_properties`), an element of an array property
//! (`fast_property_elements`), an element of a local array, a static
//! property, or `$this`. Then it is sent as `SendValue` sends it
//! (`fast_calls`). A missing element (which warns) and anything the reads
//! leave to the VM answer [`Step::Slow`] with nothing changed.
//!
//! A by-reference parameter of a lean native call, or an untyped one of a
//! PHP function, takes a declared untyped property of an object as a
//! reference (`array_pop($this->stack)`): the property's slot becomes the
//! reference, as the general send makes it.

use std::cell::RefCell;
use std::rc::Rc;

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
            PreparedCallee::General | PreparedCallee::Native(_) => true,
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
            // PHP parameters here already passed takes_value. Only a native
            // callee can still require a property reference.
            return match call.callee {
                PreparedCallee::Native(_) => self.send_property_reference(position, path),
                _ => Step::Slow,
            };
        }
        let Some(call) = self.stack.last_call_mut() else {
            return Step::Slow;
        };
        self.registers.put(call.base() + index, value);
        call.mark_sent(index, true);
        Step::Done(position.ip)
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
            .any(|step| matches!(step, PathStep::Property(_)))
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
            _ => None,
        }
    }

    /// `SendPath` of `$object->name`, a declared, untyped, initialized
    /// property, to a parameter that takes a reference.
    #[inline(never)]
    pub(super) fn send_property_reference(&mut self, position: Position, path: PathId) -> Step {
        let Some(call) = self.stack.last_call().copied() else {
            return Step::Slow;
        };
        let index = call.sent as usize;
        let takes_reference = match call.callee {
            PreparedCallee::Php(function) => {
                let facts = self.code.facts(function);
                self.code.takes_reference(function, index) && !facts.is_typed(index)
            }
            PreparedCallee::Native(id) => self.native_takes_reference(id, index),
            PreparedCallee::General | PreparedCallee::Constructed => false,
        };
        if !takes_reference || call.flags != CallFlags::default() {
            return Step::Slow;
        }
        let Some(body) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        let [PathStep::Property(name)] = body.steps.as_slice() else {
            return Step::Slow;
        };
        let Some(object) = self.property_object(position, body.base).cloned() else {
            return Step::Slow;
        };
        let scope = self.caller_scope_index(position);
        let Some((_, packed)) = self.resolve_prop(position, &object, *name, scope) else {
            return Step::Slow;
        };
        if !packed.is_plain_writable() || !packed.is_untyped() {
            return Step::Slow;
        }
        let reference = object
            .update(|properties| {
                properties.layout()?;
                let slot = properties.slot_mut(packed.slot())?;
                if let Value::Reference(cell) = slot {
                    return Some(Value::Reference(cell.clone()));
                }
                let reference = Value::Reference(Rc::new(RefCell::new(std::mem::take(slot))));
                *slot = reference.clone();
                Some(reference)
            })
            .flatten();
        let Some(reference) = reference else {
            return Step::Slow;
        };
        self.registers.put(call.base() + index, reference);
        if let Some(call) = self.stack.last_call_mut() {
            call.mark_sent(index, true);
        }
        Step::Done(position.ip)
    }
}
