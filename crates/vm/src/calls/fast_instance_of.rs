//! `instanceof` with a class name, answered in the interpreter loop.
//!
//! ```php
//! if ($value instanceof Arrayable) { ... }   // InstanceOf, an interface
//! if ($this instanceof Model) { ... }        // InstanceOf, a parent class
//! ```
//!
//! An absolute name links to a request class index through the unit's symbol
//! table. Relative names take their identity from the running code's scope.
//! Membership uses the object's flat transitive ancestry.
//!
//! A name that means no class of the request (`$entity instanceof Proxy`
//! where no proxy class was ever loaded) answers `false`, as PHP does
//! without autoloading. The loop leaves the instruction to the VM
//! ([`Step::Slow`]) when the operand is undefined or a
//! PHP reference, when the object's class is not a linked class, or when
//! the guarded loop has a destructor due.

use phera_bytecode::name_keys::{key_parent, key_self};
use phera_bytecode::{Reg, SymbolId, Target};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::classes::{Class, ClassIndex};
use crate::fast::{ScalarStep, store};

impl Machine<'_> {
    /// `InstanceOf`, as `Vm::instance_of` answers it.
    pub(super) fn instance_of<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        source: Reg,
        symbol: SymbolId,
    ) -> Step {
        let Some(answer) = self.instance_of_answer::<GUARDED>(position, source, symbol) else {
            return Step::Slow;
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match store::<GUARDED, _>(slots, destination, Value::Bool(answer)) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// `InstanceOfBranch` / `InstanceOfBranchIf`: the same answer, jumping to
    /// `target` when it equals `when` instead of storing it.
    pub(super) fn instance_of_branch<const GUARDED: bool>(
        &mut self,
        position: Position,
        source: Reg,
        symbol: SymbolId,
        target: Target,
        when: bool,
    ) -> Step {
        let Some(answer) = self.instance_of_answer::<GUARDED>(position, source, symbol) else {
            return Step::Slow;
        };
        if answer == when {
            if target.index() < position.ip && self.spend_work() {
                // The frame may still name the instruction after its last call.
                self.publish(target.index());
                return Step::Yield;
            }
            return Step::Done(target.index());
        }
        Step::Done(position.ip)
    }

    /// The `instanceof` answer for a resolved class name, or `None` when the
    /// VM must answer it.
    fn instance_of_answer<const GUARDED: bool>(
        &mut self,
        position: Position,
        source: Reg,
        symbol: SymbolId,
    ) -> Option<bool> {
        // A `catch` clause is an `instanceof` of the thrown object, reached
        // while the unwinding may have left a destructor waiting; the VM's
        // exit runs it before the clause's code, as PHP does.
        if GUARDED && self.ids.has_doomed() {
            return None;
        }
        let slot = position.frame.base() + source.index();
        match self.registers.slot_at(slot).as_deref()? {
            Some(Value::Object(object)) => {
                let class = object.class.as_any().downcast_ref::<Class>()?;
                let function = position.frame.function;
                let target = if let Some(target) =
                    self.code
                        .unit_symbol_class_index(function, symbol, self.classes)
                {
                    target
                } else {
                    self.relative_instance_target(position, symbol)?
                };
                Some(target.is_valid() && class.derives_from_index(target))
            }
            // An undefined variable warns, which the VM does.
            Some(Value::Reference(_)) | None => None,
            // Only an object is an instance; the name is not even resolved
            // (`self` outside a class raises nothing here).
            Some(_) => Some(false),
        }
    }

    #[cold]
    #[inline(never)]
    fn relative_instance_target(
        &self,
        position: Position,
        symbol: SymbolId,
    ) -> Option<crate::classes::ClassIndex> {
        let key = self.code.unit_symbol_key(position.frame.function, symbol);
        Some(if key.is_relative() {
            if key == key_self() {
                self.caller_scope(position)?.index
            } else if key == key_parent() {
                self.caller_scope(position)?.parent.as_ref()?.index
            } else {
                self.current_context()?.called()?.index
            }
        } else {
            // Unknown absolute names never autoload. Missing relative
            // scopes go to the VM to report the appropriate error.
            crate::classes::ClassIndex::INVALID
        })
    }
}

impl Machine<'_> {
    /// `$value instanceof Name` of a direct form (`crate::native_aot::direct`)
    /// running as `function`, whose class scope is `scope` and called class
    /// `called`: the answer [`Self::instance_of`] gives, or `None` where it
    /// goes to the VM.
    pub(crate) fn direct_instance_of(
        &self,
        function: crate::code_table::FunctionIndex,
        symbol: SymbolId,
        value: &Value,
        (scope, called): (Option<ClassIndex>, Option<ClassIndex>),
    ) -> Option<bool> {
        match value {
            Value::Object(object) => {
                let class = object.class.as_any().downcast_ref::<Class>()?;
                let key = self.code.unit_symbol_key(function, symbol);
                let target = if !key.is_relative() {
                    match self.classes.by_key(key) {
                        Some(target) => target.index,
                        None => return Some(false),
                    }
                } else if key == key_self() {
                    scope?
                } else if key == key_parent() {
                    self.classes.class(scope?).parent.as_ref()?.index
                } else {
                    called?
                };
                Some(class.derives_from_index(target))
            }
            Value::Reference(_) => None,
            _ => Some(false),
        }
    }
}
