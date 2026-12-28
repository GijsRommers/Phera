//! Activations of compiled code as frames of the interpreter.
//!
//! ```text
//! interpreter frame F ──run_aot2──> body F ──direct call──> body g ──> body h
//!                                    shadows: [ F@12 | g@7 ]
//! ```
//!
//! While compiled code runs, its callers are sixteen bytes each on the
//! shadow stack. They become frames of the call stack in two cases:
//!
//! * Something is about to look at the call stack, or to run PHP code in the
//!   interpreter. [`Vm::flush_shadows`] pushes a frame with `$this` and the
//!   parameters for each, which [`Vm::drop_shadow`] pops again.
//! * A body leaves. Each body on the way out hands over its registers,
//!   innermost first ([`Vm::record_frame`]). Where the interpreter called
//!   compiled code, [`Vm::rebuild`] pushes them outermost first and prepares
//!   the calls each was making by repeating its `Init` and `Send`s.
//!
//! When the interpreter itself still has frames above (a class to load, a
//! socket to wait for), those are [lifted](Vm::lift) off first and put back
//! on top, behind windows that may have moved.

use phera_bytecode::{ArgumentLayout, Instruction, Reg};
use phera_extension_api::NativeError;
use phera_value::Shared;
use phera_value::{Object, Value};
use std::cell::RefCell;
use std::rc::Rc;

use super::abi::{
    Aot2Exit, Aot2Finish, Aot2Val, CELL, DeoptFrame, NO_THIS, PendingCall, PendingValue, RepSet,
    ShadowFrame, ShadowParams, SlotValue,
};
use super::heap::Heap;
use super::program::{CompiledBody, FRAMED, Kind};
use crate::Vm;
use crate::calls::call_view::CallView;
use crate::calls::execution_loop::{BatchExit, YIELD_AFTER_STEPS};
use crate::calls::frame::{Frame, IteratorState};
use crate::calls::frame_extras::FrameExtras;
use crate::calls::pending::php_window;
use crate::calls::prepared_call::{CallDetails, CallKind, PreparedCall};
use crate::calls::sends::SentArgument;
use crate::classes::{Class, Invocation};
use crate::closures::{ClosureOrigin, ClosureState, PendingCapture};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::exceptions::Thrown;
use crate::finally::SavedFinally;
use crate::iterators::Iterators;

/// How deep compiled code may nest inside interpreter runs it started, each
/// of which is a few kilobytes of Rust stack.
pub(super) const NESTING: u32 = 32;
/// And how many compiled calls may wait at once, in all of those. A body's
/// frame is a few hundred bytes.
pub(super) const SHADOWS: usize = 2048;
/// The interpreter leaves this many for what the bodies it enters call.
const SPARE: usize = 128;

/// A waiting compiled activation.
pub(super) struct Shadow {
    pub(super) frame: ShadowFrame,
    reps: &'static RepSet,
    /// Where its parameters start in `Aot2State::params`.
    params: u32,
}

/// What the interpreter goes on with after a body left.
pub(super) type Leave = Result<BatchExit, NativeError>;

/// A register window a body handed over.
pub(super) struct Recorded {
    frame: ShadowFrame,
    this: Option<Shared<Object>>,
    regs: Vec<(u16, Held)>,
    result: Value,
    pending: &'static [PendingCall],
    statics: &'static [(u16, u16)],
    /// How many arguments it was called with, if fewer than it has
    /// parameters and its caller's code does not say.
    passed: Option<u16>,
    mark: Option<Mark>,
}

enum Held {
    Value(Value),
    Loop(IteratorState),
}

/// Frames taken off the call stack while the ones below them are rebuilt.
pub(super) struct Lifted {
    start: usize,
    frames: Vec<(Frame, Option<FrameExtras>)>,
    registers: crate::calls::registers::Registers,
    /// Innermost first.
    calls: Vec<(PreparedCall, Option<CallDetails>)>,
    finally: Vec<SavedFinally>,
    captures: Vec<PendingCapture>,
}

/// Says more about a frame that is not on the call stack yet.
type Mark = fn(&mut FrameExtras);

/// The call instruction a frame stands at.
pub(super) struct CallAt {
    pub(super) dst: Reg,
    /// Where execution goes on.
    pub(super) next: usize,
    /// The receiver the instruction empties.
    taken: Option<Reg>,
    /// It ends a call other instructions began.
    prepared: bool,
}

impl Vm {
    /// An instruction for the statistics: its line, itself, what it calls.
    #[cold]
    fn describe_place(&self, number: u32, pc: u32) -> String {
        let pc = pc as usize;
        let Some(function) = self.aot2_function(number) else {
            return String::new();
        };
        let code = self.code.function(function);
        let line = code.lines.get(pc).copied().unwrap_or_default();
        let op = code.instructions.get(pc);
        let names = |at: usize| {
            let unit = self.code.unit(function);
            let symbol = |id: phera_bytecode::SymbolId| unit.symbols[id.index()].name.as_str();
            match code.instructions[at] {
                Instruction::InitCall { function, .. }
                | Instruction::CallNativeDirect { function, .. } => symbol(function),
                Instruction::InitMethodCall { method, .. } => unit.names[method.index()].as_str(),
                Instruction::InitStaticCall { method, .. } => symbol(method),
                Instruction::CallMethod { site, .. } => {
                    unit.names[code.method_sites[site.index()].method.index()].as_str()
                }
                _ => "",
            }
        };
        let call = begun_at(&self.code, function, pc).map_or("", |(at, _)| names(at));
        match &*self.aot2.reason {
            "" => format!("line {line}: {op:?} {call}"),
            reason => format!("line {line} [{reason}]: {op:?} {call}"),
        }
    }
}

pub(super) fn call_at(code: &CodeTable, function: FunctionIndex, pc: usize) -> Option<CallAt> {
    let (dst, next, taken, prepared) = match *code.instructions(function).get(pc)? {
        Instruction::Call { dst, .. } => (dst, pc + 1, None, true),
        Instruction::CallDirect { dst, .. } | Instruction::CallNativeDirect { dst, .. } => {
            (dst, pc + 1, None, false)
        }
        Instruction::Clone { dst, .. } => (dst, pc + 1, None, false),
        Instruction::CallMethod { site, dst, .. } => {
            let site = code.function(function).method_sites.get(site.index())?;
            let taken = site.receiver_taken.then_some(site.receiver);
            (dst, site.after.index(), taken, false)
        }
        // `__get()` answers it.
        instruction => (super::getters::read_at(instruction)?.0, pc + 1, None, false),
    };
    Some(CallAt {
        dst,
        next,
        taken,
        prepared,
    })
}

/// What `Call` at `pc` ends: the index of the instruction that began the
/// call, and how many arguments were sent.
pub(super) fn begun_at(
    code: &CodeTable,
    function: FunctionIndex,
    pc: usize,
) -> Option<(usize, usize)> {
    use Instruction as I;
    let instructions = code.instructions(function);
    match *instructions.get(pc)? {
        I::CallDirect { count, .. } | I::CallNativeDirect { count, .. } => {
            return Some((pc, count.into()));
        }
        I::CallMethod { site, .. } => {
            let site = code.function(function).method_sites.get(site.index())?;
            return Some((pc, site.arguments.into()));
        }
        I::Clone { .. } => return Some((pc, 0)),
        read if super::getters::read_at(read).is_some() => return Some((pc, 1)),
        _ => {}
    }
    let (mut inner, mut sent) = (0, 0);
    for (at, instruction) in instructions.get(..pc)?.iter().enumerate().rev() {
        match instruction {
            I::Call { .. } | I::MakeCallable { .. } => inner += 1,
            I::InitCall { .. }
            | I::InitMethodCall { .. }
            | I::InitStaticCall { .. }
            | I::InitDynamicCall { .. }
            | I::InitUserCallback { .. }
            | I::DynamicMethodCall { .. }
            | I::StaticCall { .. }
            | I::New { .. }
            | I::NewDynamic { .. } => {
                if inner == 0 {
                    return Some((at, sent));
                }
                inner -= 1;
            }
            // As many as the array had: only the call itself knows.
            I::SendSpread { .. } if inner == 0 => sent = SPREAD,
            I::SendValue { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendLocal { .. }
            | I::SendPath { .. }
                if inner == 0 =>
            {
                sent = sent.saturating_add(1);
            }
            _ => {}
        }
    }
    None
}

/// More arguments than any function has parameters.
const SPREAD: usize = usize::MAX;

/// [`begun_at`] for the call a waiting frame makes, with the arguments an
/// array spread counted as the runtime counted them.
fn sent_by(
    code: &CodeTable,
    calling: FunctionIndex,
    caller: ShadowFrame,
) -> Option<(usize, usize)> {
    let (begun, sent) = begun_at(code, calling, caller.resume_pc as usize)?;
    let sent = match caller.flags >> ShadowFrame::SENT_SHIFT {
        0 => sent,
        spread => spread as usize - 1,
    };
    Some((begun, sent))
}

impl Vm {
    // Shadows.

    #[inline]
    pub(super) fn push_shadow_frame(
        &mut self,
        frame: ShadowFrame,
        params: ShadowParams<'_>,
    ) -> bool {
        let state = &mut self.aot2;
        if state.shadows.len() >= SHADOWS {
            return false;
        }
        state.shadows.push(Shadow {
            frame,
            reps: params.reps,
            params: state.params.len() as u32,
        });
        // Short lists, for which a `memcpy` is mostly the call.
        match *params.regs {
            [] => {}
            [a] => state.params.push(a),
            [a, b] => state.params.extend([a, b]),
            [a, b, c] => state.params.extend([a, b, c]),
            ref regs => state.params.extend_from_slice(regs),
        }
        true
    }

    #[inline]
    pub(super) fn drop_shadow(&mut self) {
        let state = &mut self.aot2;
        if let Some(shadow) = state.shadows.pop() {
            state.params.truncate(shadow.params as usize);
        }
        if state.shadows.len() < state.flushed {
            self.pop_flushed();
        }
    }

    #[inline(never)]
    fn pop_flushed(&mut self) {
        let state = &mut self.aot2;
        state.flushed = state.shadows.len();
        if state.flushed == state.entry {
            // The interpreter's own frame: only the copies go.
            if let Some(&frame) = self.call_stack.current() {
                let count = php_window(&self.code, frame.function);
                self.registers.clear_arguments(frame.base(), count);
            }
        } else if let Some(frame) = self.call_stack.pop() {
            self.registers
                .release_frame(&self.object_ids, frame.start(), frame.base());
        }
    }

    /// Before code that is not compiled runs: gives up the scratch values and
    /// the objects kept for reuse, whose numbers a new object would get.
    #[inline(always)]
    pub(super) fn settle_objects(&mut self) {
        self.request_heap_mut().settle();
        self.classes.flush_recycled();
    }

    /// Gives every waiting activation a frame. The innermost one is then the
    /// current frame, behind its call.
    #[inline]
    pub(super) fn flush_shadows(&mut self) {
        self.settle_objects();
        if let Some(code) = self.code.aot2()
            && code.program.records()
            && let Some(shadow) = self.aot2.shadows.last()
        {
            let at = (shadow.frame.func_id, shadow.frame.resume_pc, FRAMED);
            code.program
                .note_leave(at, || self.describe_place(at.0, at.1));
        }
        while self.aot2.flushed < self.aot2.shadows.len() {
            self.flush_next();
        }
    }

    #[inline(never)]
    fn flush_next(&mut self) {
        let index = self.aot2.flushed;
        self.aot2.flushed += 1;
        let shadow = &self.aot2.shadows[index];
        let frame = shadow.frame;
        if index != self.aot2.entry {
            let caller = self.aot2.shadows[index - 1].frame;
            self.push_frame_of(frame, Some((caller, false)), index);
        }
        let shadow = &self.aot2.shadows[index];
        let Some(top) = self.call_stack.current_mut() else {
            return;
        };
        top.set_ip(frame.resume_pc as usize + 1);
        let base = top.base();
        let state = &self.aot2;
        let end = state
            .shadows
            .get(index + 1)
            .map_or(state.params.len(), |next| next.params as usize);
        for (slot, &raw) in state.params[shadow.params as usize..end].iter().enumerate() {
            let value = match shadow.reps.read(slot, raw) {
                SlotValue::Empty => continue,
                SlotValue::Int(value) => Value::Int(value),
                SlotValue::Boxed(value) if value.is_undef() => continue,
                SlotValue::Boxed(value) => self.request_heap().export(value),
            };
            self.registers.put(base + slot, value);
        }
        if index != self.aot2.entry {
            self.note_collected();
        }
    }

    /// Notes in the frame of a variadic function what it was called with,
    /// which its variable still has ([`super::ProgramTables::collectors`]).
    fn note_collected(&mut self) {
        let Some(&top) = self.call_stack.current() else {
            return;
        };
        let function = self.code.function(top.function);
        let Some(fixed) = function.parameters.len().checked_sub(1) else {
            return;
        };
        if function.argument_layout != ArgumentLayout::Variadic {
            return;
        }
        let place = top.base() + fixed;
        let kept = self.registers.one(place);
        let [Some(Value::Array(collected))] = kept.as_slice() else {
            return;
        };
        if collected.is_empty() {
            return;
        }
        let sent = fixed + collected.len();
        let surplus = sent - function.parameters.len();
        let collected = collected.clone();
        let last = top.base() + php_window(&self.code, top.function) - 1;
        self.registers.put(last, Value::Array(collected));
        if surplus > Frame::MAX_SURPLUS {
            let arguments = &mut self.call_stack.current_extras_mut().arguments;
            arguments.supplied = Some(sent);
            arguments.count = Some(sent);
        } else if let Some(top) = self.call_stack.current_mut() {
            *top = top.with_surplus(surplus);
        }
    }

    /// Pushes an empty frame for a compiled activation, called by `caller`
    /// (whose call the interpreter will return to, if the flag says so), or
    /// by the runtime. `place`: where it was entered on the shadow stack.
    fn push_frame_of(
        &mut self,
        frame: ShadowFrame,
        caller: Option<(ShadowFrame, bool)>,
        place: usize,
    ) {
        let Some(function) = self.aot2_function(frame.func_id) else {
            return;
        };
        let facts = self.code.facts(function);
        let scope = facts.class();
        let optional = facts.required < facts.parameters;
        let mut kind = match scope {
            _ if frame.flags & ShadowFrame::CLOSURE != 0 => CallKind::Closure,
            Some(_) => CallKind::Method,
            None => CallKind::Function,
        };
        let mut destination = None;
        let mut passed = None;
        if let Some((caller, returns)) = caller
            && let Some(calling) = self.aot2_function(caller.func_id)
        {
            let pc = caller.resume_pc as usize;
            // A flushed frame is popped again, never returned into.
            if returns {
                destination = call_at(&self.code, calling, pc).map(|call| call.dst);
            }
            if (returns || optional)
                && let Some((begun, sent)) = sent_by(&self.code, calling, caller)
            {
                if matches!(
                    self.code.instructions(calling)[begun],
                    Instruction::New { .. }
                ) {
                    kind = CallKind::Constructor;
                }
                passed = (optional && sent < usize::from(facts.parameters)).then_some(sent);
            }
        }
        let start = self.registers.len();
        let base = start + kind.prefix();
        self.registers
            .grow_to(base + php_window(&self.code, function));
        let mut pushed = Frame::of_kind(function, kind, base, destination);
        if let Some(passed) = passed {
            pushed = pushed.with_passed(passed);
        }
        self.call_stack.push(pushed);
        if kind == CallKind::Closure {
            let mut entered = self.aot2.closures.iter().rev();
            if let Some((_, closure)) = entered.find(|(at, _)| *at == place) {
                self.registers.put(start, Value::Object(closure.clone()));
            }
        }
        if frame.flags & ShadowFrame::STATIC_CLASS != 0 {
            if let Some(called) = self.aot2.class_index(frame.this_handle)
                && scope != Some(called)
            {
                self.call_stack.set_called(called);
            }
        } else if frame.this_handle != NO_THIS
            && kind != CallKind::Function
            && let Some(object) = self.request_heap().object(frame.this_handle)
        {
            self.registers.put(base - 1, Value::Object(object.clone()));
        }
    }

    // Leaving.

    /// Keeps what a body handed over until the chain of bodies has unwound.
    #[cold]
    pub(super) fn record_frame(&mut self, deopt: DeoptFrame<'_>) {
        // A `$this` nothing else holds has to survive its caller's exit.
        if let Some(code) = self.code.aot2() {
            let frame = deopt.frame;
            let at = (frame.func_id, frame.resume_pc, frame.flags);
            code.program
                .note_leave(at, || self.describe_place(at.0, at.1));
            if frame.flags & ShadowFrame::AWAIT_RESULT == 0 {
                self.aot2.reason.clear();
            }
        }
        let heap = self.request_heap_mut();
        let mut regs = Vec::with_capacity(deopt.regs.len());
        for &(register, value) in deopt.regs {
            if value.is_undef() {
                continue;
            }
            let held = if Heap::is_iterator(value) {
                match heap.take_iter(value) {
                    Some(iter) => Held::Loop(IteratorState {
                        next: match (iter.started, iter.current) {
                            (false, _) => 0,
                            (true, Some(current)) => current + 1,
                            (true, None) => IteratorState::END,
                        },
                        ..IteratorState::over_array(iter.array)
                    }),
                    None => continue,
                }
            } else {
                Held::Value(heap.take(value))
            };
            regs.push((register, held));
        }
        let result = heap.take(deopt.result);
        let this = match deopt.frame.flags & ShadowFrame::STATIC_CLASS {
            0 => heap.object(deopt.frame.this_handle).cloned(),
            _ => None,
        };
        self.aot2.recorded.push(Recorded {
            frame: deopt.frame,
            this,
            regs,
            result,
            pending: deopt.pending,
            statics: deopt.statics,
            passed: None,
            mark: None,
        });
    }

    /// The method a body called left, and its frame is among those that the
    /// interpreter gets: `mark` says what this call of it does when it
    /// returns. `false` when there is no such frame.
    pub(super) fn mark_left_callee(&mut self, mark: Mark) -> bool {
        if let Some(outermost) = self.aot2.recorded.last_mut() {
            outermost.mark = Some(mark);
        } else if let Some((_, extras)) = self
            .aot2
            .lifted
            .as_mut()
            .and_then(|lifted| lifted.frames.first_mut())
        {
            mark(extras.get_or_insert_with(FrameExtras::new));
        } else {
            return false;
        }
        true
    }

    /// How many arguments the runtime called the outermost recorded body with.
    pub(super) fn record_passed(&mut self, passed: usize) {
        if let Some(outermost) = self.aot2.recorded.last_mut() {
            outermost.passed = Some(passed as u16);
        }
    }

    /// Turns the recorded activations into frames, outermost first, with the
    /// lifted ones on top, and says what the interpreter has to do first.
    /// `entered`: the outermost activation is the interpreter's own frame.
    #[cold]
    #[inline(never)]
    pub(super) fn rebuild(&mut self, entered: bool) -> Option<Leave> {
        let mut recorded = std::mem::take(&mut self.aot2.recorded);
        let mut leave = None;
        let mut caller = None;
        let mut entered = entered;
        let bridged = self.aot2.resume.is_some();
        while let Some(frame) = recorded.pop() {
            let is_new = !std::mem::take(&mut entered);
            if is_new {
                let place = self.aot2.shadows.len();
                self.push_frame_of(frame.frame, caller.map(|frame| (frame, true)), place);
                if let Some(passed) = frame.passed
                    && let Some(top) = self.call_stack.current_mut()
                {
                    *top = top.with_passed(passed.into());
                }
                if let Some(this) = &frame.this
                    && let Some(top) = self.call_stack.current()
                    && top.kind() != CallKind::Function
                {
                    self.registers
                        .put(top.base() - 1, Value::Object(this.clone()));
                }
                if let Some(mark) = frame.mark {
                    mark(self.call_stack.current_extras_mut());
                }
            }
            caller = Some(frame.frame);
            self.note_loop(frame.frame.func_id);
            let innermost = recorded.is_empty();
            let filled = self.fill_frame(frame, innermost);
            if is_new {
                self.note_collected();
            }
            if let Err(error) = filled {
                // Only the innermost frame can stand at a lookup that fails.
                leave = Some(Err(error));
                break;
            }
        }
        recorded.clear();
        self.aot2.recorded = recorded;
        if let Some(lifted) = self.aot2.lifted.take() {
            // A bridged frame made its calls itself, results and all.
            self.put_back(*lifted, caller.filter(|_| !bridged));
        }
        if let Some(stored) = self.aot2.leave.take() {
            return Some(stored);
        }
        if leave.is_some() {
            return leave;
        }
        if let Some(Value::Object(object)) = self.aot2.exception.take() {
            return Some(Err(Thrown::from_object(object).into_error()));
        }
        self.due_work()
    }

    /// What has to run before the next instruction.
    #[inline]
    pub(super) fn due_work(&self) -> Option<Leave> {
        if self.destructors_due() {
            return Some(Ok(BatchExit::Destructors));
        }
        if self.pending_callbacks || self.generator_releases_pending() {
            return Some(Ok(BatchExit::Handlers));
        }
        None
    }

    /// Fills the current frame from a recorded activation.
    fn fill_frame(&mut self, recorded: Recorded, innermost: bool) -> Result<(), NativeError> {
        let Some(&top) = self.call_stack.current() else {
            return Err(internal_error!("compiled frame"));
        };
        let (function, base) = (top.function, top.base());
        let body = self.code.function(function);
        let registers = usize::from(body.registers);
        let loops = registers + usize::from(body.iterators);
        let window = php_window(&self.code, function);
        self.registers.clear_arguments(base, window);
        let mut waiting: Vec<(u16, Value)> = Vec::new();
        for (register, held) in recorded.regs {
            // A reference comes after what its register has by itself.
            let slot = usize::from(register & !CELL);
            match held {
                Held::Value(value) if slot < registers => self.registers.put(base + slot, value),
                Held::Value(value) => waiting.push((register, value)),
                Held::Loop(state) if slot < loops => {
                    let iterators: &mut Iterators = self.call_stack.current_iterators_mut();
                    iterators.insert((slot - registers) as u16, state);
                }
                Held::Loop(_) => {}
            }
        }
        for &(register, variable) in recorded.statics {
            let slot = base + usize::from(register);
            let key = crate::references::StaticKey { function, variable };
            // Empty: not bound yet, or unset.
            if let [Some(_)] = self.registers.one(slot).as_slice()
                && let Some(cell @ Value::Reference(_)) = self.static_variables.get(&key)
            {
                self.registers.put(slot, cell.clone());
            }
        }
        if innermost && let Some((position, was)) = self.aot2.resume.take() {
            // The interpreter ran this frame already, calls included; only
            // those around that are to be prepared again.
            for call in recorded.pending {
                if !self.prepare_again(call, (function, base), &mut waiting)? {
                    return Err(internal_error!("a call that was found before"));
                }
            }
            self.set_position(position);
            for capture in self.closure_captures.iter_mut().rev() {
                if capture.base != was {
                    break;
                }
                capture.base = base;
            }
            return Ok(());
        }
        let pc = recorded.frame.resume_pc as usize;
        let has = |flag: u32| recorded.frame.flags & flag != 0;
        let acted = has(ShadowFrame::AWAIT_RESULT
            | ShadowFrame::RESULT_READY
            | ShadowFrame::PENDING_EXCEPTION);
        let call = call_at(&self.code, function, pc);
        let mut pending = recorded.pending;
        let mut made = None;
        if acted
            && call.as_ref().is_some_and(|call| call.prepared)
            && let Some((last, before)) = pending.split_last()
        {
            // This call is over, or its callee's frame comes next.
            pending = before;
            if let PendingValue::Slot(slot) = last.receiver
                && let Some(Instruction::New { .. }) =
                    self.code.instructions(function).get(last.init_pc as usize)
            {
                made = take_slot(&mut waiting, slot);
            }
        }
        for call in pending {
            if !self.prepare_again(call, (function, base), &mut waiting)? {
                // Nothing happened since the lookup, which fails: it is
                // repeated where PHP reports it.
                self.set_position(call.init_pc as usize);
                return Ok(());
            }
        }
        drop(waiting);
        if !acted {
            self.set_position(pc);
            return Ok(());
        }
        if call.is_none() && has(ShadowFrame::AWAIT_RESULT) {
            // Going on behind it could make the call once more.
            return Err(internal_error!("a frame waits where no call is"));
        }
        let next = call.as_ref().map_or(pc + 1, |call| call.next);
        if has(ShadowFrame::PENDING_EXCEPTION) {
            // Handlers are found by the instruction before.
            self.set_position(pc + 1);
            return Ok(());
        }
        let result = if has(ShadowFrame::RESULT_READY) {
            Some(recorded.result)
        } else if innermost && self.aot2.lifted.is_none() {
            self.aot2.answer.take()
        } else {
            None
        };
        self.set_position(next);
        if let Some(taken) = call.as_ref().and_then(|call| call.taken) {
            self.registers.clear_arguments(base + taken.index(), 1);
        }
        if let Some(result) = result {
            let destination = match (&call, &self.code.instructions(function)[pc]) {
                (Some(call), _) => call.dst,
                (None, &Instruction::IterNext { value, .. })
                | (None, &Instruction::IterNextKeyed { value, .. }) => value,
                _ => return Err(internal_error!("a result without a destination")),
            };
            let value = made.unwrap_or(result);
            self.registers.put(base + destination.index(), value);
        }
        Ok(())
    }

    pub(super) fn set_position(&mut self, ip: usize) {
        if let Some(frame) = self.call_stack.current_mut() {
            frame.set_ip(ip);
        }
    }

    /// Repeats the instructions that began a call, with the values the body
    /// has for it. `false`, with nothing done, when the lookup fails.
    fn prepare_again(
        &mut self,
        call: &PendingCall,
        (function, base): (FunctionIndex, usize),
        waiting: &mut Vec<(u16, Value)>,
    ) -> Result<bool, NativeError> {
        let at = call.init_pc as usize;
        self.set_position(at + 1);
        let receiver = match call.receiver {
            PendingValue::None => None,
            PendingValue::Copy(register) | PendingValue::Move(register) => {
                let slot = base + usize::from(register);
                self.registers.one(slot).as_slice()[0].clone()
            }
            PendingValue::Slot(slot) => take_slot(waiting, slot),
            PendingValue::Constant(constant) => self.constant_value(constant),
        };
        let instruction = self.code.instructions(function)[at];
        let calls = self.call_stack.call_depth();
        let top = self.registers.len();
        if self.begin_again(instruction, receiver).is_err() {
            self.call_stack.truncate_calls(calls);
            self.registers.truncate(top);
            return Ok(false);
        }
        for (index, argument) in call.args.iter().enumerate() {
            let view = CallView::top(&self.code, &self.call_stack)?;
            let parameters = view.parameters();
            let referenced = parameters
                .receiving(index)
                .is_some_and(|parameter| parameters.by_reference(parameter));
            let value = match *argument {
                PendingValue::None => continue,
                PendingValue::Copy(register) => {
                    if referenced {
                        self.send(SentArgument::Local(Reg(register)))?;
                        continue;
                    }
                    self.registers.one(base + usize::from(register)).as_slice()[0].clone()
                }
                PendingValue::Move(register) => {
                    self.registers.take_defined(base + usize::from(register))
                }
                PendingValue::Slot(slot) => {
                    let value = take_slot(waiting, slot);
                    // A copy was sent before the callee was known.
                    if referenced
                        && !matches!(value, Some(Value::Reference(_)))
                        && let Some(local) = self.sent_local(function, at, index)
                    {
                        self.send(SentArgument::Local(local))?;
                        continue;
                    }
                    value
                }
                PendingValue::Constant(constant) => self.constant_value(constant),
            };
            let value = match value.unwrap_or_default() {
                reference @ Value::Reference(_) if !referenced => reference.deref().clone(),
                value => value,
            };
            self.store_sent_value(index, value)?;
        }
        Ok(true)
    }

    fn begin_again(
        &mut self,
        instruction: Instruction,
        receiver: Option<Value>,
    ) -> Result<(), NativeError> {
        match (instruction, receiver) {
            (Instruction::InitCall { function }, _) => self.init_call(function),
            (
                Instruction::InitStaticCall {
                    class,
                    method,
                    binding,
                },
                _,
            ) => self.prepare_known_static_call(class, method, binding),
            (Instruction::InitMethodCall { method, .. }, Some(Value::Object(object))) => {
                let name = self
                    .current()
                    .and_then(|frame| frame.unit().names.get(method.index()).cloned())
                    .ok_or_else(|| internal_error!("method name"))?;
                let class = self.class_of_object(&object)?;
                self.prepare_method(class, Some(object), &name, Invocation::Method)
            }
            (Instruction::DynamicMethodCall { method, .. }, Some(Value::Object(object))) => {
                let name = self.method_name(method)?;
                let class = self.class_of_object(&object)?;
                self.prepare_method(class, Some(object), &name, Invocation::Method)
            }
            (Instruction::InitDynamicCall { .. }, Some(value)) => {
                let usage = crate::callables::CallableUse::Direct;
                let callee = self.resolve_callable_for(&value, usage)?;
                self.prepare_call(callee)
            }
            (Instruction::New { .. }, Some(Value::Object(object))) => {
                self.prepare_constructor(object)
            }
            _ => Err(internal_error!("a compiled call that cannot be repeated")),
        }
    }

    pub(super) fn class_of_object(
        &self,
        object: &Shared<Object>,
    ) -> Result<Rc<Class>, NativeError> {
        self.classes
            .for_object(object)
            .ok_or_else(|| internal_error!("receiver class"))
    }

    /// Prepares the constructor call of an object that exists already.
    pub(super) fn prepare_constructor(
        &mut self,
        object: Shared<Object>,
    ) -> Result<(), NativeError> {
        let class = self.class_of_object(&object)?;
        self.prepare_method(class, Some(object), "__construct", Invocation::Constructor)
    }

    pub(super) fn constant_value(&mut self, constant: u32) -> Option<Value> {
        let (first, local) = self.aot2_place(Kind::Constant, constant)?;
        self.code
            .cache(first)
            .constants
            .get(local as usize)
            .cloned()
    }

    // Frames of the interpreter above compiled ones.

    /// Takes the frames above the first `depth` off the call stack, with
    /// their registers from `start` on and everything else of theirs.
    #[cold]
    pub(super) fn lift(&mut self, depth: usize, start: usize) {
        if self.call_stack.depth() == depth && !self.call_stack.has_calls_from(start) {
            return;
        }
        let mut lifted = Lifted {
            start,
            frames: Vec::new(),
            registers: Default::default(),
            calls: Vec::new(),
            finally: Vec::new(),
            captures: Vec::new(),
        };
        while self.call_stack.has_calls_from(start) {
            match self.call_stack.pop_call() {
                Ok(call) => lifted.calls.push(call),
                Err(_) => break,
            }
        }
        while self.call_stack.depth() > depth {
            match self.call_stack.detach_frame() {
                Some(frame) => lifted.frames.push(frame),
                None => break,
            }
        }
        lifted.frames.reverse();
        let first = self
            .finally_stack
            .partition_point(|entry| entry.frame_base < start);
        lifted.finally.extend(self.finally_stack.drain(first..));
        let first = self
            .closure_captures
            .partition_point(|entry| entry.base < start);
        lifted.captures.extend(self.closure_captures.drain(first..));
        let _ = self.registers.detach(start, &mut lifted.registers);
        self.aot2.lifted = Some(Box::new(lifted));
    }

    /// Puts lifted frames on top of the rebuilt ones. The lowest returns to
    /// the call that `caller` waits at.
    fn put_back(&mut self, mut lifted: Lifted, caller: Option<ShadowFrame>) {
        let moved = self.registers.len() - lifted.start;
        self.registers.attach(&mut lifted.registers);
        let waiting = caller.and_then(|caller| {
            let function = self.aot2_function(caller.func_id)?;
            let pc = caller.resume_pc as usize;
            let (begun, _) = begun_at(&self.code, function, pc)?;
            let instantiates = matches!(
                self.code.instructions(function)[begun],
                Instruction::New { .. }
            );
            Some((call_at(&self.code, function, pc)?.dst, instantiates))
        });
        for (index, (mut frame, extras)) in lifted.frames.into_iter().enumerate() {
            if index == 0
                && let Some((destination, instantiates)) = waiting
                && !frame.returns_to_native_loop()
            {
                frame.return_to(destination, instantiates);
            }
            self.call_stack.push(frame.moved_to(frame.base() + moved));
            if let Some(extras) = extras {
                self.call_stack.attach_extras(extras);
            }
        }
        while let Some((call, details)) = lifted.calls.pop() {
            let base = call.base() + moved;
            self.call_stack.restore_call(call.moved_to(base), details);
        }
        for mut entry in lifted.finally {
            entry.frame_base += moved;
            self.finally_stack.push(entry);
        }
        for mut capture in lifted.captures {
            capture.base += moved;
            self.closure_captures.push(capture);
        }
    }

    // Entering from the interpreter.

    /// Runs the compiled body of the current frame, which stands at its first
    /// instruction. `None`: the interpreter goes on with the current frame.
    ///
    /// The callbacks of a built-in over an array follow each other here:
    ///
    /// ```php
    /// array_map(function ($x) { $y = $x + 1; return $y * 2; }, $numbers);
    /// ```
    #[inline(never)]
    pub(crate) fn run_aot2(&mut self, stop: usize) -> Option<Leave> {
        let mut callbacks = 0;
        loop {
            let Some(&frame) = self.call_stack.current() else {
                return Some(Err(internal_error!("no frame to enter")));
            };
            let leave = self.enter_body(frame, stop, &mut callbacks);
            if leave.is_some() || !frame.returns_to_native_loop() || !self.at_callback_start() {
                return leave;
            }
            callbacks += 1;
            if callbacks >= YIELD_AFTER_STEPS {
                return Some(Ok(BatchExit::Yield));
            }
        }
    }

    /// Runs the body of `frame`, the current one: once, or for as many
    /// `callbacks` of a built-in as can follow in the same frame.
    #[inline]
    fn enter_body(&mut self, frame: Frame, stop: usize, callbacks: &mut usize) -> Option<Leave> {
        let entry = match self.aot2_world_holds() {
            true => self.enterable(frame),
            false => None,
        };
        let Some(entry) = entry else {
            self.aot2.skip = true;
            self.code.share_with_fast_tier(frame.function);
            return None;
        };
        // Short calls pay only for their own words. Avoid clearing the
        // maximum-sized argument array at every interpreted entry.
        match entry.count {
            0..=3 => self.enter_with::<3>(frame, entry, stop, callbacks),
            _ => self.enter_with::<MAX_ARGUMENTS>(frame, entry, stop, callbacks),
        }
    }

    #[inline(always)]
    fn enter_with<const N: usize>(
        &mut self,
        frame: Frame,
        entry: Enterable,
        stop: usize,
        callbacks: &mut usize,
    ) -> Option<Leave> {
        let Enterable {
            number,
            body,
            this,
            count,
            references,
        } = entry;
        let mut args = [Aot2Val::UNDEF; N];
        let args = &mut args[..count];
        for (index, arg) in args.iter_mut().enumerate() {
            if let Some(value) = self.registers.take_defined(frame.base() + index) {
                let value = match value {
                    // Passed without a variable, so nobody shares it.
                    value if references >> index & 1 != 0 && !value.is_reference() => {
                        Value::Reference(Shared::new(RefCell::new(value)))
                    }
                    value => value,
                };
                *arg = self.request_heap_mut().import_any(value);
            }
        }
        self.count_aot2_entry(number);
        let repeat = frame
            .returns_to_native_loop()
            .then(|| self.callback_repeat(frame, &body, references));
        let entry = |vm: &mut Self, handle| {
            let mut exit = (body.enter)(vm, handle, args);
            if let Some(Some(repeat)) = repeat {
                while let Aot2Exit::Return(answer) = exit
                    && *callbacks < YIELD_AFTER_STEPS
                {
                    if let Some(answer) = vm.next_callback(&repeat, answer, args) {
                        return Aot2Exit::Return(answer);
                    }
                    *callbacks += 1;
                    vm.count_aot2_entry(number);
                    exit = (body.enter)(vm, handle, args);
                }
            }
            exit
        };
        self.run_body(frame, number, this, entry, stop, false)
    }

    /// Runs a body over the current frame, whose registers it has taken.
    /// `is_loop`: it did not start with the function.
    #[inline(always)]
    pub(super) fn run_body(
        &mut self,
        frame: Frame,
        number: u32,
        this: Entered,
        entry: impl FnOnce(&mut Self, u32) -> Aot2Exit,
        stop: usize,
        is_loop: bool,
    ) -> Option<Leave> {
        let handle = match &this {
            Entered::Object(value) => value.handle(),
            Entered::Class(number) => *number,
            Entered::None => NO_THIS,
        };
        let outer = std::mem::replace(&mut self.aot2.entry, self.aot2.shadows.len());
        self.aot2.nested += 1;
        let is_closure = frame.kind() == CallKind::Closure;
        if is_closure
            && let Some(Some(Value::Object(closure))) = self.registers.stored_at(frame.start())
        {
            let closure = closure.clone();
            self.enter_closure(closure);
        }
        let exit = entry(self, handle);
        if is_closure {
            self.aot2.closures.pop();
        }
        self.aot2.nested -= 1;
        debug_assert_eq!(self.aot2.shadows.len(), self.aot2.entry);
        self.aot2.entry = outer;
        self.aot2.flushed = self.aot2.shadows.len();
        if let Entered::Object(value) = this {
            self.request_heap_mut().dec(value);
        }
        self.settle_objects();
        match exit {
            Aot2Exit::Return(value) => {
                let value = self.request_heap_mut().take(value);
                self.return_from_aot2(frame, value, stop)
            }
            Aot2Exit::Exception => {
                let error = match self.aot2.exception.take() {
                    Some(Value::Object(object)) => Thrown::from_object(object).into_error(),
                    _ => internal_error!("no exception is pending"),
                };
                // The body has no handler for it.
                self.aot2_frame_failed(error)
            }
            Aot2Exit::Deopt { pc } => {
                if pc == Aot2Exit::NO_EFFECT && self.aot2.recorded.is_empty() {
                    return Some(Err(internal_error!("a compiled body refused to start")));
                }
                if !is_loop {
                    self.count_aot2_leave(frame.function, number);
                }
                let leave = self.rebuild(true);
                self.aot2.skip = self.call_stack.current().is_some_and(|top| top.ip() == 0);
                leave
            }
        }
    }

    /// The exception leaves the current frame, whose handlers, if it has
    /// any, do not cover where it was thrown: position zero has none.
    fn aot2_frame_failed(&mut self, error: NativeError) -> Option<Leave> {
        self.set_position(0);
        Some(Err(error))
    }

    /// Does what `Return` does for a frame whose registers are empty.
    fn return_from_aot2(&mut self, frame: Frame, value: Value, stop: usize) -> Option<Leave> {
        if frame.returns_to_native_loop() {
            return self.return_to_native_loop(frame, value, stop);
        }
        let this = if frame.kind().prefix() > 0 {
            self.registers.take_defined(frame.base() - 1)
        } else {
            None
        };
        let value = match (frame.kind(), &this) {
            (CallKind::Constructor, Some(object)) => object.clone(),
            _ => value,
        };
        self.call_stack.pop_for_return();
        self.registers.release_prepared(frame.start(), frame.base());
        drop(this);
        let Some(destination) = frame.destination() else {
            return Some(Ok(BatchExit::Returned(value)));
        };
        if self.call_stack.depth() == stop {
            return Some(Ok(BatchExit::Returned(value)));
        }
        if let Some(caller) = self.call_stack.current() {
            self.registers
                .put(caller.base() + destination.index(), value);
        }
        self.due_work()
    }

    /// The body for a frame, what it gets as `this`, and how many arguments,
    /// if the frame is one a body can stand in for.
    #[inline]
    fn enterable(&mut self, frame: Frame) -> Option<Enterable> {
        let (number, body) = self.code.aot2()?.entry(frame.function)?;
        let mut count = self.code.facts(frame.function).parameters as usize;
        let mut references = self.code.references(frame.function);
        if frame.kind() == CallKind::Closure {
            references |= body.closure?.references << count;
            count += usize::from(self.code.function(frame.function).captures);
        }
        if !self.stands_in(frame)
            || count > MAX_ARGUMENTS
            || self.holds_other_reference(frame.base(), count, references)
            || !self.are_wanted(frame.base(), body.wants)
        {
            return None;
        }
        let this = self.entered_as(frame)?;
        Some(Enterable {
            number,
            body,
            this,
            count,
            references,
        })
    }

    /// Whether a body can stand in for a frame like this one now.
    #[inline(always)]
    pub(super) fn stands_in(&self, frame: Frame) -> bool {
        self.aot2.nested < NESTING
            && self.aot2.shadows.len() + SPARE <= SHADOWS
            && !frame.has_extras()
            && !frame.keeps_arguments()
            && !frame.discards_result()
            && self.argument_origin == crate::calls::callback_binding::ArgumentOrigin::Php
            && self.debugger.is_none()
            && !self.count_instructions
    }

    /// What a body gets as `this` in place of the frame.
    #[inline(always)]
    pub(super) fn entered_as(&mut self, frame: Frame) -> Option<Entered> {
        Some(match frame.kind() {
            CallKind::Function => Entered::None,
            CallKind::Method | CallKind::Constructor => {
                match self.registers.stored_at(frame.start()) {
                    Some(Some(Value::Object(object))) => {
                        let object = Value::Object(object.clone());
                        Entered::Object(self.request_heap_mut().import(object))
                    }
                    _ => {
                        let depth = self.call_stack.depth() - 1;
                        let called = self
                            .call_stack
                            .called(depth)
                            .or_else(|| self.code.facts(frame.function).class())?;
                        let number = self.aot2.class_number(called);
                        if number == super::abi::NO_CLASS {
                            return None;
                        }
                        Entered::Class(number)
                    }
                }
            }
            CallKind::Closure => {
                let Some(Some(Value::Object(closure))) = self.registers.stored_at(frame.start())
                else {
                    return None;
                };
                let closure = closure.clone();
                self.entered_closure(frame.function, &closure)?
            }
        })
    }

    /// What the body of a closure gets as `this`, if the object is still
    /// what its expression made: `bindTo()` changes the class around it.
    pub(super) fn entered_closure(
        &mut self,
        function: FunctionIndex,
        closure: &Shared<Object>,
    ) -> Option<Entered> {
        let row = self.code.aot2()?.entry(function)?.1.closure?;
        let native = closure.native.borrow();
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        if state.origin != ClosureOrigin::Lexical || state.statics.is_some() {
            return None;
        }
        let (scope, context) = match (row.scope, &state.context) {
            (None, None) => return Some(Entered::None),
            (Some(scope), Some(context)) => (self.aot2.class_index(scope)?, context),
            _ => return None,
        };
        if context.scope.index != scope {
            return None;
        }
        match &context.receiver {
            Some(this) if !row.is_static => {
                let class = this.class.as_any().downcast_ref::<Class>()?;
                if class.index != scope && !class.derives_from_index(scope) {
                    return None;
                }
                let this = Value::Object(this.clone());
                Some(Entered::Object(self.request_heap_mut().import(this)))
            }
            None if row.is_static => {
                let number = self.aot2.class_number(context.called.index);
                (number != super::abi::NO_CLASS).then_some(Entered::Class(number))
            }
            _ => None,
        }
    }

    /// Notes that the function of a closure is entered next.
    pub(super) fn enter_closure(&mut self, closure: Shared<Object>) {
        let place = self.aot2.shadows.len();
        self.aot2.closures.push((place, closure));
    }

    /// Whether one of the `count` argument registers from `base` holds a PHP
    /// reference that is none of `references`.
    #[inline(always)]
    fn holds_other_reference(&self, base: usize, count: usize, references: u64) -> bool {
        (0..count)
            .filter(|&index| references >> index & 1 == 0)
            .any(|index| {
                matches!(
                    self.registers.stored_at(base + index),
                    Some(Some(Value::Reference(_)))
                )
            })
    }

    #[inline(always)]
    pub(super) fn count_aot2_entry(&mut self, number: u32) {
        if let Some(code) = self.code.aot2() {
            code.program.count_entry(number, &mut self.aot2.until_count);
        }
    }

    #[cold]
    pub(super) fn count_aot2_leave(&mut self, function: FunctionIndex, number: u32) {
        // A class is loaded once. That says nothing about the body.
        let loads = match &self.aot2.leave {
            Some(Err(error)) => crate::autoload::ClassMiss::is(error),
            _ => false,
        };
        if !loads
            && self
                .code
                .aot2()
                .is_some_and(|code| code.program.count_leave(number))
        {
            self.code.disable_aot2(function);
        }
        self.code.share_with_fast_tier(function);
    }
}

impl Aot2Finish for Vm {
    /// A body whose caller waits on the shadow stack ends in the interpreter
    /// right where it left, so that the caller stays in compiled code. A
    /// body the interpreter entered leaves to that interpreter, and one that
    /// leaves because the outer interpreter has to act first (a class to
    /// load, a destructor, a declaration) takes its callers along.
    #[inline]
    fn finish_left(&mut self, func_id: u32) -> Option<Aot2Exit> {
        let state = &self.aot2;
        if state.shadows.len() <= state.entry
            || state.leave.is_some()
            || state.lifted.is_some()
            || state.answer.is_some()
            || !self.code.aot2()?.program.observes(func_id)
        {
            return None;
        }
        self.finish_here(func_id)
    }
}

impl Vm {
    #[cold]
    #[inline(never)]
    fn finish_here(&mut self, number: u32) -> Option<Aot2Exit> {
        if self.due_work().is_some() || self.object_ids.has_due() || !self.aot2_world_holds() {
            return None;
        }
        let function = self.aot2_function(number)?;
        let caller = self.aot2.shadows.last()?.frame;
        // For `func_num_args()` and a trace: what the caller's code sent.
        let facts = self.code.facts(function);
        if facts.required < facts.parameters
            && let Some(calling) = self.aot2_function(caller.func_id)
            && let Some((_, sent)) = sent_by(&self.code, calling, caller)
            && sent < usize::from(facts.parameters)
        {
            self.record_passed(sent);
        }
        self.count_aot2_leave(function, number);
        self.flush_shadows();
        let place = (self.call_stack.depth(), self.registers.len());
        let first = self.rebuild(false);
        let exit = self.run_callee(place, first, None);
        Some(exit)
    }
}

pub(super) use super::abi::MAX_ARGUMENTS;

/// A body that can stand in for a frame.
struct Enterable {
    number: u32,
    body: CompiledBody,
    this: Entered,
    /// How many words it is called with, and which are PHP references.
    count: usize,
    references: u64,
}

pub(super) enum Entered {
    Object(Aot2Val),
    Class(u32),
    None,
}

fn take_slot(waiting: &mut Vec<(u16, Value)>, slot: u16) -> Option<Value> {
    let at = waiting.iter().position(|(held, _)| *held == slot)?;
    Some(waiting.swap_remove(at).1)
}
