//! Runs a short callback of a built-in without going back to the
//! interpreter loop between one element and the next.
//!
//! ```php
//! usort($posts, fn ($a, $b) => $b['created'] <=> $a['created']);
//! ```
//!
//! Such a body is a few instructions that read its arguments, compute and
//! return. The built-in's step (`calls::native_loop_returns`) then costs
//! more than the body: the return takes the general way out, and the loop
//! looks at the frame as at any new one. So the step runs the body itself.
//!
//! The frame is there, as for any callback, and so is everything in it. Where
//! this loop cannot go on, the interpreter loop does, at that instruction:
//! a loop, a call that gets a frame, a warning, a value to convert.
//!
//! A sort makes many more comparisons than it has elements, so it gets a loop
//! of its own, `Machine::run_sort`: the next pair goes from the sort to the
//! parameters, and the integer that comes back to the sort.

use phera_bytecode::{BinaryOp, ConstId, Instruction, Reg};
use phera_value::Value;
use smallvec::SmallVec;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::fast_calls::return_fits;
use crate::calls::frame::Frame;
use crate::calls::literal_operands::literal_step;
use crate::calls::native_loop_steps::{LoopArguments, LoopTurn};
use crate::calls::native_loops::Repeat;
use crate::calls::native_sorts::NativeSort;
use crate::calls::prepared_call::CallKind;
use crate::calls::registers::{WINDOW, Window};
use crate::code_table::CodeTable;
use crate::fast::{ScalarStep, array_index_step, quiet_index_step, scalar_step_with_reads};
use crate::fast_values::order_step;
use crate::function_facts::FunctionFacts;

/// How far a body ran.
pub(super) enum BodyEnd {
    /// To its `return` before instruction `next`, of this register or of
    /// nothing. The return itself has not happened.
    Returned { source: Option<Reg>, next: usize },
    /// The interpreter loop goes on with this.
    Left(Step),
}

/// The longest body worth a look.
const LONGEST: usize = 64;

impl FunctionFacts {
    /// Whether [`Machine::run_callback_body`] can run the function: no loops,
    /// and only instructions that leave nothing beside the frame's registers.
    pub(super) fn has_short_body(&self) -> bool {
        let flags = self.call_flags.get();
        if flags & Self::CALL_BODY_SEEN != 0 {
            return flags & Self::CALL_SHORT_BODY != 0;
        }
        let short = self.registers as usize <= WINDOW && is_short(&self.instructions);
        let short_flag = if short { Self::CALL_SHORT_BODY } else { 0 };
        self.call_flags
            .set(flags | Self::CALL_BODY_SEEN | short_flag);
        short
    }
}

fn is_short(code: &[Instruction]) -> bool {
    use Instruction as I;
    code.len() <= LONGEST
        && code.iter().enumerate().all(|(index, instruction)| {
            crate::fast_tier::lower::jump_target(*instruction)
                .is_none_or(|target| target.index() > index)
                && matches!(
                    instruction,
                    I::Nop
                        | I::Jump { .. }
                        | I::JumpIf { .. }
                        | I::JumpIfNot { .. }
                        | I::JumpIfNull { .. }
                        | I::JumpIfNotNull { .. }
                        | I::BinaryBranch { .. }
                        | I::BinaryBranchIf { .. }
                        | I::BinaryIntBranch { .. }
                        | I::BinaryIntBranchIf { .. }
                        | I::InstanceOf { .. }
                        | I::InstanceOfBranch { .. }
                        | I::InstanceOfBranchIf { .. }
                        | I::LoadInt { .. }
                        | I::LoadBool { .. }
                        | I::LoadNull { .. }
                        | I::LoadConst { .. }
                        | I::FetchThis { .. }
                        | I::ThisOrNull { .. }
                        | I::Move { .. }
                        | I::Assign { .. }
                        | I::AssignTake { .. }
                        | I::AssignConst { .. }
                        | I::AssignOp { .. }
                        | I::AssignOpTake { .. }
                        | I::Binary { .. }
                        | I::BinaryInt { .. }
                        | I::Unary { .. }
                        | I::Cast { .. }
                        | I::BuiltinUnary { .. }
                        | I::NamespacedBuiltin { .. }
                        | I::GuardBuiltin { .. }
                        | I::CallNativeDirect { .. }
                        | I::CallMethod { .. }
                        | I::InitMethodCall { .. }
                        | I::CallDirect { .. }
                        | I::Call { .. }
                        | I::InLiteralArray { .. }
                        | I::ArrayKeyExists { .. }
                        | I::NewArray { .. }
                        | I::ArraySet { .. }
                        | I::ArrayPush { .. }
                        | I::FetchIndex { .. }
                        | I::FetchProp { .. }
                        | I::Fetch { .. }
                        | I::FetchConstant { .. }
                        | I::FetchClassConstant { .. }
                        | I::Clear { .. }
                        | I::ClearSet { .. }
                        | I::Return { .. }
                        | I::ReturnNull
                )
        })
}

impl<'a> Machine<'a> {
    /// Runs `frame`, the one on top, from its first instruction. Its function
    /// [`has_short_body`](FunctionFacts::has_short_body).
    pub(super) fn run_callback_body<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        facts: &'a FunctionFacts,
    ) -> BodyEnd {
        let code: &'a CodeTable = self.code;
        let constants = &code.unit_cache(facts).constants;
        let stream: &'a [Instruction] = &facts.instructions;
        let mut ip = 0;
        loop {
            let instruction = {
                let Some(ref mut slots) = self.registers.window_at(frame.base()) else {
                    return BodyEnd::Left(Step::Switched(ip));
                };
                loop {
                    let Some(instruction) = stream.get(ip) else {
                        return BodyEnd::Left(Step::Switched(ip));
                    };
                    ip += 1;
                    let receiver = |window: &Window| {
                        if frame.kind() == CallKind::Function {
                            return None;
                        }
                        let Some(Value::Object(this)) = window.receiver() else {
                            return None;
                        };
                        Some(Value::Object(this.clone()))
                    };
                    let literal =
                        |slots: &mut Window<'_>, ip: &mut usize, read, constant: ConstId| {
                            match constants.get(constant.index()) {
                                Some(value) => {
                                    literal_step::<GUARDED, _>(value, read, stream, slots, ip)
                                }
                                None => ScalarStep::Fallback,
                            }
                        };
                    let mut step = scalar_step_with_reads::<GUARDED, _>(
                        instruction,
                        slots,
                        &mut ip,
                        receiver,
                        literal,
                    );
                    if step == ScalarStep::Fallback {
                        step = match *instruction {
                            Instruction::FetchIndex {
                                dst,
                                base,
                                index,
                                mode,
                                ..
                            } if !mode.warns() => {
                                let operands = (dst, base, index);
                                let (step, next) = quiet_index_step::<GUARDED, _>(
                                    operands,
                                    stream,
                                    slots.lent(),
                                    ip,
                                );
                                ip = next;
                                step
                            }
                            Instruction::FetchIndex {
                                dst, base, index, ..
                            } => array_index_step::<GUARDED, _>(dst, base, index, slots.lent()),
                            Instruction::Binary {
                                op: BinaryOp::Spaceship,
                                dst,
                                lhs,
                                rhs,
                            } => order_step::<GUARDED, _>(slots, dst, (lhs, rhs)),
                            Instruction::CallNativeDirect { .. } => {
                                super::window_natives::call_in_window::<GUARDED, _>(
                                    &mut self.natives,
                                    code,
                                    self.classes,
                                    facts,
                                    instruction,
                                    &mut slots.lent(),
                                )
                            }
                            _ => ScalarStep::Fallback,
                        };
                    }
                    match step {
                        ScalarStep::Fallback => break instruction,
                        ScalarStep::Released if GUARDED && self.ids.has_doomed() => {
                            self.publish(ip);
                            return BodyEnd::Left(Step::Switched(ip));
                        }
                        _ => {}
                    }
                }
            };
            let source = match *instruction {
                Instruction::Return { src } => Some(src),
                Instruction::ReturnNull => None,
                _ => {
                    let mut work = self.work;
                    let position = Position { frame, ip };
                    let step =
                        self.step_outlined::<GUARDED>(instruction, &position, facts, &mut work);
                    self.work = work;
                    match step {
                        Step::Done(next) if !(GUARDED && self.ids.has_doomed()) => {
                            ip = next;
                            continue;
                        }
                        Step::Done(next) => {
                            self.publish(next);
                            return BodyEnd::Left(Step::Switched(next));
                        }
                        // The interpreter loop runs the instruction again: it
                        // has changed nothing.
                        Step::Slow => return BodyEnd::Left(Step::Switched(ip - 1)),
                        step => return BodyEnd::Left(step),
                    }
                }
            };
            return BodyEnd::Returned { source, next: ip };
        }
    }

    /// Goes on with a sort whose callback has a short body and just
    /// returned the value in register `source` of `frame`: takes that as the
    /// answer, and runs the comparisons that follow in the same frame.
    /// `None`, with nothing changed, for a value that is no integer.
    ///
    /// The frame, and what `repeat` says about it, are as
    /// `Machine::repeat_callback` checked them.
    pub(super) fn run_sort<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        repeat: &Repeat,
        source: Reg,
    ) -> Option<Step> {
        if !repeat
            .returns
            .is_none_or(|mask| return_fits(mask, &Value::Int(0)))
        {
            return None;
        }
        let at = self.stack.native_loops.len().checked_sub(1)?;
        let depth = self.stack.depth();
        if !self.stack.native_loops[at].steps_quietly(depth, &Value::Int(0)) {
            return None;
        }
        // The loop has it back before anything but these bodies runs.
        let mut sort = self.stack.native_loops[at].sort.take()?;
        let end = self.compare_on::<GUARDED>(&mut sort, frame, repeat, source);
        self.stack.native_loops[at].sort = Some(sort);
        let turn = match end {
            SortEnd::Look(next) => return next.map(Step::Switched),
            SortEnd::Left(step) => return Some(step),
            SortEnd::Done => {
                self.drop_callback_frame(frame);
                return Some(self.finish_loop());
            }
            SortEnd::Turn(turn) => turn,
        };
        self.drop_callback_frame(frame);
        Some(self.hand_to_native_loop(turn))
    }

    fn compare_on<const GUARDED: bool>(
        &mut self,
        sort: &mut NativeSort,
        frame: Frame,
        repeat: &Repeat,
        mut source: Reg,
    ) -> SortEnd {
        let base = repeat.base;
        let (left, right) = (repeat.place(0), repeat.place(1));
        let facts = self.code.facts(frame.function);
        let types = self.code.parameter_masks(frame.function);
        let typed = |index: usize| repeat.typed && facts.is_typed(index);
        // One look into the closure for all the comparisons.
        let captures = match repeat.captures {
            true => self.captures_of(frame),
            false => SmallVec::new(),
        };
        // Where the `return` is, once a body has run here.
        let mut returns_at = None;
        loop {
            let Some(Some(Value::Int(order))) = self.registers.stored_at(base + source.index())
            else {
                return SortEnd::Look(returns_at);
            };
            let order = *order;
            self.registers.release_locals::<GUARDED>(self.ids, base);
            if GUARDED && self.ids.has_doomed() {
                return SortEnd::Turn(LoopTurn::Returned(Value::Int(order)));
            }
            sort.answer_number(order);
            match sort.next_pair() {
                None => {}
                Some(Ok(())) => return SortEnd::Done,
                Some(Err(error)) => return SortEnd::Turn(LoopTurn::Failed(error)),
            }
            let [first, second] = sort.arguments();
            // Most types say it by themselves; a class needs the longer look.
            let fits = |index: usize, value: &Value| {
                !typed(index)
                    || types
                        .get(index)
                        .is_some_and(|mask| mask.intersects(crate::types::own_type(value)))
            };
            let plain = fits(0, &first) && fits(1, &second);
            self.registers
                .grow_to(base + repeat.window + repeat.surplus);
            self.registers.put_empty(left, first);
            self.registers.put_empty(right, second);
            if !plain && !self.window_types_fit(frame, repeat) {
                let pair = (self.registers.take(left), self.registers.take(right));
                return SortEnd::Turn(LoopTurn::Call(LoopArguments::two(pair.0, pair.1)));
            }
            for (index, value) in &captures {
                let register = base + repeat.parameters + index;
                self.registers
                    .put_empty(register, crate::fast::duplicate(value));
            }
            if self.spend_work() {
                self.publish(0);
                return SortEnd::Left(Step::Yield);
            }
            match self.run_callback_body::<GUARDED>(frame, facts) {
                BodyEnd::Returned {
                    source: Some(register),
                    next,
                } => {
                    source = register;
                    returns_at = Some(next - 1);
                }
                BodyEnd::Returned { source: None, next } => {
                    return SortEnd::Look(Some(next - 1));
                }
                BodyEnd::Left(step) => return SortEnd::Left(step),
            }
        }
    }
}

/// Why [`Machine::run_sort`] stops.
enum SortEnd {
    /// The interpreter loop goes on at this `return`; `None` when it is the
    /// one that the sort was entered with.
    Look(Option<usize>),
    /// A body goes on in the interpreter loop.
    Left(Step),
    /// The variable holds the sorted array.
    Done,
    /// The VM goes on with the built-in.
    Turn(LoopTurn),
}
