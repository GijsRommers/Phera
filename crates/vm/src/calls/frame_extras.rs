//! What only some frames need, kept out of the frame itself.
//!
//! ```php
//! function plain($a) { return $a + 1; }          // never touches this table
//! function loop($xs) { foreach ($xs as $x) {} }  // nor this (see `CallStack`)
//! function named() { $$n = 1; }                  // variables found by name too
//! ```
//!
//! The table is a `Vec` indexed by frame depth. Entry `d` belongs to whatever
//! frame is at depth `d`; a frame that stores something sets its "extras"
//! flag, and the entry is emptied when that frame returns or unwinds.

use crate::dynamic_variables::{DynamicVariables, VariableScope};
use crate::iterators::Iterators;

/// The optional state of one frame.
pub(crate) struct FrameExtras {
    /// The called class of a static method frame, when it is not the class
    /// that declares the method (`static::` after `Child::create()`).
    pub(crate) called: Option<crate::classes::ClassIndex>,
    /// Variables created by name (`$$name`, `extract`) after entry.
    pub(crate) dynamic: DynamicVariables,
    /// The register count once variables were created by name.
    pub(crate) dynamic_count: Option<usize>,
    /// The active `foreach` loops of a suspended generator. A frame on the
    /// call stack has them in `CallStack::iterators` instead.
    pub(crate) iterators: Iterators,
    /// How the call passed its arguments, when that differs from "one per
    /// parameter".
    pub(crate) arguments: ArgumentFacts,
    /// PHP keeps the original list when the variadic local is changed or unset.
    pub(crate) variadic: Option<std::rc::Rc<phera_value::PhpArray>>,
    /// The call of `$closure->__invoke(...)` or `$closure->call(...)` that
    /// entered the closure's frame.
    pub(crate) invoked: Option<Box<Invoked>>,
    /// A property operation resumes only when this hook returns normally.
    pub(crate) property_hook: Option<Box<crate::property_hook_continuation::HookContinuation>>,
    /// How many `PropertyGuard`s this frame's entry pushed, to pop when it
    /// returns or unwinds: one for a synchronous `__get`, `__set` or
    /// `__isset` entry, two for the `__get` of `empty()`, which runs while
    /// its `__isset` guard is still set.
    pub(crate) magic_guards: u8,
    /// A `__clone` the interpreter loop entered for `clone $object`: the
    /// frame's result is its `$this`, the copy, as `clone` evaluates to it
    /// (`calls::fast_clone`).
    pub(crate) returns_this: bool,
    /// An `__isset` the interpreter loop entered for `isset()`, `empty()`
    /// or `??` of a property, and what its result becomes
    /// (`calls::fast_magic`).
    pub(crate) isset: IssetEntry,
    /// The offset of an `offsetExists` the interpreter loop entered for
    /// `empty()` or `??` of an element: what `offsetGet` gets next. The
    /// callee may have changed its own parameter by then.
    pub(crate) offset: Option<phera_value::Value>,
    /// The line of the parameter whose argument was refused, in a frame that
    /// was entered only for the trace of that error.
    pub(crate) refused_at: Option<u32>,
    /// A `__toString` entered for `$text . $object` (`crate::settled`).
    pub(crate) joined: Option<Joined>,
}

/// What a closure was called with through a method of its own. Few frames have
/// this, so it is in a box: what every frame hands over stays two words. That method is
/// a built-in one: its frame, between the closure and the caller, is only in
/// traces, and shows the arguments as they came.
#[derive(Clone)]
pub(crate) struct Invoked {
    pub(crate) arguments: std::rc::Rc<phera_value::PhpArray>,
    /// Whether it is `$closure->call($this, ...)`. Its frame runs a copy of
    /// the closure that is bound to the object, and lets go of that object
    /// before the arguments.
    pub(crate) bound: bool,
    /// The closure, if it is not the one that the frame's window keeps.
    pub(crate) closure: Option<std::rc::Rc<phera_value::Object>>,
}

impl Invoked {
    /// The method, as a trace names it.
    pub(crate) fn method(&self) -> &'static str {
        match self.bound {
            true => "Closure->call",
            false => "Closure->__invoke",
        }
    }
}

/// What a frame holds that PHP releases only after the function's variables:
/// the arguments a variadic parameter collected, and those of a call of the
/// closure's own method, whose frame ends last.
#[derive(Default)]
pub(crate) struct Outliving {
    pub(crate) variadic: Option<std::rc::Rc<phera_value::PhpArray>>,
    pub(crate) invoked: Option<Box<Invoked>>,
}

/// The other operand of a `.`, a register of the calling frame.
#[derive(Clone, Copy)]
pub(crate) struct Joined {
    pub(crate) other: phera_bytecode::Reg,
    /// Whether it is the left one.
    pub(crate) first: bool,
}

/// What the result of an `__isset` the loop entered becomes when it returns.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum IssetEntry {
    /// The frame is no such entry.
    #[default]
    None,
    /// `isset($object->name)`: `true` when the result is truthy, else null.
    Isset,
    /// `empty($object->name)`: null when the result is falsy, else what
    /// `__get($name)` returns, which runs next with the `__isset` guard
    /// still set. For an element: `offsetExists`, then `offsetGet`.
    Empty,
    /// `$object->name ?? $default`: as `Empty`, but `__get` runs once the
    /// `__isset` guard is gone.
    Coalesce,
}

/// How many arguments a call passed and where the surplus ones are, for
/// `func_get_args()`, traces and variadic parameters.
#[derive(Clone, Copy, Default)]
pub(crate) struct ArgumentFacts {
    /// Arguments passed, when not exactly one per parameter.
    pub(crate) supplied: Option<usize>,
    /// What `func_num_args()` reports, when not exactly one per parameter.
    pub(crate) count: Option<usize>,
    /// Arguments past the declared parameters, stored after the frame's registers.
    pub(crate) extra: usize,
}

impl ArgumentFacts {
    /// One argument per parameter.
    fn is_default(&self) -> bool {
        self.supplied.is_none() && self.count.is_none() && self.extra == 0
    }
}

impl FrameExtras {
    /// Takes the count of guards to pop (`magic_guards`).
    pub(crate) fn take_magic_guards(&mut self) -> usize {
        usize::from(std::mem::take(&mut self.magic_guards))
    }

    /// Takes what PHP releases only after the function's variables.
    pub(crate) fn take_outliving(&mut self) -> Outliving {
        Outliving {
            variadic: self.variadic.take(),
            invoked: self.invoked.take(),
        }
    }

    /// An entry that holds nothing.
    pub(crate) fn new() -> Self {
        Self {
            called: None,
            dynamic: DynamicVariables::new(VariableScope::Static),
            dynamic_count: None,
            iterators: Iterators::new(0),
            arguments: ArgumentFacts::default(),
            variadic: None,
            invoked: None,
            property_hook: None,
            magic_guards: 0,
            returns_this: false,
            isset: IssetEntry::None,
            offset: None,
            joined: None,
            refused_at: None,
        }
    }

    /// A fast return to a register can release the called class alone.
    /// Suspended hooks have no return register and never take that path.
    pub(crate) fn plain_return_can_release(&self) -> bool {
        self.dynamic_count.is_none()
            && self.dynamic.is_empty()
            && self.arguments.is_default()
            && self.variadic.is_none()
            && self.invoked.is_none()
            && self.magic_guards == 0
            && !self.returns_this
            && self.isset == IssetEntry::None
            && self.joined.is_none()
    }

    /// Whether the frame's variables are its registers alone: none was
    /// made by name (`$$name`, `extract()`). Then a local can become a
    /// reference in its register, as a by-reference send makes it, whatever
    /// else the side table holds (`foreach` loops keep their own handle on
    /// the array they walk, and a by-reference loop's variable is a
    /// reference already).
    pub(crate) fn variables_are_registers(&self) -> bool {
        self.dynamic_count.is_none() && self.dynamic.is_empty()
    }

    /// Whether the interpreter loop entered this frame for a magic method
    /// (`__get` or `__isset` with its guard, `__clone` or `__toString`).
    #[inline]
    pub(crate) fn holds_magic_entry(&self) -> bool {
        self.magic_guards != 0
            || self.returns_this
            || self.isset != IssetEntry::None
            || self.joined.is_some()
    }

    /// Whether the frame's result decides if `__get` or `offsetGet` runs
    /// next (`Machine::leave_isset`).
    pub(crate) fn reads_after_isset(&self) -> bool {
        matches!(self.isset, IssetEntry::Empty | IssetEntry::Coalesce) && self.joined.is_none()
    }

    /// Whether the interpreter loop's own return (`Machine::leave_plain`)
    /// may release this entry. It pops a `__get` guard and hands a
    /// `__clone`'s `$this` back itself, so those two do not stop it.
    ///
    /// How many arguments the call passed does not matter. A variadic
    /// function's list goes with this entry, before the registers, as in the
    /// VM's return; surplus arguments sit above the registers, and go when
    /// the window does.
    pub(crate) fn loop_return_can_release(&self) -> bool {
        self.dynamic_count.is_none() && self.dynamic.is_empty()
    }

    /// Whether the entry says only how many arguments the call passed, so
    /// that the frame can run again for a call that passes as many.
    pub(crate) fn holds_only_argument_counts(&self) -> bool {
        self.called.is_none()
            && self.dynamic_count.is_none()
            && self.dynamic.is_empty()
            && self.iterators.is_empty()
            && self.variadic.is_none()
            && self.invoked.is_none()
            && self.property_hook.is_none()
            && self.offset.is_none()
            && self.refused_at.is_none()
            && !self.holds_magic_entry()
    }

    /// Releases what the frame owned, keeping the storage for the next frame
    /// at this depth. Most entries hold a magic method's guard or an argument
    /// count alone, so what owns memory is looked at before it is released.
    pub(crate) fn clear(&mut self) {
        self.called = None;
        self.dynamic.reset(VariableScope::Static);
        self.dynamic_count = None;
        if !self.iterators.is_empty() {
            self.iterators.clear();
        }
        self.arguments = ArgumentFacts::default();
        self.variadic = None;
        self.invoked = None;
        if self.property_hook.is_some() {
            self.property_hook = None;
        }
        self.magic_guards = 0;
        self.returns_this = false;
        self.isset = IssetEntry::None;
        self.offset = None;
        self.refused_at = None;
        self.joined = None;
    }
}

impl crate::snapshot::ForkCopy for FrameExtras {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        if self.property_hook.is_some() || self.holds_magic_entry() {
            fork.refuse_state(
                "property hook",
                "Phera\\snapshot() was called inside a property hook",
            );
        }
        FrameExtras {
            called: self.called,
            dynamic: self.dynamic.clone(),
            dynamic_count: self.dynamic_count,
            iterators: self.iterators.fork_copy(fork),
            arguments: self.arguments,
            variadic: self.variadic.fork_copy(fork),
            invoked: self.invoked.as_ref().map(|invoked| {
                Box::new(Invoked {
                    arguments: invoked.arguments.fork_copy(fork),
                    bound: invoked.bound,
                    closure: invoked.closure.as_ref().map(|closure| fork.object(closure)),
                })
            }),
            property_hook: None,
            magic_guards: 0,
            returns_this: false,
            isset: IssetEntry::None,
            offset: None,
            joined: None,
            refused_at: None,
        }
    }
}
