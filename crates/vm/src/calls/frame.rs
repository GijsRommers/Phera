//! A frame is five numbers; what only some frames need lives beside it.
//!
//! During `f(1, g(2))`, after `g` has been entered:
//!
//! ```text
//! frames (Vec<Frame>):   [ {main} base 0 ]  [ g base 9, destination r6 ]
//! registers:             [ main's locals and temporaries | g: 2, g's locals ]
//!                          0                                9
//! side table (by depth):   0: dynamic names of {main}       1: (unused)
//! ```
//!
//! `f`'s first argument is already in main's temporaries; when `g` returns, its
//! result goes to main's r6 and `g`'s registers are emptied again. Pushing
//! and popping a frame copies sixteen bytes. A frame that uses
//! `$$name` or `func_get_args()` keeps that state in `FrameExtras` at its
//! depth, and only such frames touch it. Running `foreach` loops are in a
//! table of their own (`CallStack::iterators`), marked by their own bit for
//! as long as one runs, so that a function that merely looped returns as
//! plainly as any other. A static method frame whose called
//! class differs from its declaring class keeps that class in a flat table
//! beside the frames instead (`CallStack::called`). A method's `$this` and a closure
//! are in its window (see `window_context`); `FrameView` reads a frame.

use phera_value::Shared;

use phera_bytecode::Reg;
use phera_value::PhpArray;

use crate::calls::prepared_call::CallKind;
use crate::code_table::FunctionIndex;

pub(crate) use crate::calls::frame_view::FrameView;

/// Object cursors use different entry paths for values, references, and generators.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TraversalMode {
    Value,
    Reference,
    Generator,
}

/// What a running `foreach` walks.
pub(crate) enum Walked {
    /// By value: the array as it was when the loop started. Holding it
    /// separates later writes from it (copy on write).
    Array {
        array: Shared<PhpArray>,
        /// A bulk `$sum[$key] += $value` run
        /// (`iteration::keyed_add_loop_step`) spent its budget and goes on
        /// from `next`.
        bulk_resume: bool,
    },
    /// By value: an object, as it is at each round.
    Object {
        walk: crate::object_iteration::ObjectWalk,
        visible: crate::object_iteration::Visible,
    },
    /// By reference: the array or object in the reference that `subject`, a
    /// temporary, holds, as it is at each round. `walk` has the position,
    /// which moves when the body moves the elements;
    /// [`IteratorState::next`] is not used.
    Reference {
        subject: Reg,
        walk: phera_value::LiveWalk,
    },
    /// A generator, an extension's own cursor, or an `Iterator` whose methods
    /// the interpreter loop cannot enter.
    Traversal {
        cursor: Box<dyn phera_extension_api::traversal::Traversal>,
        mode: TraversalMode,
    },
    /// An object whose iterator methods are PHP code.
    Iterator(Box<crate::iterator_objects::IteratorLoop>),
    /// The properties of an object whose class has hooked ones.
    Hooks(Box<crate::hooked_property_iteration::HookedPropertyIterator>),
    /// What cannot be walked (PHP warned), or has no elements, or is with a
    /// getter that runs.
    Nothing,
}

/// A running `foreach`.
pub(crate) struct IteratorState {
    pub(crate) walked: Walked,
    /// The storage slot of the array at which the next round starts to look
    /// for an element; no PHP key. Zero in a loop that has not started.
    pub(crate) next: usize,
}

const _: () = assert!(std::mem::size_of::<Option<IteratorState>>() == 32);

impl IteratorState {
    /// `next` of a loop that is past its last element.
    pub(crate) const END: usize = usize::MAX;

    /// A loop that has not started.
    #[inline(always)]
    pub(crate) fn over(walked: Walked) -> Self {
        Self { walked, next: 0 }
    }

    #[inline(always)]
    pub(crate) fn over_array(array: Shared<PhpArray>) -> Self {
        Self::over(Walked::Array {
            array,
            bulk_resume: false,
        })
    }

    pub(crate) fn has_started(&self) -> bool {
        self.next != 0
    }

    /// Whether the interpreter may resume what it walks itself.
    #[inline(always)]
    pub(crate) fn walks_generator(&self) -> bool {
        matches!(
            self.walked,
            Walked::Traversal {
                mode: TraversalMode::Generator,
                ..
            }
        )
    }
}

/// One running PHP function: which code, where its registers start, where it
/// continues, and where its result goes.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    pub(crate) function: FunctionIndex,
    base: u32,
    ip: u32,
    /// The caller's register that receives the result.
    destination: Reg,
    flags: FrameFlags,
}

/// Small facts about a frame, one bit each.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct FrameFlags(u16);

impl FrameFlags {
    /// The frame's side-table entry holds something and is emptied on return.
    const EXTRAS: u16 = 1;
    /// Native code called this function: its result goes back to Rust, not
    /// to a register.
    const CALLBACK: u16 = 1 << 1;
    /// Bits 2 and 3 hold the frame's [`CallKind`], which says what its
    /// window keeps below the first register.
    const KIND_SHIFT: u16 = 2;
    const KIND_MASK: u16 = 0b11 << Self::KIND_SHIFT;
    /// A setter entered for its effects has no result destination or continuation.
    const DISCARD_RESULT: u16 = 1 << 4;
    /// A callback of a built-in that runs on the frame stack (`array_map`):
    /// its result goes to that built-in's next step (`calls::native_loops`).
    const NATIVE_LOOP: u16 = 1 << 5;
    /// Immutable callee fact proven on frame entry: non-top-level, untyped
    /// return, and not a constructor. A leaf whose result the caller returns
    /// at once needs no other look at the caller (`calls::fast_leaf`).
    const FAST_RETURN: u16 = 1 << 6;
    /// The frame's called class is not the class that declares its method
    /// (`static::` after `Child::create()`): the call stack keeps it beside
    /// the frame, at the frame's depth (see `CallStack::called`), so that
    /// such a frame needs no side-table entry and returns as plainly as
    /// any other.
    const CALLED: u16 = 1 << 7;
    /// The call stack may hold `foreach` loops of this frame, at the
    /// frame's depth (see `CallStack::iterators`). Set when a loop starts
    /// and taken back when the last one ends.
    const ITERATORS: u16 = 1 << 8;
    /// The top seven bits hold how many arguments the call passed, so that
    /// a call with defaults, surplus arguments or a variadic parameter needs
    /// no side-table entry. Below 64: that many, fewer than the function's
    /// parameters (at most 64, see `FunctionShape::Plain`). From
    /// `PASSED_SURPLUS` on: so many more than it has parameters. All ones
    /// means "one per parameter".
    const PASSED_SHIFT: u16 = 9;
    const PASSED_SURPLUS: u16 = 64;
    const PASSED_UNKNOWN: u16 = 0x7f;

    #[inline]
    fn of_kind(kind: CallKind) -> u16 {
        (kind as u16) << Self::KIND_SHIFT
    }
}

const _: () = assert!(std::mem::size_of::<Frame>() == 16);

impl Frame {
    /// A frame about to run `function` from its first instruction.
    #[inline]
    pub(crate) fn new(function: FunctionIndex, base: usize, destination: Option<Reg>) -> Self {
        Self::of_kind(function, CallKind::Function, base, destination)
    }

    /// A frame of `kind` whose first parameter is at register `base`.
    #[inline]
    pub(crate) fn of_kind(
        function: FunctionIndex,
        kind: CallKind,
        base: usize,
        destination: Option<Reg>,
    ) -> Self {
        let passed = FrameFlags::PASSED_UNKNOWN << FrameFlags::PASSED_SHIFT;
        let mut flags = FrameFlags(FrameFlags::of_kind(kind) | passed);
        if destination.is_none() {
            flags.0 |= FrameFlags::CALLBACK;
        }
        Self {
            function,
            base: base as u32,
            ip: 0,
            destination: destination.unwrap_or(Reg(0)),
            flags,
        }
    }

    /// Where this frame's registers start in the request's register stack.
    #[inline]
    pub(crate) fn base(&self) -> usize {
        self.base as usize
    }

    /// The same frame, recording that its call passed only `passed`
    /// arguments (fewer than 64).
    #[inline]
    pub(crate) fn with_passed(self, passed: usize) -> Self {
        debug_assert!(passed < usize::from(FrameFlags::PASSED_SURPLUS));
        self.with_count(passed)
    }

    /// The most surplus arguments that [`Self::with_surplus`] can record. A
    /// call with more has them counted in the side table
    /// ([`super::frame_extras::ArgumentFacts`]).
    pub(crate) const MAX_SURPLUS: usize =
        (FrameFlags::PASSED_UNKNOWN - FrameFlags::PASSED_SURPLUS - 1) as usize;

    /// The same frame, recording that its call passed `surplus` arguments
    /// more than the function has parameters. For a variadic function also
    /// none: its last register then holds what was collected.
    #[inline]
    pub(crate) fn with_surplus(self, surplus: usize) -> Self {
        debug_assert!(surplus <= Self::MAX_SURPLUS);
        self.with_count(usize::from(FrameFlags::PASSED_SURPLUS) + surplus)
    }

    #[inline]
    fn with_count(mut self, passed: usize) -> Self {
        let mask = FrameFlags::PASSED_UNKNOWN << FrameFlags::PASSED_SHIFT;
        self.flags.0 = (self.flags.0 & !mask) | ((passed as u16) << FrameFlags::PASSED_SHIFT);
        self
    }

    /// How many arguments the call passed, when it recorded that in the
    /// frame (fewer than the parameters, through the quick entry).
    #[inline]
    pub(crate) fn passed(&self) -> Option<usize> {
        let passed = self.flags.0 >> FrameFlags::PASSED_SHIFT;
        (passed < FrameFlags::PASSED_SURPLUS).then_some(passed as usize)
    }

    /// Whether the call passed arguments that no parameter's register has:
    /// the frame's window goes on past the registers of its code.
    #[inline]
    pub(crate) fn keeps_arguments(&self) -> bool {
        let passed = self.flags.0 >> FrameFlags::PASSED_SHIFT;
        (FrameFlags::PASSED_SURPLUS..FrameFlags::PASSED_UNKNOWN).contains(&passed)
    }

    /// How many arguments the call passed to the function, which has
    /// `parameters`, unless the side table says otherwise.
    #[inline]
    pub(crate) fn arguments(&self, parameters: usize) -> usize {
        match self.flags.0 >> FrameFlags::PASSED_SHIFT {
            FrameFlags::PASSED_UNKNOWN => parameters,
            passed if passed < FrameFlags::PASSED_SURPLUS => usize::from(passed),
            passed => parameters + usize::from(passed - FrameFlags::PASSED_SURPLUS),
        }
    }

    /// What kind of code the frame runs.
    #[inline]
    pub(crate) fn kind(&self) -> CallKind {
        match (self.flags.0 & FrameFlags::KIND_MASK) >> FrameFlags::KIND_SHIFT {
            0 => CallKind::Function,
            1 => CallKind::Method,
            2 => CallKind::Constructor,
            _ => CallKind::Closure,
        }
    }

    /// Where the frame's window starts, below its first register when it
    /// keeps `$this` or a closure there. Returning empties from here.
    #[inline]
    pub(crate) fn start(&self) -> usize {
        self.base() - self.kind().prefix()
    }

    /// The next instruction to run.
    #[inline]
    pub(crate) fn ip(&self) -> usize {
        self.ip as usize
    }

    #[inline]
    pub(crate) fn set_ip(&mut self, ip: usize) {
        self.ip = ip as u32;
    }

    /// The same frame with its registers starting at `base` instead.
    pub(crate) fn moved_to(self, base: usize) -> Self {
        Self {
            base: base as u32,
            ..self
        }
    }

    /// Marks a callback frame as returning to a built-in's next step.
    pub(crate) fn mark_native_loop(&mut self) {
        self.flags.0 |= FrameFlags::CALLBACK | FrameFlags::NATIVE_LOOP;
    }

    /// Whether this frame returns to a built-in's next step.
    #[inline]
    pub(crate) fn returns_to_native_loop(&self) -> bool {
        self.flags.0 & FrameFlags::NATIVE_LOOP != 0
    }

    /// A resumed frame returns to the generator driver.
    pub(crate) fn as_callback(mut self) -> Self {
        self.flags.0 |= FrameFlags::CALLBACK;
        self
    }

    /// The caller's register for the result; `None` when native code called.
    #[inline]
    pub(crate) fn destination(&self) -> Option<Reg> {
        (self.flags.0 & FrameFlags::CALLBACK == 0).then_some(self.destination)
    }

    /// A frame native code called returns to a register instead. With
    /// `object`, a constructor's: what it returns is its `$this`.
    pub(crate) fn return_to(&mut self, destination: Reg, object: bool) {
        self.flags.0 &= !FrameFlags::CALLBACK;
        self.destination = destination;
        if object && self.kind() == CallKind::Method {
            self.flags.0 = (self.flags.0 & !FrameFlags::KIND_MASK)
                | FrameFlags::of_kind(CallKind::Constructor);
        }
    }

    /// Mark whether this frame can take the untyped fast-return path.
    #[inline(always)]
    pub(crate) fn with_fast_return(mut self, fast: bool) -> Self {
        if fast {
            self.flags.0 |= FrameFlags::FAST_RETURN;
        }
        self
    }

    /// Whether this frame is proven non-top-level, untyped-return, and non-constructor.
    #[inline(always)]
    pub(crate) fn is_fast_return(&self) -> bool {
        self.flags.0 & FrameFlags::FAST_RETURN != 0
    }

    /// Whether returning from this frame only hands over the result and
    /// empties its registers: PHP code called it, nothing is kept beside
    /// it, and it is no constructor, whose result is its `$this`.
    #[inline(always)]
    pub(crate) fn returns_plainly(&self) -> bool {
        const FUNCTION: u16 = 0;
        const METHOD: u16 = (CallKind::Method as u16) << FrameFlags::KIND_SHIFT;
        const CLOSURE: u16 = (CallKind::Closure as u16) << FrameFlags::KIND_SHIFT;
        let beside = FrameFlags::CALLBACK | FrameFlags::EXTRAS | FrameFlags::ITERATORS;
        matches!(
            self.flags.0 & (beside | FrameFlags::KIND_MASK),
            FUNCTION | METHOD | CLOSURE
        )
    }

    /// Where the result of a frame that [`Self::returns_plainly`] goes.
    #[inline(always)]
    pub(crate) fn result_register(&self) -> Reg {
        debug_assert!(self.returns_plainly());
        self.destination
    }

    /// Whether the side table holds state for this frame.
    #[inline]
    pub(crate) fn has_extras(&self) -> bool {
        self.flags.0 & FrameFlags::EXTRAS != 0
    }

    pub(crate) fn mark_extras(&mut self) {
        self.flags.0 |= FrameFlags::EXTRAS;
    }

    /// Whether the call stack may hold running `foreach` loops of this frame.
    #[inline(always)]
    pub(crate) fn has_iterators(&self) -> bool {
        self.flags.0 & FrameFlags::ITERATORS != 0
    }

    /// Marks that the call stack may hold `foreach` loops of this frame.
    #[inline(always)]
    pub(crate) fn mark_iterators(&mut self) {
        self.flags.0 |= FrameFlags::ITERATORS;
    }

    /// The frame's last running `foreach` ended.
    #[inline(always)]
    pub(crate) fn unmark_iterators(&mut self) {
        self.flags.0 &= !FrameFlags::ITERATORS;
    }

    /// The frame's loops move to its side-table entry (a generator's frame
    /// leaving the stack keeps them there).
    pub(crate) fn iterators_to_extras(&mut self) {
        self.flags.0 = (self.flags.0 & !FrameFlags::ITERATORS) | FrameFlags::EXTRAS;
    }

    /// Whether leaving this frame has anything to release but its
    /// registers: a side-table entry or running `foreach` loops.
    #[inline(always)]
    pub(crate) fn has_side_state(&self) -> bool {
        self.flags.0 & (FrameFlags::EXTRAS | FrameFlags::ITERATORS) != 0
    }

    /// Whether the call stack keeps a called class for this frame.
    #[inline(always)]
    pub(crate) fn has_called(&self) -> bool {
        self.flags.0 & FrameFlags::CALLED != 0
    }

    /// Marks that the call stack keeps a called class for this frame.
    #[inline(always)]
    pub(crate) fn mark_called(&mut self) {
        self.flags.0 |= FrameFlags::CALLED;
    }

    /// The frame's called class moves to its side-table entry (a
    /// generator's frame leaving the stack keeps it there).
    pub(crate) fn called_to_extras(&mut self) {
        self.flags.0 = (self.flags.0 & !FrameFlags::CALLED) | FrameFlags::EXTRAS;
    }

    pub(crate) fn discard_result(&mut self) {
        self.flags.0 |= FrameFlags::DISCARD_RESULT;
    }

    pub(crate) fn discards_result(&self) -> bool {
        self.flags.0 & FrameFlags::DISCARD_RESULT != 0
    }
}
