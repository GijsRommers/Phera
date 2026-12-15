//! The full meaning of every instruction.
//!
//! The hot loop handles an instruction itself when its operands are what
//! they usually are. Everything else arrives here: a reference, a variable
//! that was never assigned, a conversion, a class seen for the first time.
//! Operands are read in the order PHP reads them, and an instruction that
//! fails leaves its destination as it was.

use phera_bytecode::{
    BinaryOp, BuiltinFrame, BuiltinUnary, CallResult, CallbackArguments, CaptureKind,
    ClosureBinding, FetchMode, IncDec, Instruction, Path, PathId, Reg, Step, SymbolId, TypeMask,
    UNRESERVED_ARRAY_CAPACITY, WordOp, WordOpcode,
};
use phera_source::deprecations::{self, ItemKind};

use super::array::WordArray;
use super::calls::{Callee, Flow, Pending};
use super::classes::{is, visibility_name};
use super::errors::Severity;
use super::frame::{FRAME_CLOSURE, NONE};
use super::heap::WordClosure;
use super::places::{Gather, Place};
use super::val::WordVal;
use super::{Res, Unwind, WordVm};

/// The most instructions one fused word stands for: a method call with its
/// receiver, its arguments and the cleanup.
const FUSED: usize = 8;

impl<'p> WordVm<'p> {
    /// Runs one word the general way. The frame's `ip` is already behind it.
    #[cold]
    #[inline(never)]
    pub(super) fn slow(&mut self, op: WordOp) -> Res<Flow> {
        let function = self.function();
        self.frame_mut().step = 0;
        if let Some(instruction) = op.decode(&function.word.aux) {
            return self.general(instruction);
        }
        let mut parts = [Instruction::Nop; FUSED];
        let mut count = 0;
        let symbols: Vec<SymbolId> = self
            .program
            .kernels
            .iter()
            .map(|&(symbol, _)| symbol)
            .collect();
        let expanded = op.expand(
            function.word.sites,
            function.word.arguments,
            &symbols,
            |part| {
                if let Some(slot) = parts.get_mut(count) {
                    *slot = part;
                }
                count += 1;
            },
        );
        if expanded.is_none() || count > FUSED {
            return self.unsupported("this instruction");
        }
        for (step, &part) in parts[..count].iter().enumerate() {
            self.frame_mut().step = step as u8;
            match self.general(part)? {
                Flow::Next => {}
                // Only the last part of a word leaves it.
                flow => return Ok(flow),
            }
        }
        self.frame_mut().step = 0;
        Ok(Flow::Next)
    }

    /// Both operands. `$a > $b` is `$b < $a` in PHP, so there the right one
    /// is looked at first, which the order of two warnings shows.
    fn operands(&mut self, op: BinaryOp, lhs: Reg, rhs: Reg) -> Res<(WordVal, WordVal)> {
        let swapped = matches!(op, BinaryOp::Greater | BinaryOp::GreaterEqual);
        let (first, second) = if swapped { (rhs, lhs) } else { (lhs, rhs) };
        let was_set = !self.peek(first.0).is_undef();
        let mut one = self.operand(first)?;
        let two = self.operand(second)?;
        if was_set {
            // An error handler that ran for the second one can have assigned
            // to the first.
            one = self.peek(first.0).or_null();
        }
        Ok(if swapped { (two, one) } else { (one, two) })
    }

    /// The value and the key of an element in an array literal. The value is
    /// the caller's.
    fn element(&mut self, key: Reg, src: Reg) -> Res<(WordVal, WordVal)> {
        let was_set = !self.peek(src.0).is_undef();
        self.operand(src)?;
        let mut index = self.operand(key)?;
        if self.raw(key.0).is_undef() {
            // Only a null that was assigned is deprecated as a key.
            index = WordVal::EMPTY_STR;
        }
        let value = if was_set {
            self.peek(src.0).or_null()
        } else {
            WordVal::NULL
        };
        Ok((index, self.heap.own(value)))
    }

    /// `$order->total = $value` where the assignment is itself a value: a
    /// typed property converts what it is given, and the temporary `src`
    /// holds the converted value afterwards.
    fn assigning(&mut self, src: Reg, assign: impl FnOnce(&mut Self, WordVal) -> Res) -> Res {
        let value = self.owned(src)?;
        if src.index() < self.function().locals as usize {
            return assign(self, value);
        }
        let (assigned, converted) = self.noting_conversion(|vm| assign(vm, value));
        if !converted.is_undef() {
            self.put(src.0, converted)?;
        }
        assigned
    }

    /// Runs an assignment, and answers what it made of the value if that is
    /// not known to be the value itself. Destructors that run meanwhile can
    /// make assignments of their own.
    fn noting_conversion(&mut self, assign: impl FnOnce(&mut Self) -> Res) -> (Res, WordVal) {
        let outer = std::mem::replace(&mut self.converted, WordVal::UNDEF);
        self.keeps_converted = true;
        let assigned = assign(self);
        self.keeps_converted = false;
        (assigned, std::mem::replace(&mut self.converted, outer))
    }

    /// The value of a register as an operand: through a reference, and with
    /// PHP's warning when it is a variable without a value. It still belongs
    /// to the register.
    pub(super) fn operand(&mut self, register: Reg) -> Res<WordVal> {
        let value = self.peek(register.0);
        if !value.is_undef() {
            return Ok(value);
        }
        if let Some(name) = self.function().source.locals.get(register.index()) {
            let message = format!("Undefined variable ${}", self.program.name(*name));
            self.warn(&message)?;
        }
        Ok(WordVal::NULL)
    }

    /// An operand the caller owns.
    fn owned(&mut self, register: Reg) -> Res<WordVal> {
        let value = self.operand(register)?;
        Ok(self.heap.own(value))
    }

    fn path(&self, path: PathId) -> &'p Path {
        &self.function().source.paths[path.index()]
    }

    fn store_bool(&mut self, register: Reg, value: bool) -> Res<Flow> {
        self.put(register.0, WordVal::bool(value))?;
        Ok(Flow::Next)
    }

    /// Puts a result in a register.
    fn give(&mut self, register: Reg, value: WordVal) -> Res<Flow> {
        self.put(register.0, value)?;
        Ok(Flow::Next)
    }

    pub(super) fn general(&mut self, instruction: Instruction) -> Res<Flow> {
        use Instruction as I;
        match instruction {
            // The sequence that follows makes the call.
            I::Nop | I::CallMethod { .. } => {}
            I::LoadInt { dst, value } => return self.give(dst, WordVal::small(value)),
            I::LoadNull { dst } => return self.give(dst, WordVal::NULL),
            I::LoadBool { dst, value } => return self.store_bool(dst, value),
            I::LoadConst { dst, constant } => {
                let value = self.heap.own(self.constants[constant.index()]);
                return self.give(dst, value);
            }
            I::Move { dst, src } => {
                let value = self.owned(src)?;
                return self.give(dst, value);
            }
            I::Assign { local, src } => {
                self.assigning(src, |vm, value| vm.assign_register(local, value))?;
            }
            I::AssignTake { local, src } => {
                let value = self.take(src.0);
                let value = self.unwrap_reference(value);
                self.assign_register(local, value)?;
            }
            I::AssignConst { local, constant } => {
                let value = self.heap.own(self.constants[constant.index()]);
                self.assign_register(local, value)?;
            }
            I::Clear { reg } | I::UnsetLocal { local: reg } => self.clear(reg.0)?,
            I::ClearSet { registers } => {
                for register in registers.iter() {
                    self.clear(register.0)?;
                }
            }
            I::AppendLocal { local, src } => {
                let value = self.owned(src)?;
                let place = self.register_place(local);
                self.assign_into(place, Step::Append, value)?;
            }
            I::BuiltinUnary { op, dst, src } | I::NamespacedBuiltin { op, dst, src } => {
                let value = self.builtin_unary(op, src)?;
                return self.give(dst, value);
            }
            I::Unary { op, dst, src } => {
                let value = self.operand(src)?;
                let result = self.unary(op, value)?;
                return self.give(dst, result);
            }
            I::Cast { to, dst, src } => {
                let value = self.operand(src)?;
                let result = self.cast(to, value)?;
                return self.give(dst, result);
            }
            I::Binary { op, dst, lhs, rhs } => {
                let (left, right) = self.operands(op, lhs, rhs)?;
                let result = self.binary(op, left, right)?;
                return self.give(dst, result);
            }
            I::BinaryInt { op, dst, lhs, rhs } => {
                let left = self.operand(lhs)?;
                let result = self.binary(op, left, WordVal::small(rhs))?;
                return self.give(dst, result);
            }
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => {
                return self.branch(op, lhs, Err(rhs), target.0, false);
            }
            I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                return self.branch(op, lhs, Err(rhs), target.0, true);
            }
            I::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            } => {
                return self.branch(op, lhs, Ok(rhs), target.0, false);
            }
            I::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                return self.branch(op, lhs, Ok(rhs), target.0, true);
            }
            I::AssignOp { op, local, src } => self.assign_op(op, local, src)?,
            I::AssignOpTake { op, local, src } => {
                self.assign_op(op, local, src)?;
                self.clear(src.0)?;
            }
            I::IncDecLocal { mode, dst, local } => {
                let value = self.step_local(mode, local)?;
                return self.give(dst, value);
            }
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                let mode = if delta > 0 {
                    IncDec::PreIncrement
                } else {
                    IncDec::PreDecrement
                };
                let value = self.step_local(mode, local)?;
                self.release(value)?;
                return Ok(Flow::Jump(target.0));
            }
            I::Jump { target } => return Ok(Flow::Jump(target.0)),
            I::JumpIf { condition, target } => {
                let value = self.operand(condition)?;
                return Ok(jump_when(self.truthy(value)?, target.0));
            }
            I::JumpIfNot { condition, target } => {
                let value = self.operand(condition)?;
                return Ok(jump_when(!self.truthy(value)?, target.0));
            }
            I::JumpIfNull { value, target } => {
                return Ok(jump_when(self.operand(value)?.is_null(), target.0));
            }
            I::JumpIfNotNull { value, target } => {
                return Ok(jump_when(!self.operand(value)?.is_null(), target.0));
            }
            I::FetchProp {
                dst, path, mode, ..
            }
            | I::FetchIndex {
                dst, path, mode, ..
            }
            | I::Fetch { dst, path, mode } => {
                let value = self.fetch(self.path(path), mode)?;
                return self.give(dst, value);
            }
            I::AssignProp { src, path, .. } | I::AssignPath { src, path } => {
                let path = self.path(path);
                self.assigning(src, |vm, value| vm.assign_path(path, value))?;
            }
            I::AssignPathFromLocal { dst, src, path } => {
                let value = self.owned(src)?;
                let mut copy = self.heap.own(value);
                let path = self.path(path);
                let (assigned, converted) =
                    self.noting_conversion(|vm| vm.assign_path(path, value));
                if !converted.is_undef() {
                    self.drop_quietly(copy);
                    copy = converted;
                }
                self.or_drop(assigned, copy)?;
                return self.give(dst, copy);
            }
            I::IncDecProp {
                dst, path, mode, ..
            }
            | I::IncDecPath { dst, path, mode } => {
                let value = self.step_path(self.path(path), mode)?;
                return self.give(dst, value);
            }
            I::AssignOpPath { op, dst, path, src } => {
                let operand = self.operand(src)?;
                let value = self.assign_op_path(self.path(path), op, operand)?;
                return self.give(dst, value);
            }
            I::UnsetPath { path } => self.unset_path(self.path(path))?,
            I::IssetLocal { dst, local } => {
                let set = !self.peek(local.0).is_unset();
                return self.store_bool(dst, set);
            }
            I::IssetPath { dst, path } => {
                let value = self.fetch(self.path(path), FetchMode::Isset)?;
                let set = !value.is_unset();
                self.release(value)?;
                return self.store_bool(dst, set);
            }
            I::FetchThis { dst } => {
                let this = self.this()?;
                let this = self.heap.own(this);
                return self.give(dst, this);
            }
            I::ThisOrNull { dst } => {
                let this = match self.frame().this_handle {
                    NONE => WordVal::NULL,
                    handle => self.object_word(handle),
                };
                let this = self.heap.own(this);
                return self.give(dst, this);
            }
            I::MakeReference { dst, path } => {
                let cell = self.reference_path(self.path(path))?;
                return self.give(dst, cell);
            }
            I::BindReference { path, src } => {
                let held = self.raw(src.0);
                let cell = if held.is_ref() {
                    self.heap.own(held)
                } else {
                    let value = self.heap.own(held.or_null());
                    self.heap.reference(value)
                };
                self.bind_path(self.path(path), cell)?;
                if !held.is_ref() {
                    let message = "Only variables should be assigned by reference";
                    self.diagnose(Severity::Notice, message)?;
                }
            }
            I::BindGlobal { local, name } => {
                let cell = self.global_cell(self.names[name.index()])?;
                return self.give(local, cell);
            }
            I::BindDynamicGlobal { name } => self.bind_dynamic_global(name)?,
            I::BindStatic {
                local,
                variable,
                initialized,
            } => {
                if self.frame().flags & FRAME_CLOSURE != 0 {
                    // Every closure object has static variables of its own.
                    return self.unsupported("a static variable in a closure");
                }
                let cell = self.statics[self.static_index(variable.index())];
                if cell.is_undef() {
                    return Ok(Flow::Next);
                }
                let cell = self.heap.own(cell);
                self.put(local.0, cell)?;
                return Ok(Flow::Jump(initialized.0));
            }
            I::InitStatic {
                local,
                variable,
                src,
            } => {
                let value = self.owned(src)?;
                let cell = self.heap.reference(value);
                let index = self.static_index(variable.index());
                let first = self.statics[index];
                if !first.is_undef() {
                    // Computing the value called this function again, and
                    // that call was the first to finish.
                    self.drop_quietly(cell);
                    let first = self.heap.own(first);
                    return self.give(local, first);
                }
                self.statics[index] = cell;
                let cell = self.heap.own(cell);
                return self.give(local, cell);
            }
            I::NewArray { dst, capacity } => {
                let array = match capacity {
                    0 => WordVal::EMPTY_ARR,
                    UNRESERVED_ARRAY_CAPACITY => self.heap.empty_array(0),
                    room => self.heap.empty_array(room.into()),
                };
                return self.give(dst, array);
            }
            I::ArraySet { array, key, src } => {
                let (key, value) = self.element(key, src)?;
                self.array_set(array, key, value)?;
            }
            I::ArrayPush { array, src } => {
                let value = self.owned(src)?;
                self.array_push(array, value)?;
            }
            I::ArrayPushReference { array, src } => {
                let cell = self.heap.own(self.raw(src.0));
                self.array_push(array, cell)?;
            }
            I::ArraySetReference { array, key, src } => {
                let cell = self.heap.own(self.raw(src.0));
                let key = self.operand(key);
                let key = self.or_drop(key, cell)?;
                self.array_set(array, key, cell)?;
            }
            I::ArraySpread { array, src } => {
                let source = self.operand(src)?;
                self.array_spread(array, source)?;
            }
            I::ArrayKeyExists { dst, key, array } => {
                let key = self.operand(key)?;
                let array = self.operand(array)?;
                let exists = self.array_key_exists(key, array)?;
                return self.store_bool(dst, exists);
            }
            I::InLiteralArray {
                dst,
                needle,
                haystack,
                strict,
            } => {
                let needle = self.operand(needle)?;
                let found = self.in_array(needle, self.constants[haystack.index()], strict)?;
                return self.store_bool(dst, found);
            }
            I::IterStart { iter, src, .. } => self.start_loop(iter, src)?,
            I::IterStartReference {
                subject,
                iter,
                path,
                ..
            } => {
                self.start_reference_loop(subject, iter, path)?;
            }
            I::IterNext { iter, value, end } => return self.next_element(iter, None, value, end),
            I::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } => {
                return self.next_element(iter, Some(key), value, end);
            }
            I::IterEnd { iter } => self.clear(iter.0)?,
            I::Echo { src } => {
                let value = self.operand(src)?;
                let text = self.to_string_value(value)?;
                let Self { heap, output, .. } = self;
                output.extend_from_slice(&heap.strings.bytes(text));
                self.release(text)?;
            }
            I::Exit { src } => return self.exit(src),
            I::BeginSilence => self.silence += 1,
            I::EndSilence => self.silence = self.silence.saturating_sub(1),
            I::Raise { detail, .. } => {
                let value = self.operand(detail)?;
                let description = match self.to_value(value) {
                    Some(plain) => crate::error_values::describe(&plain),
                    None => format!("of type {}", self.type_name(value)),
                };
                let message = format!("Unhandled match case {description}");
                return self.throw_error("UnhandledMatchError", message);
            }
            _ => return self.general_calls(instruction),
        }
        Ok(Flow::Next)
    }

    /// Instructions about functions, classes and leaving a block.
    fn general_calls(&mut self, instruction: Instruction) -> Res<Flow> {
        use Instruction as I;
        match instruction {
            I::GuardBuiltin { function, call } => {
                let declared = self
                    .functions
                    .contains_key(&self.lower_symbols[function.index()]);
                return Ok(jump_when(declared, call.0));
            }
            I::InitCall { function } => {
                let callee = self.function_of_symbol(function)?;
                self.begin_function_call(callee);
                // A global function in place of one of the namespace may still
                // be hidden by that, if the file has one.
                let symbol = &self.program.unit.symbols[function.index()];
                if symbol.fallback.is_none()
                    || self.program.natives[function.index()].is_some()
                    || self
                        .functions
                        .contains_key(&self.lower_symbols[function.index()])
                {
                    self.remember_call(WordOpcode::InitCall, true);
                }
            }
            I::New { class: symbol } => {
                let class = self.resolve_class(symbol)?;
                self.begin_new(class)?;
                // An exception records where it was made, so it is made here.
                if !self.classes[class as usize].is(is::THROWABLE) {
                    self.remember_call(WordOpcode::New, self.is_fixed_class(symbol));
                }
            }
            I::NewDynamic { class } => {
                let class = self.class_operand(class)?;
                self.begin_new(class)?;
            }
            I::InitMethodCall { receiver, method } => {
                let object = self.operand(receiver)?;
                let (name, written) =
                    (self.lower_names[method.index()], self.names[method.index()]);
                self.begin_method_call(object, name, written)?;
            }
            I::DynamicMethodCall { receiver, method } => {
                let object = self.operand(receiver)?;
                let method = self.operand(method)?;
                if !method.is_string() {
                    return self.throw_error("Error", "Method name must be a string".into());
                }
                let name = self.lower_word(method);
                self.begin_method_call(object, name, method)?;
            }
            I::InitStaticCall {
                class: symbol,
                method,
                binding,
            } => {
                let class = self.resolve_class(symbol)?;
                let written = self.symbol_word(method);
                self.begin_static_call(
                    class,
                    binding,
                    self.lower_symbols[method.index()],
                    written,
                )?;
                self.remember_static_call(symbol, binding);
            }
            I::StaticCall {
                class,
                method,
                binding,
            } => {
                let class = self.class_operand(class)?;
                let method = self.operand(method)?;
                if !method.is_string() {
                    return self.throw_error("Error", "Method name must be a string".into());
                }
                let name = self.lower_word(method);
                self.begin_static_call(class, binding, name, method)?;
            }
            I::InitDynamicCall { callee } => {
                let callable = self.operand(callee)?;
                self.begin_dynamic_call(callable)?;
            }
            I::InitUserCallback {
                callback,
                arguments,
            } => {
                let callable = self.operand(callback)?;
                match self.resolve_callable(callable)? {
                    Some(pending) => self.begin_call(Pending {
                        weak: true,
                        ..pending
                    }),
                    None => {
                        let reason = self.not_callable_reason(callable)?;
                        let message = format!(
                            "{}(): Argument #1 ($callback) must be a valid callback, {reason}",
                            arguments.function()
                        );
                        return self.throw_error("TypeError", message);
                    }
                }
            }
            I::SendUserCallback { src, arguments } => self.send_callback(src, arguments)?,
            I::SendValue { src, of_call } => self.send_value(src, of_call)?,
            I::SendTake { src, of_call } => {
                self.send_value(src, of_call)?;
                self.clear(src.0)?;
            }
            I::SendConst { constant } => {
                if self.next_takes_reference() {
                    return self.refuse_reference();
                }
                let value = self.heap.own(self.constants[constant.index()]);
                self.push_argument(value)?;
            }
            I::SendLocal { local } => {
                let value = if self.next_takes_reference() {
                    let cell = self.bind_cell(self.register_place(local))?;
                    self.heap.own(cell)
                } else {
                    self.owned(local)?
                };
                self.push_argument(value)?;
            }
            I::SendPath { path } => {
                let path = self.path(path);
                let value = if self.next_takes_reference() {
                    self.reference_path(path)?
                } else {
                    self.fetch(path, FetchMode::Read)?
                };
                self.push_argument(value)?;
            }
            I::SendSpread { src } => self.send_spread(src)?,
            I::NameArgument { name } => {
                let name = self.names[name.index()];
                if let Some(pending) = self.pending.last_mut() {
                    pending.named = name;
                    pending.by_value = false;
                }
            }
            I::Call { dst, result } => {
                return self.make_call(dst.0, result == CallResult::Discarded);
            }
            I::CallDirect {
                function,
                args,
                count,
                dst,
                result,
                by_copy,
            } => {
                self.begin_function_call(Callee::User(function.0 + 1));
                for register in args.0..args.0 + count {
                    let value = if by_copy {
                        self.owned(Reg(register))?
                    } else {
                        let value = self.take(register);
                        self.unwrap_reference(value)
                    };
                    self.push_argument(value)?;
                }
                return self.make_call(dst.0, result == CallResult::Discarded);
            }
            I::CallNativeDirect {
                function,
                args,
                count,
                dst,
                result,
            } => {
                let callee = self.function_of_symbol(function)?;
                self.begin_function_call(callee);
                for register in args.0..args.0 + count {
                    let mut value = self.take(register);
                    if !self.next_takes_reference() {
                        value = self.unwrap_reference(value);
                    }
                    self.push_argument(value)?;
                }
                return self.make_call(dst.0, result == CallResult::Discarded);
            }
            I::MakeCallable { dst } => {
                let closure = self.call_to_closure()?;
                return self.give(dst, closure);
            }
            I::Capture { src, kind } => {
                let value = match kind {
                    CaptureKind::Value => self.owned(src)?,
                    CaptureKind::Quiet => {
                        let value = self.peek(src.0);
                        self.heap.own(value)
                    }
                    CaptureKind::Reference => {
                        let cell = self.bind_cell(self.register_place(src))?;
                        self.heap.own(cell)
                    }
                };
                self.captures.push(value);
            }
            I::MakeClosure {
                dst,
                function,
                binding,
            } => {
                let closure = self.make_closure(function.0 + 1, binding)?;
                return self.give(dst, closure);
            }
            I::BuiltinFrame { op, dst } => {
                let value = self.builtin_frame(op)?;
                return self.give(dst, value);
            }
            I::ReceiveDefault { param, passed } => {
                return Ok(jump_when(!self.raw(param.0).is_undef(), passed.0));
            }
            I::CheckType { local, ty } => {
                let value = self.owned(local)?;
                match self.coerce(value, ty, self.function().source.strict_types)? {
                    Ok(value) => self.assign_register(local, value)?,
                    Err(value) => {
                        let given = self.type_name(value);
                        self.drop_quietly(value);
                        return self.default_type_error(local, ty, &given);
                    }
                }
            }
            I::Return { src } => {
                let value = self.returned(src, false);
                let value = self.leaving(value)?;
                return self.check_return(value).map(Flow::Return);
            }
            I::ReturnNull | I::ReturnMissing => {
                return self.check_return_nothing().map(Flow::Return);
            }
            I::ReturnChecked { source } => {
                let value = self.returned(source, true);
                let value = self.leaving(value)?;
                if value.is_ref() || !self.function().source.returns_reference {
                    return Ok(Flow::Return(value));
                }
                return self.return_fresh_reference(value);
            }
            I::ReturnReference { src } => {
                let value = self.returned(src, true);
                let value = self.leaving(value)?;
                let value = self.check_return(value)?;
                if value.is_ref() {
                    return Ok(Flow::Return(value));
                }
                return self.return_fresh_reference(value);
            }
            I::CheckReturn { source } => {
                let value = self.take(source.0);
                let value = self.check_return(value)?;
                return self.give(source, value);
            }
            I::FinallyCall { state, target, .. } => {
                // The block returns to the word behind this one.
                let resume = WordVal::small(self.frame().ip as i32);
                self.put(state.0, resume)?;
                return Ok(Flow::Jump(target.0));
            }
            I::FinallyReturn { state } => {
                let saved = self.take(state.0);
                if saved.is_object() {
                    return self.throw(saved);
                }
                return Ok(Flow::Jump(saved.small_int() as u32));
            }
            I::FinallyDiscard { state } => self.clear(state.0)?,
            I::Throw { source } => {
                let value = self.operand(source)?;
                if !self.is_throwable(value) {
                    let message = if value.is_object() {
                        "Cannot throw objects that do not implement Throwable"
                    } else {
                        "Can only throw objects"
                    };
                    return self.throw_error("Error", message.into());
                }
                let value = self.heap.own(value);
                return self.throw(value);
            }
            I::DeclareClass { class } => self.declare_class(class)?,
            I::DeclareFunction { function } => self.redeclare_function(function.0 + 1)?,
            I::DeclareConstant { name, src } => {
                let declared = &self.program.unit.constant_metadata;
                let attributes = declared
                    .get(&self.program.unit.names[name.index()])
                    .map_or(&[][..], |metadata| &metadata.attributes);
                if !attributes.is_empty() {
                    return self.unsupported("a constant with attributes");
                }
                let value = self.owned(src)?;
                self.define_constant(self.names[name.index()], value)?;
            }
            I::FetchConstant { dst, constant } => {
                let value = self.global_constant(constant)?;
                let value = self.heap.own(value);
                return self.give(dst, value);
            }
            I::FetchClassName { dst, class } => {
                let written = self.symbol_word(class);
                let name = match self.relative_class(written)? {
                    Some(class) => self.classes[class as usize].name,
                    None => written,
                };
                return self.give(dst, name);
            }
            I::FetchClassConstant { dst, class, name } => {
                let name = self.names[name.index()];
                let target = self.peek(class.0);
                if !target.is_object() && self.lower_word(name) == self.words.class {
                    let message = format!("Cannot use \"::class\" on {}", self.value_kind(target));
                    return self.throw_error("TypeError", message);
                }
                let class = self.class_operand(class)?;
                return self.fetch_class_constant(dst, class, name);
            }
            I::FetchDynamicClassConstant { dst, class, name } => {
                let class = self.class_operand(class)?;
                let name = self.operand(name)?;
                if !name.is_string() {
                    let message = format!(
                        "Cannot use value of type {} as class constant name",
                        self.type_name(name)
                    );
                    return self.throw_error("TypeError", message);
                }
                let name = self.interned_name(name);
                return self.fetch_class_constant(dst, class, name);
            }
            I::FetchNamedClassConstant {
                dst,
                class: symbol,
                name,
            } => {
                let class = self.resolve_class(symbol)?;
                let name = self.names[name.index()];
                let flow = self.fetch_class_constant(dst, class, name)?;
                if let Some(&constant) = self.classes[class as usize].constants.get(&name) {
                    let fixed = self.is_fixed_class(symbol);
                    self.remember(WordOpcode::FetchNamedClassConstant, fixed, constant, class);
                }
                return Ok(flow);
            }
            I::InstanceOf { dst, src, class } => {
                let is = self.instance_of(src, class)?;
                return self.store_bool(dst, is);
            }
            I::InstanceOfBranch { src, class, target } => {
                return Ok(jump_when(!self.instance_of(src, class)?, target.0));
            }
            I::InstanceOfBranchIf { src, class, target } => {
                return Ok(jump_when(self.instance_of(src, class)?, target.0));
            }
            I::DynamicInstanceOf { dst, source, class } => {
                let is = self.dynamic_instance_of(source, class)?;
                return self.store_bool(dst, is);
            }
            I::DynamicInstanceOfBranch { src, class, target } => {
                return Ok(jump_when(!self.dynamic_instance_of(src, class)?, target.0));
            }
            I::DynamicInstanceOfBranchIf { src, class, target } => {
                return Ok(jump_when(self.dynamic_instance_of(src, class)?, target.0));
            }
            I::Clone { dst, src, with } => {
                let copy = self.clone_with(src, with)?;
                return self.give(dst, copy);
            }
            _ => return self.unsupported("this instruction"),
        }
        Ok(Flow::Next)
    }

    /// Compares and jumps when the answer is `jumps_on`.
    fn branch(
        &mut self,
        op: BinaryOp,
        lhs: Reg,
        rhs: Result<i32, Reg>,
        target: u32,
        jumps_on: bool,
    ) -> Res<Flow> {
        let (left, right) = match rhs {
            Ok(integer) => (self.operand(lhs)?, WordVal::small(integer)),
            Err(rhs) => self.operands(op, lhs, rhs)?,
        };
        let holds = self.compare(op, left, right)?;
        Ok(jump_when(holds == jumps_on, target))
    }

    /// The value inside a reference in place of the reference; both owned.
    fn unwrap_reference(&mut self, value: WordVal) -> WordVal {
        if !value.is_ref() {
            return value;
        }
        let inner = self.heap.referent(value);
        let inner = self.heap.own(inner);
        self.drop_quietly(value);
        inner
    }

    /// `$local op= $src`.
    fn assign_op(&mut self, op: BinaryOp, local: Reg, src: Reg) -> Res {
        let left = self.operand(local)?;
        let right = self.operand(src)?;
        if op == BinaryOp::Concat && left.is_string() {
            let more = self.to_string_value(right)?;
            // Converting can have run `__toString`, which can write `$local`.
            let place = match self.raw(local.0) {
                cell if cell.is_ref() => Place::Cell(cell),
                _ => self.register_place(local),
            };
            if self.load(place) == left {
                let joined = self.heap.strings.append(left, more);
                // `append` took over the reference the variable had.
                self.replace(place, joined);
                return self.release(more);
            }
            self.drop_quietly(more);
        }
        let result = self.binary(op, left, right)?;
        self.assign_register(local, result)
    }

    /// `$local++` and the like: what the expression is worth, owned.
    fn step_local(&mut self, mode: IncDec, local: Reg) -> Res<WordVal> {
        let up = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
        let before = self.owned(local)?;
        let after = match self.step(before, up) {
            Ok(after) => after,
            Err(error) => {
                self.drop_quietly(before);
                return Err(error);
            }
        };
        let cell = self.raw(local.0);
        if cell.is_ref() && after.is_float() && self.heap.as_int(before).is_some() {
            let allowed = self.check_reference_step(cell, up);
            self.or_drop(allowed, before)?;
        }
        if matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement) {
            let stored = self.assign_register(local, after);
            self.or_drop(stored, before)?;
            return Ok(before);
        }
        self.drop_quietly(before);
        let result = self.heap.own(after);
        let stored = self.assign_register(local, after);
        self.or_drop(stored, result)?;
        Ok(result)
    }

    /// The reference in a register, or a new one around the value a function
    /// returned, after PHP's notice. The caller owns it.
    fn cell_of(&mut self, src: Reg, notice: &str) -> Res<WordVal> {
        let held = self.raw(src.0);
        if held.is_ref() {
            return Ok(self.heap.own(held));
        }
        self.diagnose(Severity::Notice, notice)?;
        let value = self.heap.own(held.or_null());
        Ok(self.heap.reference(value))
    }

    fn static_index(&self, variable: usize) -> usize {
        self.function().first_static as usize + variable
    }

    /// The reference behind a global variable, owned by the caller.
    fn global_cell(&mut self, name: WordVal) -> Res<WordVal> {
        let locals = &self.program.functions[0].source.locals;
        let register = locals
            .iter()
            .position(|local| self.names[local.index()] == name);
        let cell = match register {
            Some(at) => self.bind_cell(Place::Register(at as u32))?,
            None => match self.other_globals.get(&name) {
                Some(&cell) => cell,
                None => {
                    let cell = self.heap.reference(WordVal::NULL);
                    self.other_globals.insert(name, cell);
                    cell
                }
            },
        };
        Ok(self.heap.own(cell))
    }

    /// `global $$name;`
    fn bind_dynamic_global(&mut self, name: Reg) -> Res {
        let name = self.name_operand(name)?;
        let name = self.interned_name(name);
        let locals = &self.function().source.locals;
        let Some(at) = locals
            .iter()
            .position(|local| self.names[local.index()] == name)
        else {
            return self.unsupported("a global bound to a variable the function never mentions");
        };
        let cell = self.global_cell(name)?;
        self.put(at as u16, cell)
    }

    /// The value a `return` gives, out of its register.
    fn returned(&mut self, src: Reg, keeps_reference: bool) -> Res<WordVal> {
        let held = self.raw(src.0);
        if held.is_undef() {
            return self.operand(src);
        }
        let function = self.function();
        let refused =
            function.source.return_type.is_some() && !function.returns.intersects(held.type_bit());
        if self.frames.len() == 1 || held.is_ref() && !keeps_reference || refused && !held.is_ref()
        {
            // The file's variables outlive its last line, and a trace still
            // shows the parameter whose value has the wrong type.
            let value = self.heap.deref(held);
            return Ok(self.heap.own(value));
        }
        Ok(self.take(src.0))
    }

    /// `return 1;` in a `&function()`: the caller gets a reference all the
    /// same, to a value that nothing else has.
    fn return_fresh_reference(&mut self, value: WordVal) -> Res<Flow> {
        let message = "Only variable references should be returned by reference";
        let noticed = self.diagnose(Severity::Notice, message);
        let noticed = self.leaving(noticed);
        self.or_drop(noticed, value)?;
        Ok(Flow::Return(self.heap.reference(value.or_null())))
    }

    /// An exception out of the `return` itself (an error handler threw it)
    /// is the caller's: PHP has left the function's `try` blocks by then.
    /// With a return type, the type check meets the value first, inside them.
    fn leaving<T>(&mut self, result: Res<T>) -> Res<T> {
        if result.is_err() && self.function().source.return_type.is_none() {
            self.frame_mut().ip = 0;
        }
        result
    }

    /// `exit`, `exit($status)` and `exit($message)`.
    fn exit(&mut self, src: Reg) -> Res<Flow> {
        let value = self.operand(src)?;
        let strict = self.function().source.strict_types;
        let converts = value.is_string()
            || value.is_object() && !strict && {
                let class = self.heap.object(value).class;
                self.classes[class as usize].magic.to_string.is_some()
            };
        if value.is_array() || value.is_object() && !converts {
            let message = format!(
                "exit(): Argument #1 ($status) must be of type string|int, {} given",
                self.type_name(value)
            );
            // PHP sees `exit()` as a function, which is part of the trace.
            self.reserve(self.top + 1);
            self.stack[self.top] = value;
            self.native_calls.push(super::NativeCall {
                depth: self.frames.len() as u32,
                name: self.heap.strings.intern(b"exit"),
                class: NONE,
                is_static: false,
                base: self.top as u32,
                argc: 1,
                is_weak: false,
            });
            let thrown = self.throw_error("TypeError", message);
            self.native_calls.pop();
            self.stack[self.top] = WordVal::UNDEF;
            return thrown;
        }
        if let Some(status) = self.heap.as_int(value) {
            self.exit_status = status as i32;
        } else if value.is_bool() && !strict {
            self.exit_status = i32::from(value == WordVal::TRUE);
        } else if !value.is_unset() && !converts {
            return self.unsupported("exit() with this status");
        } else if converts {
            let text = self.to_string_value(value)?;
            let Self { heap, output, .. } = self;
            output.extend_from_slice(&heap.strings.bytes(text));
            self.drop_quietly(text);
        }
        Err(Unwind::Exit)
    }

    fn lower_word(&mut self, name: WordVal) -> WordVal {
        let lower = self.heap.strings.bytes(name).to_ascii_lowercase();
        self.heap.strings.intern(&lower)
    }

    /// A symbol's name as the source writes it.
    fn symbol_word(&mut self, symbol: SymbolId) -> WordVal {
        let program = self.program;
        self.heap
            .strings
            .intern(program.unit.symbols[symbol.index()].written.as_bytes())
    }

    /// An argument that is an expression and not a variable.
    fn send_value(&mut self, src: Reg, of_call: bool) -> Res {
        if !self.next_takes_reference() {
            let value = self.owned(src)?;
            return self.push_argument(value);
        }
        if !of_call {
            return self.refuse_reference().map(|_| ());
        }
        let cell = self.cell_of(src, "Only variables should be passed by reference")?;
        self.push_argument(cell)
    }

    fn refuse_reference(&mut self) -> Res<Flow> {
        let Some(&pending) = self.pending.last() else {
            return Ok(Flow::Next);
        };
        let named = |function: u32| {
            let parameters = &self.program.functions[function as usize].source.parameters;
            parameters
                .iter()
                .position(|p| self.names[p.name.index()] == pending.named)
        };
        let position = match pending.callee {
            Callee::User(function) if !pending.named.is_undef() => named(function),
            _ if !pending.named.is_undef() => {
                return self.unsupported("a named argument of a built-in");
            }
            _ => None,
        };
        let position = position.unwrap_or(pending.argc as usize);
        let message = format!(
            "{}(): Argument #{}{} could not be passed by reference",
            self.callee_name(pending.callee),
            position + 1,
            self.parameter_label(pending.callee, position)
        );
        self.throw_error("Error", message)
    }

    /// `f(...$arguments)`.
    fn send_spread(&mut self, src: Reg) -> Res {
        let source = self.operand(src)?;
        if !source.is_array() && !source.is_object() {
            return self.refuse_to_unpack(source);
        }
        if source.is_array() {
            let by_value = self.pending.last().is_none_or(|pending| pending.by_value);
            if by_value {
                return self.send_elements(source);
            }
            // Parameters can bind to the elements, as if each was written
            // out: `f($list[0], $list[1])`.
            let place = match self.raw(src.0) {
                cell if cell.is_ref() => Place::Cell(cell),
                _ => self.register_place(src),
            };
            let own = self.heap.separate(source);
            self.replace(place, own);
            return self.send_elements(own);
        }
        let elements = self.collect(source, Gather::ForArguments)?;
        let mut elements = elements.into_iter();
        for (key, value) in elements.by_ref() {
            let sent = self.send_iterated(key, value);
            self.drop_quietly(key);
            if let Err(error) = sent {
                for (key, value) in elements {
                    self.drop_quietly(key);
                    self.drop_quietly(value);
                }
                return Err(error);
            }
        }
        Ok(())
    }

    /// One argument out of an iterator, which has no variable to refer to.
    fn send_iterated(&mut self, key: WordVal, value: WordVal) -> Res {
        self.name_next_argument(key)?;
        if !self.next_takes_reference() {
            return self.push_argument(value);
        }
        // PHP warns between the steps of the iterator, which has run here.
        self.drop_quietly(value);
        self.unsupported("a by-reference parameter filled from an iterator")
    }

    /// `...['limit' => 5]` names the parameter `$limit`.
    fn name_next_argument(&mut self, key: WordVal) -> Res {
        let name = key.is_string().then(|| self.interned_name(key));
        let Some(pending) = self.pending.last_mut() else {
            return Ok(());
        };
        match name {
            Some(name) => {
                pending.named = name;
                pending.by_value = false;
                Ok(())
            }
            None if pending.was_named => self.positional_after_named(),
            None => Ok(()),
        }
    }

    pub(super) fn positional_after_named<T>(&mut self) -> Res<T> {
        let message = "Cannot use positional argument after named argument during unpacking";
        self.throw_error("Error", message.into())
    }

    fn send_elements(&mut self, array: WordVal) -> Res {
        let end = self.heap.array_ref(array).map_or(0, WordArray::end);
        for at in 0..end {
            let Some(elements) = self.heap.array_ref(array) else {
                break;
            };
            let (key, value) = (elements.key_at(at), elements.at(at));
            if value.is_undef() {
                continue;
            }
            self.name_next_argument(key.as_string().unwrap_or(WordVal::NULL))?;
            let value = if self.next_takes_reference() {
                let cell = self.bind_cell(Place::Element(array.handle(), at as u32))?;
                self.heap.own(cell)
            } else {
                // `__call` gets the elements as they are, in an array.
                let stands_in = self
                    .pending
                    .last()
                    .is_some_and(|call| !call.magic.is_undef());
                let value = if stands_in {
                    value
                } else {
                    self.heap.deref(value)
                };
                self.heap.own(value)
            };
            self.push_argument(value)?;
        }
        Ok(())
    }

    fn send_callback(&mut self, src: Reg, arguments: CallbackArguments) -> Res {
        let value = self.operand(src)?;
        if arguments == CallbackArguments::Array {
            if !value.is_array() {
                let message = format!(
                    "call_user_func_array(): Argument #2 ($args) must be of type array, {} given",
                    self.value_kind(value)
                );
                return self.throw_error("TypeError", message);
            }
            let by_value = self.pending.last().is_none_or(|pending| pending.by_value);
            if by_value {
                return self.send_elements(value);
            }
            return self.send_array_values(value);
        }
        let value = self.heap.own(value);
        if self.next_takes_reference() {
            return self.send_callback_value(value);
        }
        self.push_argument(value)
    }

    /// A plain value for a callback's `&$parameter`, with PHP's warning.
    fn send_callback_value(&mut self, value: WordVal) -> Res {
        if let Some(&pending) = self.pending.last() {
            let warned = self.warn_about_value(pending.callee, pending.argc as usize);
            self.or_drop(warned, value)?;
        }
        let cell = self.heap.reference(value);
        self.push_argument(cell)
    }

    /// The arguments of `call_user_func_array` out of an array that is also
    /// somebody else's.
    fn send_array_values(&mut self, array: WordVal) -> Res {
        for (key, value) in self.elements(array) {
            self.name_next_argument(key.as_string().unwrap_or(WordVal::NULL))?;
            if !self.next_takes_reference() {
                let value = self.heap.deref(value);
                let value = self.heap.own(value);
                self.push_argument(value)?;
            } else if value.is_ref() {
                let cell = self.heap.own(value);
                self.push_argument(cell)?;
            } else {
                let value = self.heap.own(value);
                self.send_callback_value(value)?;
            }
        }
        Ok(())
    }

    fn make_closure(&mut self, function: u32, binding: ClosureBinding) -> Res<WordVal> {
        let captured = usize::from(self.program.functions[function as usize].source.captures);
        let captures = self.captures.split_off(self.captures.len() - captured);
        let frame = *self.frame();
        let scope = self.scope();
        let this = match binding {
            ClosureBinding::Bound if frame.this_handle != NONE => {
                let this = self.object_word(frame.this_handle);
                self.heap.own(this)
            }
            _ => WordVal::UNDEF,
        };
        self.create_closure(WordClosure {
            callee: Callee::User(function),
            this,
            called_class: frame.called_class,
            scope,
            is_static: matches!(binding, ClosureBinding::Static),
            of_callable: false,
            captures,
        })
    }

    fn builtin_frame(&mut self, op: BuiltinFrame) -> Res<WordVal> {
        Ok(match op {
            BuiltinFrame::ArgumentCount => WordVal::small(self.frame().argc.into()),
            BuiltinFrame::ArgumentsFrom(first) => {
                let arguments = self.frame_arguments(self.frames.len() - 1);
                let values = arguments
                    .into_iter()
                    .skip(first as usize)
                    .map(|value| {
                        let value = self.heap.deref(value).or_null();
                        self.heap.own(value)
                    })
                    .collect();
                self.heap.array(WordArray::list(values))
            }
            BuiltinFrame::CalledClass => match self.frame().called_class {
                NONE => {
                    let message = "get_called_class() must be called from within a class";
                    return self.throw_error("Error", message.to_owned());
                }
                class => self.classes[class as usize].name,
            },
            BuiltinFrame::AssertionsDisabled => WordVal::FALSE,
        })
    }

    /// `strlen($x)`, `is_int($x)` and the others with an instruction of
    /// their own. What they do not take goes to the function.
    fn builtin_unary(&mut self, op: BuiltinUnary, src: Reg) -> Res<WordVal> {
        let value = self.operand(src)?;
        let name = match op {
            BuiltinUnary::TypeCheck(mask) => {
                let matches = mask.intersects(value.type_bit())
                    || mask == TypeMask::CALLABLE && self.is_callable(value)?;
                return Ok(WordVal::bool(matches));
            }
            BuiltinUnary::IsResource => {
                return Ok(WordVal::bool(
                    self.heap.resource(value).is_some_and(|it| !it.is_closed()),
                ));
            }
            BuiltinUnary::Strlen if value.is_string() => {
                return Ok(WordVal::small(self.heap.strings.len(value) as i32));
            }
            BuiltinUnary::Count | BuiltinUnary::Sizeof if value.is_array() => {
                return Ok(WordVal::small(self.heap.array_len(value) as i32));
            }
            BuiltinUnary::ObjectId if value.is_object() => {
                return Ok(WordVal::small(value.handle() as i32 + 1));
            }
            BuiltinUnary::GetClass if value.is_object() => {
                let class = self.heap.object(value).class;
                return Ok(self.classes[class as usize].name);
            }
            BuiltinUnary::Strlen => "strlen",
            BuiltinUnary::Count => "count",
            BuiltinUnary::Sizeof => "sizeof",
            BuiltinUnary::GetType => "gettype",
            BuiltinUnary::GetClass => "get_class",
            BuiltinUnary::Defined => "defined",
            BuiltinUnary::ObjectId => "spl_object_id",
            BuiltinUnary::StrToLower => "strtolower",
        };
        // PHP has an instruction for these as well, so a wrong argument is an
        // error of the caller's line and not of a call in the trace.
        match op {
            BuiltinUnary::Count | BuiltinUnary::Sizeof => {
                return super::builtins::count_as(self, name, &[value]);
            }
            BuiltinUnary::Strlen if !self.converts_to_text(value) => {
                let message = format!(
                    "strlen(): Argument #1 ($string) must be of type string, {} given",
                    self.value_kind(value)
                );
                return self.throw_error("TypeError", message);
            }
            _ => {}
        }
        match self.named_function(name) {
            Some(callee) => self.call_sync(callee, WordVal::UNDEF, NONE, &[value]),
            None => self.unsupported(name),
        }
    }

    /// Whether a value can be passed for a `string` from here.
    fn converts_to_text(&self, value: WordVal) -> bool {
        if self.function().source.strict_types || value.is_array() || value.is_resource() {
            return value.is_string();
        }
        !value.is_object() || {
            let class = self.heap.object(value).class;
            self.classes[class as usize].magic.to_string.is_some()
        }
    }

    fn array_key_exists(&mut self, key: WordVal, array: WordVal) -> Res<bool> {
        if !array.is_array() {
            let message = format!(
                "array_key_exists(): Argument #2 ($array) must be of type array, {} given",
                self.value_kind(array)
            );
            return self.throw_error("TypeError", message);
        }
        let key = if key.is_null() {
            self.deprecated(
                "Using null as the key parameter for array_key_exists() is deprecated, \
                 use an empty string instead",
            )?;
            WordVal::EMPTY_STR
        } else {
            key
        };
        let Some(found) = self.key_of(key)? else {
            let message = format!(
                "Cannot access offset of type {} on array",
                self.type_name(key)
            );
            return self.throw_error("TypeError", message);
        };
        Ok(self
            .heap
            .array_ref(array)
            .is_some_and(|array| array.find(found, &self.heap.strings).is_some()))
    }

    /// `in_array($needle, $array, $strict)`.
    pub(super) fn in_array(&mut self, needle: WordVal, array: WordVal, strict: bool) -> Res<bool> {
        let end = self.heap.array_ref(array).map_or(0, WordArray::end);
        for at in 0..end {
            let element = self
                .heap
                .array_ref(array)
                .map_or(WordVal::UNDEF, |a| a.at(at));
            if element.is_undef() {
                continue;
            }
            let op = if strict {
                BinaryOp::Identical
            } else {
                BinaryOp::Equal
            };
            let same = self.compare(op, needle, element)?;
            if same {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn default_type_error(
        &mut self,
        local: Reg,
        ty: phera_bytecode::TypeId,
        given: &str,
    ) -> Res<Flow> {
        let linked = self.function();
        let name = linked.source.locals[local.index()];
        let message = format!(
            "{}(): Argument #{} (${}) must be of type {}, {given} given",
            linked.source.name,
            local.0 + 1,
            self.program.name(name),
            self.program.unit.types[ty.index()].display
        );
        self.throw_error("TypeError", message)
    }

    /// `function name() {}` where execution reaches it: a name is declared
    /// once.
    fn redeclare_function(&mut self, function: u32) -> Res {
        let program = self.program;
        let declared = &program.functions[function as usize].source;
        let lower = declared.name.to_ascii_lowercase();
        let previous = match self.named_function(&lower) {
            None => {
                // Calls in the namespace that ran before go on using the
                // built-in, which the word VM does not keep track of.
                if let Some((_, global)) = lower.rsplit_once('\\')
                    && self.named_function(global).is_some()
                {
                    return self.unsupported("a late function that hides a built-in");
                }
                self.declare_function(function);
                return Ok(());
            }
            Some(Callee::User(other)) => format!(
                " (previously declared in {}:{})",
                program.unit.file, program.functions[other as usize].source.definition_line
            ),
            Some(_) => String::new(),
        };
        let message = format!("Cannot redeclare function {}(){previous}", declared.name);
        self.fatal(message, declared.definition_line)
    }

    /// `const NAME = ...` and `define()`. The value changes owner.
    pub(super) fn define_constant(&mut self, name: WordVal, value: WordVal) -> Res<bool> {
        let text = self.text(name);
        let exists =
            self.user_constants.contains_key(&name) || self.program.host.constant(&text).is_some();
        if exists {
            self.drop_quietly(value);
            let message =
                format!("Constant {text} already defined, this will be an error in PHP 9");
            self.warn(&message)?;
            return Ok(false);
        }
        self.user_constants.insert(name, value);
        Ok(true)
    }

    /// A constant by name, still the table's.
    pub(super) fn constant_by_name(&mut self, name: &str) -> Res<Option<WordVal>> {
        match name.to_ascii_lowercase().as_str() {
            "null" => return Ok(Some(WordVal::NULL)),
            "true" => return Ok(Some(WordVal::TRUE)),
            "false" => return Ok(Some(WordVal::FALSE)),
            _ => {}
        }
        let word = self
            .heap
            .strings
            .intern(name.trim_start_matches('\\').as_bytes());
        if let Some(&value) = self.user_constants.get(&word) {
            return Ok(Some(value));
        }
        let Some(value) = self.program.host.constant(name) else {
            return Ok(None);
        };
        if deprecations::kept_constant_notice(ItemKind::Constant, name).is_some() {
            return self.unsupported("a deprecated constant of PHP");
        }
        let value = self.from_value(&value)?;
        self.user_constants.insert(word, value);
        Ok(Some(value))
    }

    /// Stops the run for a constant PHP has and Phera leaves out on purpose.
    pub(super) fn refuse_omitted_constant(&mut self, name: &str) -> Res {
        match deprecations::omitted(ItemKind::Constant, name) {
            Some(_) => self.unsupported(&format!("the constant {name}")),
            None => Ok(()),
        }
    }

    fn global_constant(&mut self, symbol: SymbolId) -> Res<WordVal> {
        let program = self.program;
        let written = &program.unit.symbols[symbol.index()];
        for name in std::iter::once(&written.name).chain(&written.fallback) {
            if let Some(value) = self.constant_by_name(name)? {
                return Ok(value);
            }
        }
        let global = written.fallback.as_ref().unwrap_or(&written.name);
        if matches!(global.as_str(), "STDIN" | "STDOUT" | "STDERR") {
            return self.unsupported("the streams of the command line");
        }
        self.refuse_omitted_constant(global)?;
        let message = format!("Undefined constant \"{}\"", written.name);
        self.throw_error("Error", message)
    }

    fn fetch_class_constant(&mut self, dst: Reg, class: u32, name: WordVal) -> Res<Flow> {
        if self.lower_word(name) == self.words.class {
            return self.give(dst, self.classes[class as usize].name);
        }
        let value = self.class_constant(class, name)?;
        let value = self.heap.own(value);
        self.give(dst, value)
    }

    fn instance_of(&mut self, src: Reg, class: SymbolId) -> Res<bool> {
        let value = self.operand(src)?;
        let written = self.symbol_word(class);
        if let Some(class) = self.relative_class(written)? {
            return Ok(value.is_object() && self.is_subclass(self.heap.object(value).class, class));
        }
        let is = self.is_instance(value, class).unwrap_or(false);
        let tests = [
            WordOpcode::InstanceOf,
            WordOpcode::InstanceOfBranch,
            WordOpcode::InstanceOfBranchIf,
        ];
        if value.is_object()
            && let Some(site) = self.own_site(&tests)
        {
            let class = self.heap.object(value).class;
            self.caches[site].put(class, is.into());
        }
        Ok(is)
    }

    fn dynamic_instance_of(&mut self, source: Reg, class: Reg) -> Res<bool> {
        let value = self.operand(source)?;
        let class = self.operand(class)?;
        let of = if class.is_object() {
            Some(self.heap.object(class).class)
        } else if class.is_string() {
            let lower = self.lower_word(class);
            self.class_names.get(&lower).copied()
        } else {
            let message = "Class name must be a valid object or a string".into();
            return self.throw_error("Error", message);
        };
        Ok(value.is_object()
            && of.is_some_and(|of| self.is_subclass(self.heap.object(value).class, of)))
    }

    fn clone_with(&mut self, src: Reg, with: Option<Reg>) -> Res<WordVal> {
        let value = self.operand(src)?;
        if !value.is_object() {
            let message = format!(
                "clone(): Argument #1 ($object) must be of type object, {} given",
                self.type_name(value)
            );
            return self.throw_error("TypeError", message);
        }
        let class = self.heap.object(value).class;
        let linked = &self.classes[class as usize];
        if let Some(method) = linked.magic.clone
            && !self.may_call(&method, self.scope())
        {
            let message = format!(
                "Call to {} method {}::__clone() from {}",
                visibility_name(method.visibility),
                linked.display,
                self.scope_name()
            );
            return self.throw_error("Error", message);
        }
        if linked.is(is::CLOSURE) && with.is_some() {
            return self.unsupported("clone with on a closure");
        }
        if let Some(with) = with {
            let changes = self.operand(with)?;
            if !changes.is_array() {
                let message = format!(
                    "clone(): Argument #2 ($withProperties) must be of type array, {} given",
                    self.type_name(changes)
                );
                return self.throw_error("TypeError", message);
            }
        }
        let copy = self.clone_object(value)?;
        let Some(with) = with else {
            return Ok(copy);
        };
        let changes = self.operand(with)?;
        if self.shares_references(changes) {
            self.drop_quietly(copy);
            return self.unsupported("clone with properties that are references");
        }
        let elements: Vec<_> = self
            .heap
            .array_ref(changes)
            .into_iter()
            .flat_map(WordArray::iter)
            .collect();
        self.heap.object_mut(copy).flags |= super::heap::OBJECT_CLONING;
        let mut result = Ok(());
        for (key, value) in elements {
            let name = match key.as_string() {
                Some(name) => name,
                None => {
                    let digits = key.as_int().unwrap_or_default().to_string();
                    self.heap.strings.intern(digits.as_bytes())
                }
            };
            let value = self.heap.deref(value);
            let value = self.heap.own(value);
            result = self.assign_property(copy, name, value);
            if result.is_err() {
                break;
            }
        }
        self.heap.object_mut(copy).flags &= !super::heap::OBJECT_CLONING;
        self.reinitialized
            .retain(|&(object, _)| object != copy.handle());
        if let Err(error) = result {
            self.drop_quietly(copy);
            return Err(error);
        }
        Ok(copy)
    }

    /// Why a value is no callback, as built-ins say it.
    pub(super) fn not_callable_reason(&mut self, value: WordVal) -> Res<String> {
        let value = self.heap.deref(value);
        if value.is_string() {
            let name = self.text(value);
            return match name.split_once("::") {
                Some((class, method)) => Ok(self.method_reason(class, method)),
                None => {
                    self.refuse_lacking_function(&name)?;
                    Ok(format!(
                        "function \"{name}\" not found or invalid function name"
                    ))
                }
            };
        }
        let Some(pair) = self.heap.array_ref(value) else {
            // The empty array is a constant and not in the heap.
            let reason = match value.is_array() {
                true => "array callback must have exactly two members",
                false => "no array or string given",
            };
            return Ok(reason.to_owned());
        };
        let strings = &self.heap.strings;
        let part = |key| {
            pair.get(super::WordKey::int(key), strings)
                .map(|v| self.heap.deref(v))
        };
        Ok(match (pair.len(), part(0), part(1)) {
            _ if pair.len() != 2 => "array callback must have exactly two members".to_owned(),
            (_, Some(target), Some(method)) if method.is_string() => {
                let class = if target.is_object() {
                    let class = self.heap.object(target).class;
                    self.classes[class as usize].display.clone()
                } else if target.is_string() {
                    self.text(target)
                } else {
                    let reason = "first array member is not a valid class name or object";
                    return Ok(reason.to_owned());
                };
                let method = self.text(method);
                self.method_reason(&class, &method)
            }
            _ => "second array member is not a valid method".to_owned(),
        })
    }

    fn method_reason(&self, class: &str, method: &str) -> String {
        let lower = |text: &str| {
            let lower = text.to_ascii_lowercase();
            self.heap.strings.find_interned(lower.as_bytes())
        };
        let Some(&id) = lower(class).and_then(|name| self.class_names.get(&name)) else {
            return format!("class \"{class}\" not found");
        };
        let class = &self.classes[id as usize];
        match lower(method).and_then(|name| class.methods.get(&name)) {
            None => format!(
                "class {} does not have a method \"{method}\"",
                class.display
            ),
            Some(found) if found.visibility != phera_bytecode::Visibility::Public => format!(
                "cannot access {} method {}::{method}()",
                visibility_name(found.visibility),
                class.display
            ),
            Some(_) => format!(
                "non-static method {}::{method}() cannot be called statically",
                class.display
            ),
        }
    }
}

const fn jump_when(condition: bool, target: u32) -> Flow {
    if condition {
        Flow::Jump(target)
    } else {
        Flow::Next
    }
}
