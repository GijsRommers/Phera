//! Request-local call stack state kept separate from register execution.

use phera_extension_api::NativeError;

use crate::calls::call_state::Callee;
use crate::calls::frame::Frame;
use crate::calls::frame_extras::FrameExtras;
use crate::calls::prepared_call::{
    CallDetails, CallFlags, NamedArguments, PreparedCall, PreparedCallee,
};
use crate::classes::ClassIndex;

/// How deeply native code may nest on the Rust stack: callbacks a built-in
/// awaits, and fiber switches (each counts `fibers::switch::SWITCH_DEPTH`
/// plus its entry call). Measured in a release build on 21 November 2026,
/// one level of an awaited callback takes about 12 KB of Rust stack and one
/// nested fiber about 16 KB (three counts), so 64 counts stay under about
/// 1 MB of a worker thread's 2 MB. Callbacks that run on the frame stack
/// (`calls::native_loops`) and plain PHP calls take no Rust stack and do
/// not count.
pub(crate) const MAX_CALLBACK_DEPTH: usize = 64;

/// The running PHP functions of a request, innermost last, and the calls
/// whose arguments are being evaluated.
pub(crate) struct CallStack {
    frames: Vec<Frame>,
    /// Optional per-frame state, indexed by frame depth.
    extras: Vec<FrameExtras>,
    /// What `extras` returns for a frame that stores nothing there.
    empty: FrameExtras,
    /// The called class of each frame marked as having one
    /// (`Frame::has_called`), by depth. A stale entry belongs to no frame:
    /// only the mark makes it one's, so a return leaves it as it is.
    called: Vec<ClassIndex>,
    /// The calls whose arguments are being evaluated, innermost last.
    preparing: Vec<PreparedCall>,
    /// The callees of the prepared calls that have a full description
    /// ([`CallFlags::DETAILS`]), in the same order.
    callees: Vec<Callee>,
    /// The named arguments of the prepared calls that have some
    /// ([`CallFlags::NAMED_ENTRY`]), in the same order.
    named: Vec<NamedArguments>,
    /// Native callbacks have an independent bound because they await Rust futures.
    callback_depth: usize,
    /// Sync natives return their temporary API buffers to this request-local pool.
    native_arguments: Vec<Vec<phera_value::Value>>,
    /// The built-ins whose callbacks run on these frames (`array_map`), with
    /// what each has done so far (see `calls::native_loops`).
    pub(crate) native_loops: Vec<super::native_loops::NativeLoop>,
    /// What the interpreter loop hands to the batch loop when it leaves as
    /// if yielding: a return to native code, or to a native loop.
    pub(crate) handed_back: Option<super::execution_loop::HandedBack>,
}

impl CallStack {
    /// Start an isolated request with empty reusable stacks.
    pub(crate) fn new() -> Self {
        Self {
            frames: vec![],
            extras: vec![],
            empty: FrameExtras::new(),
            called: Vec::new(),
            callback_depth: 0,
            native_arguments: Vec::new(),
            native_loops: Vec::new(),
            handed_back: None,
            preparing: Vec::new(),
            callees: Vec::new(),
            named: Vec::new(),
        }
    }
    /// The last activation owns the currently executing instruction.
    #[inline]
    pub(crate) fn current(&self) -> Option<&Frame> {
        self.frames.last()
    }

    /// Only the active activation may change its instruction pointer.
    #[inline]
    pub(crate) fn current_mut(&mut self) -> Option<&mut Frame> {
        self.frames.last_mut()
    }

    /// The frame that called the running one.
    #[inline]
    pub(crate) fn caller(&self) -> Option<&Frame> {
        self.frames
            .len()
            .checked_sub(2)
            .map(|depth| &self.frames[depth])
    }

    /// Whether a call is being prepared with its window at or above `base`.
    #[inline]
    pub(crate) fn has_calls_from(&self, base: usize) -> bool {
        self.preparing
            .last()
            .is_some_and(|call| call.start() >= base)
    }

    /// The frame at `depth` (0 is the script's top-level code).
    pub(crate) fn at(&self, depth: usize) -> Option<&Frame> {
        self.frames.get(depth)
    }

    /// Callback boundaries and the PHP frame limit use heap depth.
    #[inline]
    pub(crate) fn depth(&self) -> usize {
        self.frames.len()
    }

    /// Enter a function. Its side-table entry is empty, because the frame
    /// that last used this depth emptied it when it left.
    #[inline]
    pub(crate) fn push(&mut self, frame: Frame) {
        self.frames.push(frame);
    }

    /// Leave a function, releasing what its side-table entry held.
    #[inline]
    pub(crate) fn pop(&mut self) -> Option<Frame> {
        let frame = self.current().copied()?;
        self.pop_for_return();
        Some(frame)
    }

    /// A PHP return already has its frame. Release the current activation
    /// and its optional side-table owners without handing the frame back.
    #[inline(always)]
    pub(crate) fn pop_for_return(&mut self) {
        if self.frames.pop().is_some_and(|frame| frame.has_extras()) {
            self.clear_popped_extras();
        }
    }

    /// Only frames that acquired side-table state have an entry to release.
    #[cold]
    #[inline(never)]
    fn clear_popped_extras(&mut self) {
        self.extras[self.frames.len()].clear();
    }

    /// Detach a generator without releasing the owners in its side table.
    /// A called class kept beside the frame goes into that entry.
    pub(crate) fn detach_frame(&mut self) -> Option<(Frame, Option<FrameExtras>)> {
        let mut frame = self.frames.pop()?;
        let depth = self.frames.len();
        let mut extras = if frame.has_extras() {
            self.extras
                .get_mut(depth)
                .map(|entry| std::mem::replace(entry, FrameExtras::new()))
        } else {
            None
        };
        if frame.has_called() {
            extras.get_or_insert_with(FrameExtras::new).called = self.called.get(depth).copied();
            frame.called_to_extras();
        }
        Some((frame, extras))
    }

    /// The called class of the frame at `depth`, when it is not the class
    /// that declares its method (see [`Frame::has_called`]).
    #[inline]
    pub(crate) fn called(&self, depth: usize) -> Option<ClassIndex> {
        let frame = self.frames.get(depth)?;
        if frame.has_called() {
            return self.called.get(depth).copied();
        }
        if frame.has_extras() {
            return self.extras[depth].called;
        }
        None
    }

    /// Records the called class of the innermost frame, beside it.
    #[inline]
    pub(crate) fn set_called(&mut self, called: ClassIndex) {
        let Some(depth) = self.frames.len().checked_sub(1) else {
            return;
        };
        if self.called.len() <= depth {
            self.grow_called(depth);
        }
        self.called[depth] = called;
        self.frames[depth].mark_called();
    }

    #[cold]
    #[inline(never)]
    fn grow_called(&mut self, depth: usize) {
        self.called.resize(depth + 16, ClassIndex::INVALID);
    }

    /// Exit discards preparations and all active activations.
    pub(crate) fn clear(&mut self) {
        self.truncate_calls(0);
        while self.pop().is_some() {}
    }

    /// Drop the prepared calls whose windows start at or above `base`: a
    /// frame left while its arguments were being evaluated.
    pub(crate) fn abandon_calls_from(&mut self, base: usize) {
        while self.has_calls_from(base) {
            let _ = self.pop_call();
        }
    }

    /// The frames from the outermost to the innermost.
    pub(crate) fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// The side-table entry of the frame at `depth`.
    pub(crate) fn extras(&self, depth: usize) -> &FrameExtras {
        match self.frames.get(depth) {
            Some(frame) if frame.has_extras() => &self.extras[depth],
            _ => &self.empty,
        }
    }

    /// The side-table entry of the innermost frame (an empty one when it
    /// has none).
    pub(crate) fn current_extras(&self) -> &FrameExtras {
        self.extras(self.frames.len().saturating_sub(1))
    }

    /// The side-table entry of the frame at `depth`, for writing. The frame
    /// is marked so that the entry is emptied when it leaves.
    pub(crate) fn extras_mut(&mut self, depth: usize) -> &mut FrameExtras {
        while self.extras.len() <= depth {
            self.extras.push(FrameExtras::new());
        }
        if let Some(frame) = self.frames.get_mut(depth) {
            frame.mark_extras();
        }
        &mut self.extras[depth]
    }

    /// The side-table entry of the innermost frame, which is marked as
    /// having one; `None` if it has none yet. Unlike
    /// [`CallStack::current_extras_mut`] this never makes an entry, so it
    /// is a bounds check and an index: the interpreter loop's `foreach`
    /// step uses it every round.
    #[inline]
    pub(crate) fn current_extras_present(&mut self) -> Option<&mut FrameExtras> {
        let depth = self.frames.len().checked_sub(1)?;
        self.extras.get_mut(depth)
    }

    /// The innermost frame's side-table entry, for writing.
    pub(crate) fn current_extras_mut(&mut self) -> &mut FrameExtras {
        let depth = self.frames.len().saturating_sub(1);
        self.extras_mut(depth)
    }

    /// How many calls are being prepared.
    pub(crate) fn call_depth(&self) -> usize {
        self.preparing.len()
    }

    /// Start preparing a call, with its callee's description if it has one.
    #[inline]
    pub(crate) fn push_call(&mut self, mut call: PreparedCall, callee: Option<Callee>) {
        if let Some(callee) = callee {
            call.flags.insert(CallFlags::DETAILS);
            self.callees.push(callee);
        }
        self.preparing.push(call);
    }

    /// Put back a call that [`CallStack::pop_call`] took off, with what it
    /// had beside it (a suspended generator's, or a native call retried).
    pub(crate) fn restore_call(&mut self, mut call: PreparedCall, details: Option<CallDetails>) {
        call.flags.remove(CallFlags::SIDE_ENTRIES);
        if let Some(CallDetails { callee, named }) = details {
            if let Some(callee) = callee {
                call.flags.insert(CallFlags::DETAILS);
                self.callees.push(callee);
            }
            if !named.is_empty() {
                call.flags.insert(CallFlags::NAMED_ENTRY);
                self.named.push(named);
            }
        }
        self.preparing.push(call);
    }

    /// Gives the innermost prepared call the description it did not need so
    /// far: it becomes a `General` call of `callee`.
    pub(crate) fn describe_top_call(&mut self, callee: Callee) {
        if let Some(call) = self.preparing.last_mut() {
            call.callee = PreparedCallee::General;
            call.flags.insert(CallFlags::DETAILS);
            self.callees.push(callee);
        }
    }

    /// The innermost prepared call, if there is one.
    #[inline]
    pub(crate) fn last_call(&self) -> Option<&PreparedCall> {
        self.preparing.last()
    }

    /// The innermost prepared call, for writing.
    #[inline]
    pub(crate) fn last_call_mut(&mut self) -> Option<&mut PreparedCall> {
        self.preparing.last_mut()
    }

    /// The innermost prepared call; every `Send` and `Call` has one.
    pub(crate) fn top_call(&self) -> Result<&PreparedCall, NativeError> {
        self.preparing
            .last()
            .ok_or_else(|| internal_error!("call not initialized"))
    }

    /// The innermost prepared call, for writing.
    pub(crate) fn top_call_mut(&mut self) -> Result<&mut PreparedCall, NativeError> {
        self.preparing
            .last_mut()
            .ok_or_else(|| internal_error!("call not initialized"))
    }

    /// The description of the innermost prepared call's callee, if it has
    /// one.
    #[inline]
    pub(crate) fn top_callee(&self) -> Option<&Callee> {
        let call = self.preparing.last()?;
        call.flags
            .contains(CallFlags::DETAILS)
            .then(|| self.callees.last())
            .flatten()
    }

    /// The description of the innermost prepared call's callee, for
    /// writing, if it has one.
    pub(crate) fn top_callee_mut(&mut self) -> Option<&mut Callee> {
        let call = self.preparing.last()?;
        call.flags
            .contains(CallFlags::DETAILS)
            .then(|| self.callees.last_mut())
            .flatten()
    }

    /// The named arguments of the innermost prepared call, if it has an
    /// entry for them.
    #[inline]
    pub(crate) fn top_named(&self) -> Option<&NamedArguments> {
        let call = self.preparing.last()?;
        call.flags
            .contains(CallFlags::NAMED_ENTRY)
            .then(|| self.named.last())
            .flatten()
    }

    /// The named arguments of the innermost prepared call, with an empty
    /// entry made if it has none.
    pub(crate) fn top_named_mut(&mut self) -> Result<&mut NamedArguments, NativeError> {
        let call = self
            .preparing
            .last_mut()
            .ok_or_else(|| internal_error!("call not initialized"))?;
        if !call.flags.contains(CallFlags::NAMED_ENTRY) {
            call.flags.insert(CallFlags::NAMED_ENTRY);
            self.named.push(NamedArguments::default());
        }
        self.named
            .last_mut()
            .ok_or_else(|| internal_error!("call details"))
    }

    /// Finish preparing the innermost call: `Call` runs it, or it is
    /// abandoned. Its callee's description and named arguments come with
    /// it, if it has either.
    pub(crate) fn pop_call(&mut self) -> Result<(PreparedCall, Option<CallDetails>), NativeError> {
        let call = self
            .preparing
            .pop()
            .ok_or_else(|| internal_error!("call not initialized"))?;
        if !call.flags.contains(CallFlags::SIDE_ENTRIES) {
            return Ok((call, None));
        }
        let callee = match call.flags.contains(CallFlags::DETAILS) {
            true => self.callees.pop(),
            false => None,
        };
        let named = match call.flags.contains(CallFlags::NAMED_ENTRY) {
            true => self.named.pop().unwrap_or_default(),
            false => NamedArguments::default(),
        };
        Ok((call, Some(CallDetails { callee, named })))
    }

    /// A register was inserted at `insertion`: every prepared call whose
    /// window starts there or above moves up by one.
    pub(crate) fn shift_calls_from(&mut self, insertion: usize) {
        for call in &mut self.preparing {
            if call.base() >= insertion {
                call.shift_up();
            }
        }
    }

    /// Finish preparing the innermost call when the caller does not need
    /// its details (the interpreter loop enters only calls without any).
    #[inline(always)]
    pub(crate) fn pop_plain(&mut self) -> Option<PreparedCall> {
        let call = self.preparing.pop()?;
        if call.flags.contains(CallFlags::SIDE_ENTRIES) {
            self.drop_side_entries(call.flags);
        }
        Some(call)
    }

    #[cold]
    #[inline(never)]
    fn drop_side_entries(&mut self, flags: CallFlags) {
        if flags.contains(CallFlags::DETAILS) {
            self.callees.pop();
        }
        if flags.contains(CallFlags::NAMED_ENTRY) {
            self.named.pop();
        }
    }

    /// Abandon the prepared calls above the first `depth`.
    pub(crate) fn truncate_calls(&mut self, depth: usize) {
        while self.preparing.len() > depth {
            let _ = self.pop_call();
        }
    }

    /// Only the extension boundary needs a Vec; user calls never borrow this pool.
    pub(crate) fn native_arguments(&mut self) -> Vec<phera_value::Value> {
        self.native_arguments.pop().unwrap_or_default()
    }

    /// Clear PHP owners before retaining capacity for the next synchronous native invocation.
    pub(crate) fn recycle_native_arguments(&mut self, mut arguments: Vec<phera_value::Value>) {
        arguments.clear();
        self.native_arguments.push(arguments);
    }

    /// Native callbacks use Rust futures, so bound this nesting independently of PHP calls.
    pub(crate) fn enter_callback(&mut self) -> Result<(), NativeError> {
        if self.callback_depth >= MAX_CALLBACK_DEPTH {
            return Err(NativeError::error("Maximum native callback depth exceeded"));
        }
        self.callback_depth += 1;
        Ok(())
    }

    /// Restore the native recursion budget after either callback outcome.
    pub(crate) fn leave_callback(&mut self) {
        self.callback_depth -= 1;
    }

    /// Include the native futures from a caller that is polling a fiber.
    pub(crate) fn callback_depth(&self) -> usize {
        self.callback_depth
    }

    pub(crate) fn set_callback_depth(&mut self, depth: usize) {
        self.callback_depth = depth;
    }
}

#[cfg(test)]
impl CallStack {
    /// Stress tests ensure that the side-table entries of depths no frame
    /// uses hold nothing (closures and `$this` live in the registers, which
    /// returning empties).
    pub(crate) fn retained_exception_values(&self) -> usize {
        self.extras
            .iter()
            .skip(self.frames.len())
            .map(|extra| {
                usize::from(
                    extra.called.is_some()
                        || extra.property_hook.is_some()
                        || !extra.plain_return_can_release(),
                )
            })
            .sum()
    }

    /// A million sequential calls need no more side-table entries than a single call.
    pub(crate) fn recycled_count(&self) -> usize {
        self.extras.len().saturating_sub(self.frames.len())
    }

    /// How many frames the stack has held at once: the frame vector never
    /// shrinks, so deep recursion shows here after it has returned.
    pub(crate) fn frame_capacity(&self) -> usize {
        self.frames.capacity()
    }
}

/// The fork's stack is the snapshot's: the same frames at the same
/// positions, including calls whose arguments were being evaluated.
impl crate::snapshot::ForkCopy for CallStack {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        let active_extras = self.frames.len().min(self.extras.len());
        let mut extras = Vec::with_capacity(active_extras);
        for (frame, extra) in self.frames.iter().zip(self.extras.iter()) {
            if frame.has_extras() {
                extras.push(extra.fork_copy(fork));
            } else {
                extras.push(FrameExtras::new());
            }
        }
        CallStack {
            frames: self.frames.clone(),
            extras,
            empty: FrameExtras::new(),
            called: self.called.clone(),
            preparing: self.preparing.clone(),
            callees: self
                .callees
                .iter()
                .map(|callee| callee.fork_copy(fork))
                .collect(),
            named: self.named.clone(),
            callback_depth: self.callback_depth,
            native_arguments: Vec::new(),
            // A snapshot is taken from top-level code, never inside a
            // built-in's callback.
            native_loops: Vec::new(),
            handed_back: None,
        }
    }
}
