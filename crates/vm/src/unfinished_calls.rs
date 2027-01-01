//! What a call that is never made lets go of.
//!
//! ```php
//! (new Mailer)->send(new Mail, throw new Exception);   // the mail, then the mailer
//! f(new A, g(new B, throw new Exception));             // B, then A
//! ```
//!
//! PHP leaves the calls that a frame was preparing before anything else of
//! the frame, the innermost first. Each gives up its arguments, its object or
//! closure, and then the arguments that a variadic parameter collects by name.

use phera_bytecode::{Function, Instruction, Reg, Symbol};
use phera_value::{Object, Shared, Value};
use smallvec::SmallVec;

use crate::{
    Vm,
    calls::{
        call_state::CallTarget,
        frame::Frame,
        prepared_call::{CallDetails, CallKind, PreparedCall, PreparedCallee},
        registers::Registers,
    },
    classes::Invocation,
    fast_tier::lower::{inst_overwrites_reg, visit_reads},
};

/// Moves what is in the registers of `range` to `values`.
pub(crate) fn take(
    values: &mut Vec<Value>,
    registers: &mut Registers,
    range: std::ops::Range<usize>,
) {
    values.extend(range.filter_map(|index| registers.take_defined(index)));
}

/// Moves what an unfinished call holds to `values`, the first to release
/// first. Its arguments end at `sent`. Its object is not among them when that
/// is `this`, which such a call does not hold in PHP.
pub(crate) fn leave_call(
    registers: &mut Registers,
    (call, details): (&PreparedCall, Option<CallDetails>),
    sent: usize,
    this: Option<&Shared<Object>>,
    values: &mut Vec<Value>,
) {
    let (start, first) = (call.start(), call.base());
    // PHP runs no destructor for an object it did not construct.
    if (call.kind == CallKind::Constructor || call.callee == PreparedCallee::Constructed)
        && let Some(Some(Value::Object(object))) = registers.stored_at(start)
    {
        object.mark_destructed();
    }
    let CallDetails { callee, named } = details.unwrap_or_default();
    // A built-in method and `__call` keep their object here.
    let context = callee.and_then(|callee| match callee.target {
        CallTarget::Method { context, .. } => Some(context),
        CallTarget::Magic(magic) => Some(magic.context.clone()),
        _ => None,
    });
    let receiver = context.and_then(|context| {
        let receiver = context.receiver?;
        if context.invocation == Invocation::Constructor {
            receiver.mark_destructed();
        }
        let own = this.is_some_and(|this| Shared::ptr_eq(this, &receiver));
        (!own).then_some(Value::Object(receiver))
    });
    let before = values.len();
    take(values, registers, first..sent);
    // The arguments that a variadic parameter collects by name came after all
    // others.
    let collected = values.len().saturating_sub(named.extra.len()).max(before);
    let collected = values.split_off(collected);
    take(values, registers, start..first);
    values.extend(receiver);
    values.extend(collected);
}

/// The object of an unfinished method call.
pub(crate) fn receiver_of(
    registers: &Registers,
    (call, details): (&PreparedCall, Option<&CallDetails>),
) -> Option<Shared<Object>> {
    let described = details
        .and_then(|details| details.callee.as_ref())
        .and_then(|callee| match &callee.target {
            CallTarget::Method { context, .. } => context.receiver.clone(),
            CallTarget::Magic(magic) => magic.context.receiver.clone(),
            _ => None,
        });
    described.or_else(|| match registers.stored_at(call.start()) {
        Some(Some(Value::Object(receiver))) if call.kind == CallKind::Method => {
            Some(receiver.clone())
        }
        _ => None,
    })
}

/// Empties the registers of `range` that hold `object`.
pub(crate) fn forget(
    registers: &mut Registers,
    object: &Shared<Object>,
    range: impl Iterator<Item = usize>,
) {
    for index in range {
        if let Some(Some(Value::Object(held))) = registers.stored_at(index)
            && Shared::ptr_eq(held, object)
        {
            drop(registers.take_defined(index));
        }
    }
}

/// What goes before the other temporaries, as a scan of the code finds it.
enum Unfinished {
    /// The innermost call that has a record.
    Recorded,
    /// Those arguments of a direct call that are there, or the operands of the
    /// instruction that failed.
    Values(SmallVec<[Reg; 4]>),
}

/// The unfinished calls of a frame that stopped before instruction `ip`, the
/// innermost first, as far as they are needed to find the owner of each of
/// `held`. A direct call has no record, and its arguments are temporaries like
/// any other:
///
/// ```php
/// two(new A, two(new B, throw new Exception));         // B, then A
/// $list = [new A, two(new B, throw new Exception)];    // B, then the array
/// ```
///
/// What comes next for a temporary says what it is: an argument is not read
/// before its call. The operands of the instruction that failed are the first
/// to go. The second list has those that nothing reads any more, which PHP
/// does not have: `$object` once `$object->call(` holds it, or an array that
/// went into another one.
fn unfinished(
    function: &Function,
    symbols: &[Symbol],
    ip: usize,
    mut held: SmallVec<[Reg; 8]>,
) -> (Vec<Unfinished>, SmallVec<[Reg; 8]>) {
    let mut calls = Vec::new();
    let mut unread = SmallVec::new();
    // A call that could not be prepared has no record, but its `Call` follows.
    let before = ip
        .checked_sub(1)
        .and_then(|at| function.instructions.get(at));
    let mut inner = usize::from(before.is_some_and(prepares_call));
    if let Some(failed) = before {
        let mut read = reads_of(function, *failed, &held);
        if let Instruction::ArrayPush { array, .. }
        | Instruction::ArrayFill { array, .. }
        | Instruction::ArrayPushReference { array, .. }
        | Instruction::ArraySpread { array, .. }
        | Instruction::ArraySet { array, .. }
        | Instruction::ArraySetReference { array, .. } = failed
        {
            // The literal is what the instruction makes.
            read.retain(|register| register != array);
        }
        if let Instruction::ArraySet { .. }
        | Instruction::ArraySetReference { .. }
        | Instruction::FetchIndex { .. } = failed
        {
            // PHP lets go of the value before its key, and of an index before
            // what it is an index of.
            read.reverse();
        }
        held.retain(|register| !read.contains(register));
        if !read.is_empty() {
            calls.push(Unfinished::Values(read));
        }
    }
    for instruction in function.instructions.iter().skip(ip) {
        if held.is_empty() {
            break;
        }
        if prepares_call(instruction) {
            inner += 1;
        } else if let Instruction::Call { .. } = instruction {
            match inner.checked_sub(1) {
                Some(left) => inner = left,
                None => calls.push(Unfinished::Recorded),
            }
        }
        let read = reads_of(function, *instruction, &held);
        held.retain(|register| {
            let is_read = read.contains(register);
            let ends = is_read || inst_overwrites_reg(*instruction, *register);
            if ends && !is_read {
                unread.push(*register);
            }
            !ends
        });
        let is_call = match instruction {
            Instruction::CallDirect { .. } => true,
            Instruction::CallNativeDirect {
                function, count, ..
            } => symbols
                .get(function.index())
                .is_some_and(|symbol| !takes_operands(&symbol.name, *count)),
            _ => false,
        };
        if is_call && !read.is_empty() {
            calls.push(Unfinished::Values(read));
        }
    }
    unread.extend(held);
    (calls, unread)
}

/// The registers of `held` that `instruction` reads.
fn reads_of(function: &Function, instruction: Instruction, held: &[Reg]) -> SmallVec<[Reg; 4]> {
    let mut read = SmallVec::new();
    let mut note = |register| {
        if held.contains(&register) && !read.contains(&register) {
            read.push(register);
        }
    };
    match instruction {
        // The fast tier has no use for these.
        Instruction::SendSpread { src }
        | Instruction::ReturnReference { src }
        | Instruction::InitStatic { src, .. }
        | Instruction::NewDynamic { class: src } => note(src),
        Instruction::DynamicMethodCall {
            receiver: first,
            method: second,
        }
        | Instruction::DynamicInstanceOf {
            source: first,
            class: second,
            ..
        }
        | Instruction::DynamicInstanceOfBranch {
            src: first,
            class: second,
            ..
        }
        | Instruction::DynamicInstanceOfBranchIf {
            src: first,
            class: second,
            ..
        }
        | Instruction::FetchDynamicClassConstant {
            class: first,
            name: second,
            ..
        } => {
            note(first);
            note(second);
        }
        _ => visit_reads(function, instruction, &mut note),
    }
    read
}

/// Whether PHP compiles a call to the built-in function `name` with `count`
/// arguments to an instruction with operands (`ZEND_FRAMELESS_ICALL`). Those
/// stay among the temporaries:
///
/// ```php
/// $list = [new A, max(new B, throw new Exception)];       // the array, then B
/// $list = [new A, max(1, new B, throw new Exception)];    // B, then the array
/// ```
fn takes_operands(name: &str, count: u16) -> bool {
    match count {
        // `min($a, $b)` and `max($a, $b)`, which have names of their own.
        2 if name.ends_with(phera_source::TWO_ARGUMENTS) => true,
        0 | 1 => true,
        2 => matches!(
            name,
            "array_key_exists"
                | "class_exists"
                | "dirname"
                | "implode"
                | "in_array"
                | "preg_match"
                | "property_exists"
                | "str_contains"
                | "str_starts_with"
                | "strpos"
                | "strstr"
                | "strtr"
                | "substr"
                | "trim"
        ),
        3 => matches!(
            name,
            "in_array" | "preg_replace" | "str_replace" | "strpos" | "strstr" | "strtr" | "substr"
        ),
        _ => false,
    }
}

fn prepares_call(instruction: &Instruction) -> bool {
    matches!(
        instruction,
        Instruction::InitCall { .. }
            | Instruction::InitMethodCall { .. }
            | Instruction::InitStaticCall { .. }
            | Instruction::InitDynamicCall { .. }
            | Instruction::InitUserCallback { .. }
            | Instruction::New { .. }
            | Instruction::NewDynamic { .. }
    )
}

impl Vm {
    /// Releases the calls that `frame`, the innermost one, was preparing in
    /// registers from `from` up, as unwinding does; an object waiting for its
    /// constructor gets no destructor. `temporaries` are the registers of the
    /// frame that go too.
    pub(crate) fn abandon_frame_calls(
        &mut self,
        frame: &Frame,
        from: usize,
        temporaries: impl Iterator<Item = Reg>,
    ) {
        let base = frame.base();
        let held: SmallVec<[Reg; 8]> = temporaries
            .filter(|register| {
                let index = base + register.index();
                self.registers.owns_any(index, index + 1)
            })
            .collect();
        // An owner counts even when it is not the last one: another can be in
        // a register that goes with it, as in `f($x, $x, [$x = null, bad()])`.
        let (calls, unread) = match held.is_empty() {
            true => Default::default(),
            false => unfinished(
                self.code.function(frame.function),
                &self.code.unit(frame.function).symbols,
                frame.ip(),
                held,
            ),
        };
        let mut sent = self.registers.len();
        let mut values = Vec::new();
        for register in unread {
            // The last owner stays, to go with the other temporaries.
            let index = base + register.index();
            if !self.registers.frees_any(index, index + 1) {
                self.registers.clear_arguments(index, 1);
            }
        }
        for call in calls {
            match call {
                Unfinished::Recorded => {
                    self.leave_recorded_call(from, &mut sent, &mut values);
                }
                Unfinished::Values(registers) => {
                    let arguments = registers.iter().map(|register| base + register.index());
                    values.extend(arguments.filter_map(|index| self.registers.take_defined(index)));
                }
            }
        }
        while self.leave_recorded_call(from, &mut sent, &mut values) {}
        if !values.is_empty() {
            values.reverse();
            self.object_ids.release_later(values);
        }
    }

    /// The same for `frame` as a whole, when it ends.
    pub(crate) fn abandon_calls_of(&mut self, frame: &Frame) {
        let function = self.code.function(frame.function);
        let locals = u16::try_from(function.locals.len()).unwrap_or(u16::MAX);
        let temporaries = (locals..function.registers).map(Reg);
        self.abandon_frame_calls(frame, frame.start(), temporaries);
    }

    /// Releases the calls prepared in registers from `from` up, where nothing
    /// else can hold what they do.
    pub(crate) fn abandon_calls(&mut self, from: usize) {
        let mut sent = self.registers.len();
        let mut values = Vec::new();
        while self.leave_recorded_call(from, &mut sent, &mut values) {}
        if !values.is_empty() {
            values.reverse();
            self.object_ids.release_later(values);
        }
    }

    /// Takes the innermost call with a record, when its window is at `from` or
    /// above. Its arguments end at `sent`.
    fn leave_recorded_call(
        &mut self,
        from: usize,
        sent: &mut usize,
        values: &mut Vec<Value>,
    ) -> bool {
        if !self.call_stack.has_calls_from(from) {
            return false;
        }
        let Ok((call, details)) = self.call_stack.pop_call() else {
            return false;
        };
        let start = call.start();
        if details.is_none() && !self.registers.owns_any(start, *sent) {
            // No release here can run PHP code.
            // The window starts above the registers in use before the first
            // argument is there.
            self.registers
                .clear_arguments(start, sent.saturating_sub(start));
        } else {
            let call = (&call, details);
            leave_call(&mut self.registers, call, *sent, None, values);
        }
        *sent = start;
        true
    }
}
