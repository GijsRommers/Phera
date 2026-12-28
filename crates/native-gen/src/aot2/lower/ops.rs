//! Instructions that are not calls.

use phera_bytecode::facts::{ClassBound, FunctionRef, SoundMask, SoundType, UnitRef};
use phera_bytecode::{
    BinaryOp, BuiltinFrame, BuiltinUnary, CallResult, CaptureKind, CastKind, ClosureBinding,
    ConstId, FetchMode, IncDec, Instruction as I, NameId, PathBase, PathId, Reg, SymbolId,
    TRAIT_CLASS_NAME, Target, TypeId, TypeMask, UnaryOp,
};

use super::super::classes::Literal;
use super::super::flow::Kind;
use super::super::resolve::{Callee, closure_in};
use super::{Body, DESTRUCTIBLE, LOADED, Mode, Next, Operand, Rep, Slot, State, VALUE, abi};

const SCALAR_NUMBER: SoundMask = SoundMask(SoundMask::INT.0 | SoundMask::FLOAT.0);
/// How far ahead the elements of an array literal are counted.
const MAP_REACH: usize = 64;

impl Body<'_> {
    pub(super) fn step(&mut self, state: &mut State, index: usize) -> Next {
        match self.flow.steps[index].kind {
            Kind::Op(op) => self.op(state, index, op),
            Kind::Method { site, dst, result } => self.method_call(state, site, dst, result),
            Kind::Frameless {
                native,
                args,
                count,
                dst,
                result,
            } => self.frameless_step(state, native, args, count, dst, result),
            Kind::Bridge { last } => match self.make_closure(state, index, last) {
                Some(()) => Next::Continue,
                None => match self.change_property(state, index, last) {
                    Some(next) => next,
                    None => self.bridge_call(state, index, last),
                },
            },
            Kind::Opaque => self.side_exit(state),
        }
    }

    /// For an instruction without code of its own: the interpreter runs it in
    /// this frame where it can, or else the rest of this activation.
    pub(super) fn side_exit(&mut self, state: &mut State) -> Next {
        if self.make_closure(state, self.at, self.at).is_some() {
            return Next::Continue;
        }
        match self.bridge_step(state) {
            Some(next) => next,
            None if self.probing => self.guess(state),
            None => self.abandon(state),
        }
    }

    /// Goes on as if the interpreter had run this step.
    fn guess(&mut self, state: &mut State) -> Next {
        let kind = self.flow.steps[self.at].kind;
        let writes = |slot| super::super::flow::writes(self.f, kind, Reg(slot as u16));
        let written: Vec<usize> = (0..self.flow.first_iterator)
            .filter(|&slot| writes(slot))
            .collect();
        for slot in written {
            // More than one is likely not to be what it does, but what is not
            // known about it.
            let value = match state[slot].mask.contains(SoundMask::UNDEF) {
                true => Slot::of(SoundMask(super::VALUE.0 | SoundMask::UNDEF.0)),
                false => Slot::VALUE,
            };
            self.set(state, slot, value, "");
        }
        Next::Continue
    }

    /// Hands the rest of this activation to the interpreter.
    pub(super) fn abandon(&mut self, state: &State) -> Next {
        // A body that always does so before its first branch only adds work.
        if self.current == self.root {
            self.failure = Some(super::SkipReason::Unsupported(self.pc()));
        }
        self.decline(state);
        self.is_cold = true;
        Next::Ends
    }

    fn op(&mut self, state: &mut State, index: usize, op: I) -> Next {
        match op {
            I::Nop => {}
            I::LoadInt { dst, value } => {
                self.assign(state, dst, Slot::INT, &format!("{value}"));
            }
            I::LoadNull { dst } => self.assign(state, dst, Slot::NULL, "Aot2Val::NULL"),
            I::LoadBool { dst, value } => {
                self.assign(state, dst, Slot::BOOL, &format!("{value}"));
            }
            I::LoadConst { dst, constant }
            | I::AssignConst {
                local: dst,
                constant,
            } => {
                self.load_constant(state, dst.index(), self.home, constant);
            }
            I::Move { dst, src } | I::Assign { local: dst, src } => {
                self.defined(state, src.index());
                self.copy(state, dst.index(), src.index());
            }
            I::AssignTake { local, src } => {
                if local != src {
                    if state[src.index()].literal != LOADED {
                        self.copy(state, local.index(), src.index());
                        state[src.index()] = Slot::EMPTY;
                        return Next::Continue;
                    }
                    self.release(state, local.index());
                    let slot = state[src.index()];
                    let text = self.bare(state, src.index());
                    state[src.index()] = Slot::EMPTY;
                    self.set(state, local.index(), slot, &text);
                }
            }
            I::Clear { reg } => self.release(state, reg.index()),
            I::ClearSet { registers } => {
                for reg in registers.iter() {
                    self.release(state, reg.index());
                }
            }
            I::UnsetLocal { local } => {
                self.release(state, local.index());
                state[local.index()] = Slot::UNDEF;
            }
            I::Unary { op, dst, src } => {
                self.defined(state, src.index());
                self.unary(state, op, dst, src);
            }
            I::Cast { to, dst, src } => {
                self.defined(state, src.index());
                let text = to == CastKind::String && state[src.index()].may_be(SoundMask::OBJECT);
                let done = text
                    .then(|| {
                        self.attempt(state, dst.index(), Slot::STRING, |body, state| {
                            body.cast(state, to, dst, src);
                            Some(())
                        })
                    })
                    .flatten();
                if done.is_none() {
                    self.cast(state, to, dst, src);
                }
            }
            I::Binary { op, dst, lhs, rhs } => {
                self.defined(state, lhs.index());
                self.defined(state, rhs.index());
                self.binary_or_text(state, op, dst, lhs, rhs);
            }
            I::BinaryInt { op, dst, lhs, rhs } => {
                self.defined(state, lhs.index());
                self.binary(
                    state,
                    op,
                    dst.index(),
                    Operand::Reg(lhs.index()),
                    Operand::Int(rhs),
                );
            }
            I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
                let (target, source) = (local.index(), src.index());
                if op == BinaryOp::Concat
                    && let Some(cell) = self.bound(state, target)
                    && Self::is_certain(state, cell)
                {
                    self.defined(state, source);
                    let (value, boxes) = self.boxed(state, Operand::Reg(source));
                    let temp = self.temp();
                    self.line(&format!("let {temp} = rt.append_cell(r{cell}, {value});"));
                    self.drop_boxes(&[boxes]);
                    self.decline_if(state, &format!("!{temp}"));
                    if matches!(op_of(self, index), I::AssignOpTake { .. }) {
                        self.release_after(state, source);
                    }
                    return Next::Continue;
                }
                self.defined(state, target);
                self.defined(state, source);
                self.binary_or_text(state, op, local, local, src);
                if matches!(op_of(self, index), I::AssignOpTake { .. }) {
                    self.release_after(state, source);
                }
            }
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            }
            | I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                self.defined(state, lhs.index());
                self.defined(state, rhs.index());
                let (a, b) = (Operand::Reg(lhs.index()), Operand::Reg(rhs.index()));
                let condition = self.comparison(state, op, a, b);
                let when = matches!(op_of(self, index), I::BinaryBranchIf { .. });
                return self.branch(state, index, &condition, when, target);
            }
            I::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            }
            | I::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => {
                self.defined(state, lhs.index());
                let (a, b) = (Operand::Reg(lhs.index()), Operand::Int(rhs));
                let condition = self.comparison(state, op, a, b);
                let when = matches!(op_of(self, index), I::BinaryIntBranchIf { .. });
                return self.branch(state, index, &condition, when, target);
            }
            I::IncDecLocal { mode, dst, local } => {
                self.defined(state, local.index());
                let before = matches!(mode, IncDec::PreIncrement | IncDec::PreDecrement);
                let used = self
                    .flow
                    .live
                    .contains(self.flow.steps[index].next, dst.index());
                if used && !before {
                    self.copy(state, dst.index(), local.index());
                }
                self.increment(state, local.index(), delta(mode));
                if used && before {
                    self.copy(state, dst.index(), local.index());
                }
            }
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                self.defined(state, local.index());
                self.increment(state, local.index(), delta.into());
                self.store_cell(state, local.index());
                self.jump(state, target);
                return Next::Ends;
            }
            I::Jump { target } => {
                self.jump(state, target);
                return Next::Ends;
            }
            I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => {
                self.defined(state, condition.index());
                let text = self.truthy(state, condition.index());
                let when = matches!(op, I::JumpIf { .. });
                return self.branch(state, index, &text, when, target);
            }
            I::JumpIfNull {
                value,
                target,
                quiet,
            }
            | I::JumpIfNotNull {
                value,
                target,
                quiet,
            } => {
                let slot = value.index();
                if !quiet {
                    self.defined(state, slot);
                }
                let text = self.is_null(state, slot);
                let mut null = state.clone();
                let mut other = state.clone();
                let jump_on_null = matches!(op, I::JumpIfNull { .. });
                let Some(jump) = self.flow.step_at(target) else {
                    return self.side_exit(state);
                };
                let next = self.flow.steps[index].next;
                let (null_step, other_step) = if jump_on_null {
                    (jump, next)
                } else {
                    (next, jump)
                };
                self.line(&format!("if {text} {{"));
                self.depth += 1;
                // A variable without a value stays one: the next read warns.
                self.narrow(&mut null, slot, SoundMask::NULL.union(SoundMask::UNDEF));
                self.goto(&null, null_step);
                self.depth -= 1;
                self.line("}");
                self.narrow(&mut other, slot, SoundMask(VALUE.0 & !SoundMask::NULL.0));
                self.goto(&other, other_step);
                return Next::Ends;
            }
            I::ReceiveDefault { param, passed } => {
                if self.takes_reference(param.index()) {
                    return match self.default_cell(state, index, param.index(), passed) {
                        Some(next) => next,
                        None => self.side_exit(state),
                    };
                }
                return self.default(state, index, param, passed);
            }
            I::BuiltinUnary { op, dst, src } | I::NamespacedBuiltin { op, dst, src } => {
                self.defined(state, src.index());
                let (usual, value) = match op {
                    BuiltinUnary::Strlen => (SoundMask::STRING, Slot::INT),
                    BuiltinUnary::StrToLower => (SoundMask::STRING, Slot::STRING),
                    BuiltinUnary::Count | BuiltinUnary::Sizeof => (SoundMask::ARRAY, Slot::INT),
                    _ => (SoundMask::UNKNOWN, Slot::VALUE),
                };
                let done = (!usual.contains(state[src.index()].mask))
                    .then(|| {
                        self.attempt(state, dst.index(), value, |body, state| {
                            body.builtin(state, op, dst, src);
                            Some(())
                        })
                    })
                    .flatten();
                if done.is_none() {
                    self.builtin(state, op, dst, src);
                }
            }
            I::GuardBuiltin { function, call } => {
                if matches!(self.world.callee(self.home, function), Callee::Native(_)) {
                    return Next::Continue;
                }
                let text = format!("rt.is_builtin({})", self.symbol_id(function));
                return self.branch(state, index, &text, false, call);
            }
            I::IssetLocal { dst, local } => {
                let text = self.is_null(state, local.index());
                self.assign(state, dst, Slot::BOOL, &format!("!({text})"));
            }
            I::FetchThis { dst } => {
                if self.is_static || self.scope.is_none() {
                    return self.side_exit(state);
                }
                let slot = Slot::typed(self.world.this_type(self.scope));
                self.release(state, dst.index());
                let temp = self.temp();
                self.line(&format!("let {temp} = rt.this_value(this);"));
                self.set(state, dst.index(), slot, &format!("own(rt, {temp})"));
            }
            I::InstanceOf { dst, src, class } => {
                self.defined(state, src.index());
                let Some(text) = self.instance_of(state, src.index(), class) else {
                    return self.side_exit(state);
                };
                self.put(state, dst, Slot::BOOL, &text, &[src.index()]);
            }
            I::InstanceOfBranch { src, class, target }
            | I::InstanceOfBranchIf { src, class, target } => {
                self.defined(state, src.index());
                let Some(text) = self.instance_of(state, src.index(), class) else {
                    return self.side_exit(state);
                };
                let when = matches!(op, I::InstanceOfBranchIf { .. });
                return self.instance_branch(state, index, &text, when, src, class, target);
            }
            I::DynamicInstanceOf { dst, source, class } => {
                let text = self.instance_of_value(state, source, class);
                self.put(
                    state,
                    dst,
                    Slot::BOOL,
                    &text,
                    &[source.index(), class.index()],
                );
            }
            I::DynamicInstanceOfBranch { src, class, target }
            | I::DynamicInstanceOfBranchIf { src, class, target } => {
                let text = self.instance_of_value(state, src, class);
                let when = matches!(op, I::DynamicInstanceOfBranchIf { .. });
                return self.branch(state, index, &text, when, target);
            }
            I::ArrayKeyExists { dst, key, array } => {
                self.defined(state, key.index());
                self.defined(state, array.index());
                let (array_text, a) = self.boxed(state, Operand::Reg(array.index()));
                let (key_text, b) = self.boxed(state, Operand::Reg(key.index()));
                let call = format!("rt.key_exists({array_text}, {key_text})");
                let text = self.asked(state, &call, &[a, b]);
                self.put(state, dst, Slot::BOOL, &text, &[key.index(), array.index()]);
            }
            I::InLiteralArray {
                dst,
                needle,
                haystack,
                strict,
            } => {
                self.defined(state, needle.index());
                let haystack = self.constant(haystack).1;
                let temp = self.temp();
                self.line(&format!("let {temp} = {haystack};"));
                let (text, boxes) = self.boxed(state, Operand::Reg(needle.index()));
                let call = format!("rt.in_literal({temp}, {text}, {strict})");
                let text = self.asked(state, &call, &[boxes]);
                self.put(state, dst, Slot::BOOL, &text, &[needle.index()]);
            }
            I::FetchClassConstant { dst, class, name } => {
                self.defined(state, class.index());
                let is_class = self
                    .unit
                    .names
                    .get(name.index())
                    .is_none_or(|name| name.eq_ignore_ascii_case("class"));
                if state[class.index()].rep() != Rep::Boxed {
                    return self.side_exit(state);
                }
                if is_class {
                    // `$object::class`. The class can be one the build does
                    // not know.
                    let object = self.bare(state, class.index());
                    let named = |body: &mut Self, state: &mut State| {
                        let found = body.temp();
                        body.line(&format!("let {found} = rt.class_of({object});"));
                        body.decline_if(state, &format!("{found} == NO_CLASS"));
                        let text = format!("rt.class_name(DENSE_CLASS | {found})");
                        body.put(state, dst, Slot::STRING, &text, &[class.index()]);
                        Some(())
                    };
                    if self
                        .attempt(state, dst.index(), Slot::STRING, named)
                        .is_none()
                    {
                        named(self, state);
                    }
                    return Next::Continue;
                }
                let text = format!(
                    "rt.class_constant_of({}, {}, {})",
                    self.bare(state, class.index()),
                    self.name_id(name),
                    self.func()
                );
                self.helper(
                    state,
                    dst.index(),
                    Slot::VALUE,
                    &text,
                    &[],
                    &[class.index()],
                );
            }
            I::FetchConstant { dst, constant } => {
                let text = format!("rt.named_constant({})", self.symbol_id(constant));
                self.helper(state, dst.index(), Slot::VALUE, &text, &[], &[]);
            }
            I::FetchNamedClassConstant { dst, class, name }
                if let Some(literal) = self.class_literal(class, name) =>
            {
                let (literal, is_there) = literal;
                if !is_there {
                    let class = self.class_operand(state, class);
                    let class = class.unwrap_or_default();
                    self.decline_if(state, &format!("!rt.class_loaded({class})"));
                }
                match literal.load {
                    I::LoadConst { constant, .. } => {
                        self.quoted.insert(literal.unit);
                        self.load_constant(state, dst.index(), literal.unit.0 as usize, constant);
                    }
                    I::LoadInt { value, .. } => {
                        self.assign(state, dst, Slot::INT, &format!("{value}"));
                    }
                    I::LoadBool { value, .. } => {
                        self.assign(state, dst, Slot::BOOL, &format!("{value}"));
                    }
                    _ => self.assign(state, dst, Slot::NULL, "Aot2Val::NULL"),
                }
            }
            I::FetchNamedClassConstant { dst, class, name } => {
                let Some(class) = self.class_operand(state, class) else {
                    return self.side_exit(state);
                };
                let text = format!(
                    "rt.class_constant({class}, {}, {})",
                    self.name_id(name),
                    self.func()
                );
                self.helper(state, dst.index(), Slot::VALUE, &text, &[], &[]);
            }
            I::FetchClassName { dst, class } => {
                let text = if self.class_word(class).is_some() {
                    let Some(class) = self.class_operand(state, class) else {
                        return self.side_exit(state);
                    };
                    format!("rt.class_name({class})")
                } else if self.unit.symbols[class.index()].written == TRAIT_CLASS_NAME {
                    return self.side_exit(state);
                } else {
                    format!("rt.symbol_name({})", self.symbol_id(class))
                };
                self.release(state, dst.index());
                self.set(state, dst.index(), Slot::STRING, &text);
            }
            I::Clone {
                dst,
                src,
                with: None,
            } => {
                self.defined(state, src.index());
                let (Rep::Boxed, true) = (
                    state[src.index()].rep(),
                    state[src.index()].may_be(SoundMask::OBJECT),
                ) else {
                    return self.side_exit(state);
                };
                let object = Slot {
                    mask: SoundMask::OBJECT,
                    ..state[src.index()]
                };
                let made = self.attempt(state, dst.index(), Slot::VALUE, |body, state| {
                    body.clone_call(state, dst.index(), src.index(), Slot::typed(object.ty()));
                    Some(())
                });
                return match made {
                    Some(next) => next,
                    None => self.side_exit(state),
                };
            }
            I::BindStatic {
                local,
                variable,
                initialized,
            } => {
                // Without a write the variable keeps its first value, and a
                // copy of it stands for the reference PHP binds. With one,
                // `statics` keeps the copy current.
                if !self.is_written_static(local) && !self.writes_of(local).is_empty() {
                    return self.side_exit(state);
                }
                let text = format!("rt.static_variable({}, {})", self.func(), variable.0);
                self.helper(state, local.index(), Slot::VALUE, &text, &[], &[]);
                self.jump(state, initialized);
                return Next::Ends;
            }
            I::NewArray { dst, capacity } => {
                let text = if capacity == 0 {
                    "Aot2Val::EMPTY_ARR".to_owned()
                } else {
                    match self.map_entries(index) {
                        0 => format!("rt.new_array({capacity})"),
                        entries => format!("rt.new_map({entries})"),
                    }
                };
                self.release(state, dst.index());
                self.set(state, dst.index(), Slot::ARRAY, &text);
            }
            I::ArrayPush { array, src } => {
                self.defined(state, src.index());
                let (value, boxes) = self.boxed(state, Operand::Reg(src.index()));
                let call = format!("rt.array_push(r{}, {value})", array.index());
                self.consume(state, array.index(), Slot::ARRAY, &call, &[boxes]);
            }
            I::ArraySet { array, key, src } => {
                self.defined(state, key.index());
                self.defined(state, src.index());
                let (key, a) = match self.literal_key(state, key.index()) {
                    Some(key) => (key, None),
                    None => self.boxed(state, Operand::Reg(key.index())),
                };
                let (value, b) = self.boxed(state, Operand::Reg(src.index()));
                let call = format!("rt.array_set(r{}, {key}, {value})", array.index());
                self.consume(state, array.index(), Slot::ARRAY, &call, &[a, b]);
            }
            I::ArrayFill {
                array,
                src,
                position,
            } => {
                self.defined(state, src.index());
                let (value, boxes) = self.boxed(state, Operand::Reg(src.index()));
                let call = format!("rt.array_fill(r{}, {position}, {value})", array.index());
                self.consume(state, array.index(), Slot::ARRAY, &call, &[boxes]);
            }
            I::IterStart { iter, src, .. } => {
                self.defined(state, src.index());
                if !state[src.index()].may_be(SoundMask::ARRAY) {
                    return self.side_exit(state);
                }
                let (subject, boxes) = self.boxed(state, Operand::Reg(src.index()));
                self.release(state, self.flow.iterator(iter));
                let call = format!("rt.iter_start({subject})");
                self.helper(
                    state,
                    self.flow.iterator(iter),
                    Slot::of(SoundMask::RESOURCE),
                    &call,
                    &[boxes],
                    &[],
                );
                // Only an array gets this far.
                self.narrow(state, src.index(), SoundMask::ARRAY);
            }
            I::IterNext { iter, value, end } => {
                return self.iterate(state, index, self.flow.iterator(iter), None, value, end);
            }
            I::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } => {
                return self.iterate(
                    state,
                    index,
                    self.flow.iterator(iter),
                    Some(key),
                    value,
                    end,
                );
            }
            I::IterEnd { iter } => {
                // An iterator over an array; the array itself is still in
                // the register the loop read it from.
                self.line(&format!("drop_ref(rt, r{});", self.flow.iterator(iter)));
                state[self.flow.iterator(iter)] = Slot::EMPTY;
            }
            I::Echo { src } => {
                self.defined(state, src.index());
                let (value, boxes) = self.boxed(state, Operand::Reg(src.index()));
                let temp = self.temp();
                self.line(&format!("let {temp} = rt.echo({value});"));
                self.drop_boxes(&[boxes]);
                self.decline_if(state, &format!("!{temp}"));
            }
            I::Throw { source } => {
                self.is_cold = true;
                return self.throw(state, source);
            }
            // `{main}` ends in the interpreter, which has more to do then.
            I::Return { .. } | I::ReturnNull if self.world.is_main(self.target) => {
                return self.side_exit(state);
            }
            I::Return { src } => return self.give_back(state, src),
            I::ReturnNull => return self.give_back_null(state),
            I::CheckReturn { source } => {
                self.defined(state, source.index());
                if !self.check_return(state, source.index()) {
                    return self.side_exit(state);
                }
            }
            // A default the compiler could not check, such as a constant.
            I::CheckType { local, ty } => {
                let slot = local.index();
                self.defined(state, slot);
                if self.cell(slot).is_some()
                    || state[slot].rep() == Rep::Empty
                    || !self.check_declared(state, slot, ty)
                {
                    return self.side_exit(state);
                }
            }
            I::BuiltinFrame {
                op: BuiltinFrame::AssertionsDisabled,
                dst,
            } => {
                self.release(state, dst.index());
                self.set(state, dst.index(), Slot::BOOL, "rt.assertions_off()");
            }
            I::FetchProp { .. }
            | I::AssignProp { .. }
            | I::IncDecProp { .. }
            | I::FetchIndex { .. }
            | I::Fetch { .. }
            | I::AppendLocal { .. }
            | I::AssignPath { .. }
            | I::AssignPathFromLocal { .. }
            | I::AssignOpPath { .. }
            | I::IncDecPath { .. }
            | I::UnsetPath { .. }
            | I::IssetPath { .. } => return self.path_op(state, index, op),
            I::MakeReference { dst, path } => {
                // The call takes the variable itself.
                if !self.flow.references.iter().any(|bound| bound.make == index)
                    && self.make_reference(state, dst, path).is_none()
                {
                    return self.side_exit(state);
                }
            }
            I::BindReference { path, src } => {
                if self.bind_reference(state, src, path).is_none() {
                    return self.side_exit(state);
                }
            }
            I::CallNativeDirect { .. }
            | I::InitCall { .. }
            | I::InitMethodCall { .. }
            | I::InitStaticCall { .. }
            | I::InitDynamicCall { .. }
            | I::DynamicMethodCall { .. }
            | I::New { .. }
            | I::SendSpread { .. }
            | I::SendValue { .. }
            | I::SendTake { .. }
            | I::SendConst { .. }
            | I::SendLocal { .. }
            | I::SendPath { .. }
            | I::Call { .. }
            | I::CallDirect { .. } => return self.call_op(state, index, op),
            _ => return self.side_exit(state),
        }
        Next::Continue
    }

    /// The instructions that change or alias a static variable's local after
    /// its initializer.
    pub(super) fn writes_of(&self, local: Reg) -> Vec<usize> {
        // The calls whose arguments are being sent, by their first instruction.
        let mut open = Vec::new();
        self.f
            .instructions
            .iter()
            .enumerate()
            .filter(|&(index, &op)| !self.leaves_alone(local, (index, op), &mut open))
            .map(|(index, _)| index)
            .collect()
    }

    fn leaves_alone(&self, local: Reg, (index, op): (usize, I), open: &mut Vec<usize>) -> bool {
        let rooted = |path: PathId| self.f.paths[path.index()].base == PathBase::Register(local);
        match op {
            I::InitCall { .. }
            | I::InitMethodCall { .. }
            | I::InitStaticCall { .. }
            | I::InitDynamicCall { .. }
            | I::New { .. }
            | I::StaticCall { .. }
            | I::NewDynamic { .. }
            | I::DynamicMethodCall { .. }
            | I::InitUserCallback { .. } => {
                open.push(index);
                true
            }
            I::Call { dst, .. } | I::MakeCallable { dst } => {
                open.pop();
                dst != local
            }
            I::SendLocal { local: sent } if sent == local => self.sends_value(open.last()),
            I::SendPath { path } if rooted(path) => self.sends_value(open.last()),
            I::SendLocal { .. } | I::SendPath { .. } => true,
            I::BindStatic { .. } | I::InitStatic { .. } => true,
            I::AssignConst { local: to, .. } | I::AssignTake { local: to, .. } => to != local,
            I::AppendLocal { .. } => false,
            I::SendTake { src, .. } => src != local,
            I::CallNativeDirect {
                args, count, dst, ..
            } => {
                let window = args.index()..args.index() + usize::from(count);
                dst != local && !window.contains(&local.index())
            }
            I::Capture { src, kind } => src != local || kind == CaptureKind::Value,
            I::AssignPath { path, .. }
            | I::AssignPathFromLocal { path, .. }
            | I::AssignOpPath { path, .. }
            | I::IncDecPath { path, .. }
            | I::UnsetPath { path }
            | I::MakeReference { path, .. }
            | I::BindReference { path, .. }
            | I::IterStartReference { path, .. } => !rooted(path),
            I::Clear { .. } | I::ClearSet { .. } | I::SendConst { .. } => true,
            I::CallMethod { dst, .. }
            | I::Fetch { dst, .. }
            | I::FetchIndex { dst, .. }
            | I::FetchProp { dst, .. } => dst != local,
            op => {
                let mut written = false;
                phera_compiler::register_operands(self.f, op, |_| {}, |reg| written |= reg == local)
                    && !written
            }
        }
    }

    /// A closure expression, whose captures are the steps in front of `last`.
    fn make_closure(&mut self, state: &mut State, first: usize, last: usize) -> Option<()> {
        let Kind::Op(I::MakeClosure {
            dst,
            function,
            binding,
        }) = self.flow.steps[last].kind
        else {
            return None;
        };
        if self.mode != Mode::Body {
            return None;
        }
        let mut captured = Vec::new();
        for at in first..last {
            match self.flow.steps[at].kind {
                Kind::Op(I::Capture {
                    src,
                    kind: CaptureKind::Reference,
                }) => {
                    let cell = self.cell(src.index())?;
                    if self.bound(state, src.index()).is_none() {
                        // Not before all captures are known to have code.
                        self.load_text(state, src.index());
                    }
                    captured.push(cell);
                }
                Kind::Op(I::Capture { src, kind }) => {
                    self.look(state, src.index());
                    // The interpreter warns about a variable without a value.
                    let is_set = state[src.index()].rep() != Rep::Empty
                        && !state[src.index()].may_be(SoundMask::UNDEF);
                    if kind == CaptureKind::Value && !is_set {
                        return None;
                    }
                    captured.push(src.index());
                }
                _ => return None,
            }
        }
        for &slot in &captured {
            if let Some(place) = slot.checked_sub(self.flow.first_cell)
                && let Some(&local) = self.flow.cells.get(place)
            {
                self.bind(state, local);
            }
        }
        let closure = closure_in(UnitRef(self.home as u32), function);
        let types = captured.iter().map(|&reg| self.shown_type(state, reg));
        let types = types.collect();
        self.note_captures(closure, types);
        let (mut texts, mut boxes) = (Vec::new(), Vec::new());
        for reg in captured {
            self.load_text(state, reg);
            let (text, made) = match state[reg] {
                Slot::UNDEF => ("Aot2Val::UNDEF".to_owned(), None),
                _ => self.boxed(state, Operand::Reg(reg)),
            };
            texts.push(text);
            boxes.push(made);
        }
        let mut flags = 0;
        if self.is_static {
            flags |= abi::STATIC_AROUND;
        }
        if binding == ClosureBinding::Static {
            flags |= abi::STATIC_CLOSURE;
        }
        self.named.insert(closure);
        let temp = self.temp();
        self.line(&format!(
            "let {temp} = rt.make_closure({}, (this, {}), {flags}, &[{}]);",
            self.world.layout.function_id(closure),
            self.func(),
            texts.join(", ")
        ));
        self.drop_boxes(&boxes);
        self.decline_if(state, &format!("{temp}.declined()"));
        self.release(state, dst.index());
        let object = Slot::of(SoundMask::OBJECT);
        self.set(state, dst.index(), object, &format!("{temp}.val()"));
        Some(())
    }

    /// Whether the call that starts at `init` takes every argument by value.
    /// A method found on `$this` answers for what overrides it, whose
    /// parameters PHP requires to agree.
    fn sends_value(&self, init: Option<&usize>) -> bool {
        let Some(&init) = init else { return false };
        let target = match self.f.instructions[init] {
            I::InitCall { function } => match self.world.callee(self.home, function) {
                Callee::Php { function, .. } => Some(function),
                Callee::Native(name) => {
                    return self
                        .world
                        .native(&name)
                        .is_some_and(|id| self.config.natives[id as usize].references == 0);
                }
                Callee::Unknown => None,
            },
            I::InitMethodCall { receiver, method }
                if init > 0
                    && self.f.instructions[init - 1] == (I::FetchThis { dst: receiver }) =>
            {
                self.scope.and_then(|scope| {
                    let name = self.unit.names[method.index()].to_ascii_lowercase();
                    Some(self.world.method(scope, &name, Some(scope))?.0)
                })
            }
            _ => None,
        };
        target
            .and_then(|target| self.world.function(target))
            .is_some_and(|(_, f)| !f.parameters.iter().any(|parameter| parameter.by_reference))
    }

    // Moving values.

    /// Stores a constant or a bare value that does not read `dst`.
    fn assign(&mut self, state: &mut State, dst: Reg, value: Slot, text: &str) {
        self.release(state, dst.index());
        self.set(state, dst.index(), value, text);
    }

    /// Stores a bare value computed from `operands`, which may include `dst`.
    pub(super) fn put(
        &mut self,
        state: &mut State,
        dst: Reg,
        value: Slot,
        text: &str,
        operands: &[usize],
    ) {
        let dst = dst.index();
        if operands.contains(&dst) && state[dst].holds() {
            let temp = self.temp();
            self.line(&format!("let {temp} = {text};"));
            self.replace(state, dst, value, &temp);
        } else {
            self.release(state, dst);
            self.set(state, dst, value, text);
        }
    }

    /// `dst = src`, both keeping a value.
    pub(super) fn copy(&mut self, state: &mut State, dst: usize, src: usize) {
        if dst == src {
            return;
        }
        self.release(state, dst);
        let mut slot = state[src];
        slot.owned = slot.counted;
        if slot.literal != LOADED {
            if self.may_stand(dst) {
                self.note_rep(dst, slot);
                state[dst] = slot;
            } else {
                let text = format!("rt.constant({})", slot.literal);
                slot.literal = LOADED;
                self.set(state, dst, slot, &text);
            }
            return;
        }
        let text = if slot.rep() == Rep::Boxed {
            self.owned_copy(state, src)
        } else {
            self.bare(state, src)
        };
        if slot.rep() == Rep::Empty {
            state[dst] = Slot::EMPTY;
        } else {
            self.set(state, dst, slot, &text);
        }
    }

    /// `dst = call`, a helper that may decline. `boxes` are temporary boxes
    /// among its arguments; `operands` the registers it reads.
    pub(super) fn helper(
        &mut self,
        state: &mut State,
        dst: usize,
        value: Slot,
        call: &str,
        boxes: &[Option<String>],
        operands: &[usize],
    ) {
        // Giving up the old value first saves undoing the operation. Not for
        // a variable: a trace or an error handler could see it gone.
        let early = self.is_temp(dst) && !operands.contains(&dst);
        if early {
            self.release(state, dst);
        }
        let temp = self.temp();
        self.line(&format!("let {temp} = {call};"));
        self.drop_boxes(boxes);
        self.decline_if(state, &format!("{temp}.declined()"));
        let mut text = Self::unbox(value, &format!("{temp}.val()"));
        if value.rep() == Rep::Int && state[dst].can_destruct() {
            self.line(&format!("let {temp} = {text};"));
            text = temp;
        }
        self.replace(state, dst, value, &text);
    }

    /// `target = call`, where the helper consumes `target`'s old value unless
    /// it declines.
    pub(super) fn consume(
        &mut self,
        state: &mut State,
        target: usize,
        value: Slot,
        call: &str,
        boxes: &[Option<String>],
    ) {
        let temp = self.temp();
        self.line(&format!("let {temp} = {call};"));
        self.drop_boxes(boxes);
        self.decline_if(state, &format!("{temp}.declined()"));
        self.set(state, target, value, &format!("{temp}.val()"));
    }

    /// Releases an operand after the operation took effect. Only for values
    /// that cannot have a destructor; others stay for the next `Clear`, or
    /// the end of the function.
    fn release_after(&mut self, state: &mut State, slot: usize) {
        if state[slot].can_destruct() {
            // No object with a destructor is around while bodies run.
            self.line(&format!("let _ = release(rt, r{slot});"));
        } else if state[slot].holds() {
            self.line(&format!("drop_ref(rt, r{slot});"));
        }
        state[slot] = Slot::EMPTY;
    }

    /// Constant `id` of `unit` in a register, or for a text only the
    /// knowledge that it is there.
    fn load_constant(&mut self, state: &mut State, dst: usize, unit: usize, id: ConstId) {
        let (mut slot, text) = self.constant_in(unit, id);
        self.release(state, dst);
        let is_text = slot.mask == SoundMask::STRING && !slot.counted;
        if is_text && self.may_stand(dst) {
            slot.literal = self.world.layout.constants[unit] + id.0;
            self.note_rep(dst, slot);
            state[dst] = slot;
            return;
        }
        self.set(state, dst, slot, &text);
    }

    /// What a class constant is a name for, and whether the class is sure to
    /// be there: a method runs only after its class and what that extends.
    fn class_literal(&self, class: SymbolId, name: NameId) -> Option<(Literal, bool)> {
        let class = match self.class_word(class) {
            None => self
                .world
                .named_class(&self.unit.symbols.get(class.index())?.name)?,
            Some("self") => self.scope?,
            Some("parent") => self.world.class(self.scope?).parent?,
            Some(_) => match self.world.this_type(self.scope).class {
                ClassBound::Exact(class) => class,
                _ => return None,
            },
        };
        let name = self.unit.names.get(name.index())?;
        let literal = self.world.literal_constant(class, name, self.scope)?;
        let is_there = self
            .scope
            .is_some_and(|scope| self.world.derives(scope, class));
        Some((literal, is_there))
    }

    pub(super) fn constant(&mut self, id: phera_bytecode::ConstId) -> (Slot, String) {
        self.constant_in(self.home, id)
    }

    fn constant_in(&mut self, unit: usize, id: ConstId) -> (Slot, String) {
        use phera_bytecode::Constant;
        let string = Slot {
            counted: false,
            owned: false,
            ..Slot::STRING
        };
        let load = format!("rt.constant({})", self.world.layout.constants[unit] + id.0);
        match self.world.program.units[unit]
            .unit
            .constants
            .get(id.index())
        {
            Some(Constant::Null) => (Slot::NULL, "Aot2Val::NULL".to_owned()),
            Some(Constant::Bool(value)) => (Slot::BOOL, format!("{value}")),
            Some(Constant::Int(value)) => (Slot::INT, format!("{value}i64")),
            Some(Constant::Float(value)) => (
                Slot::FLOAT,
                format!("f64::from_bits({:#x})", value.to_bits()),
            ),
            Some(Constant::String(text)) => (
                string,
                abi::Aot2Val::small_str(text)
                    .map_or(load, |word| format!("Aot2Val({:#x})", word.0)),
            ),
            Some(Constant::Array(items)) if items.is_empty() => (
                Slot {
                    counted: false,
                    owned: false,
                    ..Slot::ARRAY
                },
                "Aot2Val::EMPTY_ARR".to_owned(),
            ),
            Some(Constant::Array(_)) => (Slot::ARRAY, load),
            None => {
                self.failure = Some(super::SkipReason::Malformed);
                (Slot::NULL, "Aot2Val::NULL".to_owned())
            }
        }
    }

    // Operators.

    fn slot_of(state: &State, operand: Operand) -> Slot {
        match operand {
            Operand::Reg(slot) => state[slot],
            Operand::Int(_) => Slot::INT,
        }
    }

    /// An operand as a bare `i64`, if it is one.
    fn int(&self, state: &State, operand: Operand) -> Option<String> {
        match operand {
            Operand::Int(value) => Some(format!("{value}i64")),
            Operand::Reg(slot) if state[slot].rep() == Rep::Int => Some(self.bare(state, slot)),
            Operand::Reg(_) => None,
        }
    }

    fn number(&self, state: &State, operand: Operand) -> Option<String> {
        match operand {
            Operand::Reg(slot) if state[slot].rep() == Rep::Float => Some(self.bare(state, slot)),
            _ => self
                .int(state, operand)
                .map(|text| format!("({text} as f64)")),
        }
    }

    pub(super) fn binary(
        &mut self,
        state: &mut State,
        op: BinaryOp,
        dst: usize,
        lhs: Operand,
        rhs: Operand,
    ) {
        use BinaryOp as B;
        let register = |operand: Operand| match operand {
            Operand::Reg(slot) => slot,
            Operand::Int(_) => usize::MAX,
        };
        let operands = [register(lhs), register(rhs)];
        let dst_reg = Reg(dst as u16);
        if is_comparison(op) {
            let text = self.comparison(state, op, lhs, rhs);
            return self.put(state, dst_reg, Slot::BOOL, &text, &operands);
        }
        if let (Some(a), Some(b)) = (self.int(state, lhs), self.int(state, rhs)) {
            let checked = match op {
                B::Add => Some("checked_add"),
                B::Subtract => Some("checked_sub"),
                B::Multiply => Some("checked_mul"),
                _ => None,
            };
            if let Some(method) = checked {
                let temp = self.temp();
                self.line(&format!("let Some({temp}) = {a}.{method}({b}) else {{"));
                self.nested_decline(state);
                self.line("};");
                return self.put(state, dst_reg, Slot::INT, &temp, &operands);
            }
            let literal = match rhs {
                Operand::Int(value) => Some(value),
                Operand::Reg(_) => None,
            };
            let text = match op {
                B::Modulo => {
                    if literal.is_none_or(|value| value == 0) {
                        self.decline_if(state, &format!("{b} == 0"));
                    }
                    Some(format!("{a}.wrapping_rem({b})"))
                }
                B::BitwiseAnd => Some(format!("{a} & {b}")),
                B::BitwiseOr => Some(format!("{a} | {b}")),
                B::BitwiseXor => Some(format!("{a} ^ {b}")),
                B::ShiftLeft | B::ShiftRight => {
                    if literal.is_none_or(|value| !(0..64).contains(&value)) {
                        self.decline_if(state, &format!("{b} as u64 > 63"));
                    }
                    let method = if op == B::ShiftLeft {
                        "wrapping_shl"
                    } else {
                        "wrapping_shr"
                    };
                    Some(format!("{a}.{method}({b} as u32)"))
                }
                B::Spaceship => Some(format!("({a} > {b}) as i64 - ({a} < {b}) as i64")),
                _ => None,
            };
            if let Some(text) = text {
                return self.put(state, dst_reg, Slot::INT, &text, &operands);
            }
        } else if let (Some(a), Some(b)) = (self.number(state, lhs), self.number(state, rhs)) {
            let sign = match op {
                B::Add => Some('+'),
                B::Subtract => Some('-'),
                B::Multiply => Some('*'),
                B::Divide => {
                    self.decline_if(state, &format!("{b} == 0.0"));
                    Some('/')
                }
                _ => None,
            };
            if let Some(sign) = sign {
                let text = format!("{a} {sign} {b}");
                return self.put(state, dst_reg, Slot::FLOAT, &text, &operands);
            }
        }
        if op == B::LogicalXor {
            let a = self.truthy_operand(state, lhs);
            let b = self.truthy_operand(state, rhs);
            return self.put(
                state,
                dst_reg,
                Slot::BOOL,
                &format!("{a} != {b}"),
                &operands,
            );
        }
        let (a, box_a) = self.boxed(state, lhs);
        let (b, box_b) = self.boxed(state, rhs);
        let (value, call) = if op == B::Concat {
            // Interpolation and explicit concatenation can both overwrite the
            // accumulator. Its word transfers only if append succeeds.
            if dst == operands[0] && dst != operands[1] && state[dst].rep() == Rep::Boxed {
                let call = format!("rt.append({a}, {b})");
                return self.consume(state, dst, Slot::STRING, &call, &[box_b]);
            }
            (Slot::STRING, format!("rt.concat({a}, {b})"))
        } else {
            let both =
                SoundMask(Self::slot_of(state, lhs).mask.0 | Self::slot_of(state, rhs).mask.0);
            let value = Slot::of(match op {
                B::Modulo | B::ShiftLeft | B::ShiftRight | B::Spaceship => SoundMask::INT,
                B::BitwiseAnd | B::BitwiseOr | B::BitwiseXor => {
                    SoundMask(SoundMask::INT.0 | SoundMask::STRING.0)
                }
                // `[1] + [2 => 3]`.
                B::Add if both.intersects(SoundMask::ARRAY) => {
                    SoundMask(SCALAR_NUMBER.0 | SoundMask::ARRAY.0)
                }
                B::Coalesce => VALUE,
                _ => SCALAR_NUMBER,
            });
            let call = match op {
                B::Add => format!("add(rt, {a}, {b})"),
                B::Subtract => format!("subtract(rt, {a}, {b})"),
                B::Multiply => format!("multiply(rt, {a}, {b})"),
                _ => format!("rt.binary({}, {a}, {b})", op as u32),
            };
            (value, call)
        };
        self.helper(state, dst, value, &call, &[box_a, box_b], &operands);
    }

    /// A comparison as a `bool` expression. Statements it needs come first.
    fn comparison(
        &mut self,
        state: &mut State,
        op: BinaryOp,
        lhs: Operand,
        rhs: Operand,
    ) -> String {
        use BinaryOp as B;
        let sign = match op {
            B::Equal | B::Identical => "==",
            B::NotEqual | B::NotIdentical => "!=",
            B::Less => "<",
            B::LessEqual => "<=",
            B::Greater => ">",
            _ => ">=",
        };
        if let (Some(a), Some(b)) = (self.int(state, lhs), self.int(state, rhs)) {
            return format!("{a} {sign} {b}");
        }
        let (left, right) = (Self::slot_of(state, lhs), Self::slot_of(state, rhs));
        let strict = matches!(op, B::Identical | B::NotIdentical);
        let same = left.rep() == right.rep();
        if (!strict || same && left.rep() == Rep::Float)
            && let (Some(a), Some(b)) = (self.number(state, lhs), self.number(state, rhs))
        {
            return format!("{a} {sign} {b}");
        }
        let flip = if matches!(op, B::NotIdentical | B::NotEqual) {
            "!"
        } else {
            ""
        };
        if strict {
            if !left.mask.intersects(right.mask) {
                return format!("{}", op == B::NotIdentical);
            }
            for (known, other) in [(left, rhs), (right, lhs)] {
                if known.mask == SoundMask::NULL
                    && let Operand::Reg(slot) = other
                {
                    return format!("{flip}{}", self.is_null(state, slot));
                }
            }
            if let (Operand::Reg(a), Operand::Reg(b)) = (lhs, rhs) {
                if same && left.rep() == Rep::Bool {
                    return format!("{} {sign} {}", self.bare(state, a), self.bare(state, b));
                }
                if left.rep() == Rep::Bool || right.rep() == Rep::Bool {
                    let (a, _) = self.boxed(state, lhs);
                    let (b, _) = self.boxed(state, rhs);
                    return format!("{a} {sign} {b}");
                }
            }
        }
        if strict && let Some(text) = self.is_literal(state, lhs, rhs) {
            return format!("{flip}{text}");
        }
        for operand in [lhs, rhs] {
            if let Operand::Reg(slot) = operand {
                self.load_text(state, slot);
            }
        }
        let (a, box_a) = self.boxed(state, lhs);
        let (b, box_b) = self.boxed(state, rhs);
        let temp = self.temp();
        if strict {
            self.line(&format!("let {temp} = identical(rt, {a}, {b});"));
            self.drop_boxes(&[box_a, box_b]);
            return format!("{flip}{temp}");
        }
        let name = match op {
            B::Equal => "equal",
            B::NotEqual => "not_equal",
            B::Less => "less",
            B::LessEqual => "less_equal",
            B::Greater => "greater",
            _ => "greater_equal",
        };
        self.line(&format!("let {temp} = {name}(rt, {a}, {b});"));
        self.drop_boxes(&[box_a, box_b]);
        self.decline_if(state, &format!("{temp} == COMPARE_DECLINED"));
        format!("{temp} != 0")
    }

    /// `$value === 'text'`, whichever side the text is on.
    fn is_literal(&mut self, state: &mut State, lhs: Operand, rhs: Operand) -> Option<String> {
        let (value, literal) = match (lhs, rhs) {
            (Operand::Reg(a), Operand::Reg(b)) if state[b].literal != LOADED => (a, state[b]),
            (Operand::Reg(a), Operand::Reg(b)) if state[a].literal != LOADED => (b, state[a]),
            _ => return None,
        };
        self.load_text(state, value);
        if state[value].rep() != Rep::Boxed {
            return None;
        }
        let word = self.literal_word(literal.literal);
        if state[value].byte {
            let bare = self.bare(state, value);
            return Some(match word.as_str() {
                "0x0" => "false".to_owned(),
                _ => format!("({bare}.0 == {word})"),
            });
        }
        let temp = self.temp();
        let line = format!(
            "let {temp} = is_literal(rt, {}, {}, {});",
            self.bare(state, value),
            literal.literal,
            word
        );
        self.line(&line);
        Some(temp)
    }

    /// The text of a constant as a word, or zero if it does not fit in one.
    pub(super) fn literal_word(&self, constant: u32) -> String {
        let starts = &self.world.layout.constants;
        let unit = starts.partition_point(|&start| start <= constant) - 1;
        let units = &self.world.program.units;
        let word = match units
            .get(unit)
            .and_then(|code| code.unit.constants.get((constant - starts[unit]) as usize))
        {
            Some(phera_bytecode::Constant::String(text)) => {
                abi::Aot2Val::small_str(text).map_or(0, |word| word.0)
            }
            _ => 0,
        };
        format!("{word:#x}")
    }

    fn unary(&mut self, state: &mut State, op: UnaryOp, dst: Reg, src: Reg) {
        let slot = src.index();
        let bare = self.bare(state, slot);
        let ready = match (op, state[slot].rep()) {
            (UnaryOp::Not, _) => {
                let text = self.truthy(state, slot);
                Some((Slot::BOOL, format!("!({text})")))
            }
            (UnaryOp::Plus, Rep::Int) => Some((Slot::INT, bare)),
            (UnaryOp::Plus, Rep::Float) => Some((Slot::FLOAT, bare)),
            (UnaryOp::BitwiseNot, Rep::Int) => Some((Slot::INT, format!("!{bare}"))),
            // PHP multiplies by -1, which keeps zero positive for an integer
            // and gives a float's negative zero.
            (UnaryOp::Negate, Rep::Float) => Some((Slot::FLOAT, format!("{bare} * -1.0"))),
            (UnaryOp::Negate, Rep::Int) => {
                let temp = self.temp();
                self.line(&format!("let Some({temp}) = {bare}.checked_neg() else {{"));
                self.nested_decline(state);
                self.line("};");
                Some((Slot::INT, temp))
            }
            _ => None,
        };
        if let Some((value, text)) = ready {
            return self.put(state, dst, value, &text, &[slot]);
        }
        let (value, boxes) = self.boxed(state, Operand::Reg(slot));
        let call = format!("rt.unary({}, {value})", op as u32);
        let result = match op {
            UnaryOp::BitwiseNot => SoundMask(SoundMask::INT.0 | SoundMask::STRING.0),
            _ => SCALAR_NUMBER,
        };
        self.helper(
            state,
            dst.index(),
            Slot::of(result),
            &call,
            &[boxes],
            &[slot],
        );
    }

    /// An operator, and for a `.` that may have to call `__toString()` the
    /// interpreter where it does.
    fn binary_or_text(&mut self, state: &mut State, op: BinaryOp, dst: Reg, lhs: Reg, rhs: Reg) {
        let operands = (Operand::Reg(lhs.index()), Operand::Reg(rhs.index()));
        let is_object = |reg: Reg| state[reg.index()].may_be(SoundMask::OBJECT);
        if op == BinaryOp::Concat && (is_object(lhs) || is_object(rhs)) {
            let done = self.attempt(state, dst.index(), Slot::STRING, |body, state| {
                body.binary(state, op, dst.index(), operands.0, operands.1);
                Some(())
            });
            if done.is_some() {
                return;
            }
        }
        self.binary(state, op, dst.index(), operands.0, operands.1);
    }

    fn cast(&mut self, state: &mut State, to: CastKind, dst: Reg, src: Reg) {
        let slot = src.index();
        let mask = state[slot].mask;
        let (kind, value) = match to {
            CastKind::Bool => {
                let text = self.truthy(state, slot);
                return self.put(state, dst, Slot::BOOL, &text, &[slot]);
            }
            CastKind::Int => (SoundMask::INT, Slot::INT),
            CastKind::Float => (SoundMask::FLOAT, Slot::FLOAT),
            CastKind::String => (SoundMask::STRING, Slot::STRING),
            CastKind::Array => (SoundMask::ARRAY, Slot::ARRAY),
            CastKind::Object => (SoundMask::OBJECT, Slot::of(SoundMask::OBJECT)),
            CastKind::Void => (SoundMask::NONE, Slot::NULL),
        };
        if mask == kind {
            return self.copy(state, dst.index(), slot);
        }
        if state[slot].rep() == Rep::Bool && matches!(to, CastKind::Int | CastKind::Float) {
            let ty = if to == CastKind::Int { "i64" } else { "f64" };
            let text = format!("{ty}::from({})", self.bare(state, slot));
            return self.put(state, dst, value, &text, &[slot]);
        }
        if to == CastKind::Float && state[slot].rep() == Rep::Int {
            let text = format!("{} as f64", self.bare(state, slot));
            return self.put(state, dst, Slot::FLOAT, &text, &[slot]);
        }
        let (text, boxes) = self.boxed(state, Operand::Reg(slot));
        let call = format!("rt.cast({}, {text})", to as u32);
        self.helper(state, dst.index(), value, &call, &[boxes], &[slot]);
    }

    fn builtin(&mut self, state: &mut State, op: BuiltinUnary, dst: Reg, src: Reg) {
        let slot = src.index();
        if let BuiltinUnary::TypeCheck(kinds) = op {
            let text = self.type_test(state, slot, kinds);
            return self.put(state, dst, Slot::BOOL, &text, &[slot]);
        }
        let known = match (op, state[slot].mask) {
            (BuiltinUnary::Strlen, SoundMask::STRING) => Some("strlen"),
            (BuiltinUnary::Count | BuiltinUnary::Sizeof, SoundMask::ARRAY) => Some("count"),
            _ => None,
        };
        if let Some(name) = known {
            let (text, _) = self.boxed(state, Operand::Reg(slot));
            let temp = self.temp();
            self.line(&format!("let {temp} = rt.{name}({text});"));
            return self.put(state, dst, Slot::INT, &temp, &[slot]);
        }
        let value = match op {
            BuiltinUnary::Strlen
            | BuiltinUnary::Count
            | BuiltinUnary::Sizeof
            | BuiltinUnary::ObjectId => Slot::INT,
            BuiltinUnary::IsResource | BuiltinUnary::Defined => Slot::BOOL,
            BuiltinUnary::GetType | BuiltinUnary::GetClass | BuiltinUnary::StrToLower => {
                Slot::STRING
            }
            BuiltinUnary::TypeCheck(_) => Slot::BOOL,
        };
        let (text, boxes) = self.boxed(state, Operand::Reg(slot));
        let call = format!("rt.builtin_unary({}, {text})", unary_number(op));
        self.helper(state, dst.index(), value, &call, &[boxes], &[slot]);
    }

    /// With how many elements the literal that starts here is written, if
    /// they have keys: `['id' => $id, 'name' => $name]`.
    fn map_entries(&self, index: usize) -> usize {
        let Kind::Op(I::NewArray { dst, .. }) = self.flow.steps[index].kind else {
            return 0;
        };
        let steps = self.flow.steps[index + 1..].iter();
        let mut entries = 0;
        for step in steps.take(MAP_REACH) {
            match step.kind {
                Kind::Op(I::ArraySet { array, .. }) if array == dst => entries += 1,
                Kind::Op(I::ArrayPush { array, .. }) if array == dst => return 0,
                // The array is complete, or another one takes its place.
                Kind::Op(I::NewArray { dst: other, .. }) if other == dst => break,
                Kind::Op(I::Move { src, .. } | I::Return { src }) if src == dst => break,
                _ => {}
            }
        }
        entries
    }

    /// Whether a value has one of the kinds in `kinds`.
    fn type_test(&mut self, state: &mut State, slot: usize, kinds: TypeMask) -> String {
        let mask = state[slot].mask;
        let kinds = SoundMask(kinds.0);
        if kinds.0 & !TypeMask::MIXED.0 == 0 {
            if kinds.contains(mask) {
                return "true".to_owned();
            }
            if !kinds.intersects(mask) {
                return "false".to_owned();
            }
        }
        if let Some(text) = inline_test(&self.bare(state, slot), kinds)
            && state[slot].rep() == Rep::Boxed
        {
            return text;
        }
        let (text, _) = self.boxed(state, Operand::Reg(slot));
        format!("rt.type_mask({text}) & {} != 0", kinds.0)
    }

    pub(super) fn truthy(&mut self, state: &State, slot: usize) -> String {
        let bare = self.bare(state, slot);
        // A PHP 8.5 NaN warning can re-enter PHP. Resume at this very
        // instruction before branching, replacing the result or consuming
        // either operand of xor. Both f64 and boxed words expose is_nan().
        if state[slot].may_be(SoundMask::FLOAT) {
            self.decline_if(state, &format!("{bare}.is_nan()"));
        }
        match state[slot].rep() {
            Rep::Bool => bare,
            Rep::Int => format!("{bare} != 0"),
            Rep::Float => format!("{bare} != 0.0"),
            Rep::Empty => "false".to_owned(),
            Rep::Boxed if state[slot].mask == SoundMask::NULL => "false".to_owned(),
            Rep::Boxed => format!("truthy(rt, {bare})"),
        }
    }

    fn truthy_operand(&mut self, state: &State, operand: Operand) -> String {
        match operand {
            Operand::Int(value) => format!("{}", value != 0),
            Operand::Reg(slot) => {
                let text = self.truthy(state, slot);
                let temp = self.temp();
                self.line(&format!("let {temp} = {text};"));
                temp
            }
        }
    }

    /// Whether a value is null or a variable was never assigned.
    pub(super) fn is_null(&self, state: &State, slot: usize) -> String {
        let absent = SoundMask(SoundMask::NULL.0 | SoundMask::UNDEF.0);
        let value = state[slot];
        if value.rep() == Rep::Empty || absent.contains(value.mask) {
            "true".to_owned()
        } else if !value.may_be(absent) {
            "false".to_owned()
        } else if value.may_be(SoundMask::UNDEF) {
            format!("{}.is_unset()", self.bare(state, slot))
        } else {
            format!("{}.is_null()", self.bare(state, slot))
        }
    }

    pub(super) fn increment(&mut self, state: &mut State, slot: usize, delta: i32) {
        if state[slot].rep() == Rep::Int {
            return self.binary(
                state,
                BinaryOp::Add,
                slot,
                Operand::Reg(slot),
                Operand::Int(delta),
            );
        }
        let (text, boxes) = self.boxed(state, Operand::Reg(slot));
        let call = format!("inc_dec(rt, {text}, {delta})");
        self.helper(
            state,
            slot,
            Slot::of(SCALAR_NUMBER),
            &call,
            &[boxes],
            &[slot],
        );
    }

    // Classes.

    /// `self`, `static` or `parent`, when the symbol is that keyword.
    pub(super) fn class_word(&self, class: SymbolId) -> Option<&'static str> {
        let name = &self.unit.symbols.get(class.index())?.name;
        ["self", "static", "parent"]
            .into_iter()
            .find(|word| name.eq_ignore_ascii_case(word))
    }

    fn instance_of(&mut self, state: &State, slot: usize, class: SymbolId) -> Option<String> {
        if !state[slot].may_be(SoundMask::OBJECT) {
            return Some("false".to_owned());
        }
        let class = self.class_operand(state, class)?;
        let bare = self.bare(state, slot);
        let method = if self
            .f
            .handlers
            .iter()
            .any(|handler| handler.exception.index() == slot)
        {
            "catch_matches"
        } else {
            "instance_of"
        };
        Some(format!("rt.{method}({bare}, {class})"))
    }

    /// A temporary with the boolean a helper answers, unless it declines.
    fn asked(&mut self, state: &State, call: &str, boxes: &[Option<String>]) -> String {
        let temp = self.temp();
        self.line(&format!("let {temp} = {call};"));
        self.drop_boxes(boxes);
        self.decline_if(state, &format!("{temp}.declined()"));
        format!("({temp}.val() == Aot2Val::TRUE)")
    }

    fn instance_of_value(&mut self, state: &mut State, value: Reg, class: Reg) -> String {
        self.defined(state, value.index());
        self.defined(state, class.index());
        let (value, a) = self.boxed(state, Operand::Reg(value.index()));
        let (class, b) = self.boxed(state, Operand::Reg(class.index()));
        self.asked(
            state,
            &format!("rt.instance_of_value({value}, {class})"),
            &[a, b],
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn instance_branch(
        &mut self,
        state: &State,
        index: usize,
        condition: &str,
        when: bool,
        src: Reg,
        class: SymbolId,
        target: Target,
    ) -> Next {
        let Some(jump) = self.flow.step_at(target) else {
            return self.abandon(state);
        };
        let mut inside = state.clone();
        let slot = &mut inside[src.index()];
        let name = &self.unit.symbols[class.index()].name;
        if slot.may_be(SoundMask::OBJECT) {
            slot.mask = SoundMask::OBJECT;
            if let Some(class) = self.world.named_class(name) {
                slot.class = self.world.instance_type(class).class;
            }
        }
        let next = self.flow.steps[index].next;
        let (yes, no) = if when { (jump, next) } else { (next, jump) };
        self.line(&format!("if {condition} {{"));
        self.depth += 1;
        self.goto(&inside, yes);
        self.depth -= 1;
        self.line("}");
        self.goto(state, no);
        Next::Ends
    }

    // Control.

    fn jump(&mut self, state: &State, target: Target) {
        match self.flow.step_at(target) {
            Some(step) => self.goto(state, step),
            None => self.failure = Some(super::SkipReason::Malformed),
        }
    }

    /// Jumps to `target` when `condition` is `when`, else goes on.
    pub(super) fn branch(
        &mut self,
        state: &State,
        index: usize,
        condition: &str,
        when: bool,
        target: Target,
    ) -> Next {
        let known = match condition {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        };
        if let Some(value) = known {
            if value == when {
                self.jump(state, target);
            } else {
                self.goto(state, self.flow.steps[index].next);
            }
            return Next::Ends;
        }
        let test = if when {
            condition.to_owned()
        } else {
            format!("!({condition})")
        };
        self.line(&format!("if {test} {{"));
        self.depth += 1;
        self.jump(state, target);
        self.depth -= 1;
        self.line("}");
        self.goto(state, self.flow.steps[index].next);
        Next::Ends
    }

    /// `function f($step = 3)`: computes the default unless it was passed.
    fn default(&mut self, state: &mut State, index: usize, param: Reg, passed: Target) -> Next {
        let slot = param.index();
        if !state[slot].may_be(SoundMask::UNDEF) {
            self.jump(state, passed);
            return Next::Ends;
        }
        let Some(jump) = self.flow.step_at(passed) else {
            return self.side_exit(state);
        };
        let mut given = state.clone();
        let bare = self.bare(state, slot);
        self.line(&format!("if !{bare}.is_undef() {{"));
        self.depth += 1;
        self.narrow(&mut given, slot, VALUE);
        self.goto(&given, jump);
        self.depth -= 1;
        self.line("}");
        state[slot] = Slot::UNDEF;
        self.goto(state, self.flow.steps[index].next);
        Next::Ends
    }

    fn iterate(
        &mut self,
        state: &mut State,
        index: usize,
        iter: usize,
        key: Option<Reg>,
        value: Reg,
        end: Target,
    ) -> Next {
        if state[iter].mask != SoundMask::RESOURCE {
            return self.side_exit(state);
        }
        let temp = self.temp();
        self.line(&format!("let {temp} = rt.iter_next(r{iter});"));
        self.line(&format!("if {temp}.is_undef() {{"));
        self.depth += 1;
        self.jump(state, end);
        self.depth -= 1;
        self.line("}");
        let local = value.index();
        if state[local].can_destruct() {
            // The iterator has moved on, so the interpreter gets the element
            // and stores it after it ran the old one's destructor.
            let ready = abi::ShadowFrame::RESULT_READY;
            let site = self.site_at(state, self.pc(), 0, ready, 0, &[]);
            let leave = self.break_exit(site, &format!("Aot2Exit::Return({temp})"));
            self.line(&format!("if !release(rt, r{local}) {{ {leave} }}"));
        } else if state[local].holds() {
            self.line(&format!("drop_ref(rt, r{local});"));
        }
        self.set(state, local, Slot::VALUE, &temp);
        if let Some(key) = key {
            let kinds = SoundMask(SoundMask::INT.0 | SoundMask::STRING.0);
            // The iterator has moved on, so there is no way back. A host runs
            // compiled code only while no object has a destructor.
            self.release_after(state, key.index());
            self.set(
                state,
                key.index(),
                Slot::of(kinds),
                &format!("rt.iter_key(r{iter})"),
            );
        }
        self.goto(state, self.flow.steps[index].next);
        Next::Ends
    }

    fn throw(&mut self, state: &mut State, source: Reg) -> Next {
        self.defined(state, source.index());
        let slot = source.index();
        if !state[slot].may_be(SoundMask::OBJECT) || self.mode == Mode::Leaf {
            return self.side_exit(state);
        }
        let bare = self.bare(state, slot);
        self.decline_if(state, &format!("!rt.throw({bare})"));
        self.slow_calls = true;
        match self.handler(self.pc()) {
            Some(block) => self.goto_landing(state, block),
            None => {
                let pc = self.pc();
                let site = self.site_at(state, pc, 0, self.handled(pc), 0, &[]);
                let text = self.break_exit(site, "Aot2Exit::Exception");
                self.line(&text);
            }
        }
        Next::Ends
    }

    pub(super) fn goto_landing(&mut self, state: &State, block: usize) {
        let handler = block - self.flow.starts.len();
        self.throwers[handler] = self.throwers[handler].min(self.pc());
        self.goto_block(state, block, None);
    }

    /// The text of a test whether `value`, a box, has a type from the
    /// signature of `target`. `called` is the class operand of `static`.
    pub(super) fn declared_test(
        &self,
        target: FunctionRef,
        id: TypeId,
        called: Option<String>,
        value: &str,
    ) -> Option<String> {
        let home = self.world.source(target).unit.0 as usize;
        let unit = self.world.program.units[home].unit;
        let ty = unit.types.get(id.index())?;
        let names = || {
            ty.classes
                .iter()
                .filter_map(|name| unit.names.get(name.index()))
        };
        let is_relative = |name: &String| matches!(name.as_str(), "self" | "parent" | "static");
        if !names().any(is_relative) {
            let kinds = SoundMask(ty.mask.0);
            return Some(
                match inline_test(value, kinds).filter(|_| ty.classes.is_empty()) {
                    Some(test) => test,
                    None => {
                        let id = self.world.layout.types[home] + id.0;
                        format!("rt.type_matches({value}, {id})")
                    }
                },
            );
        }
        // The runtime's type table has no class to read these names in.
        if ty.intersection {
            return None;
        }
        let scope = self.world.owner(target).map(|(class, _)| class);
        let mut tests = Vec::new();
        if ty.mask != TypeMask::default() {
            tests.push(inline_test(value, SoundMask(ty.mask.0))?);
        }
        for name in names() {
            let class = if name == "static" {
                called.clone()?
            } else {
                format!("DENSE_CLASS | {}", self.world.type_class(name, scope)?.0)
            };
            tests.push(format!("rt.instance_of({value}, {class})"));
        }
        Some(format!("({})", tests.join(" || ")))
    }

    /// `CheckReturn`: the pending return must satisfy the declared return type
    /// as it is, an integer widening to a declared float. A coercion, a warning
    /// or a `TypeError` is the interpreter's, so the body leaves before any
    /// effect when the value does not already pass.
    fn check_return(&mut self, state: &mut State, slot: usize) -> bool {
        match self.f.return_type {
            _ if state[slot].rep() == Rep::Empty => false,
            Some(id) => self.check_declared(state, slot, id),
            // Nothing declared: there is nothing to validate.
            None => true,
        }
    }

    /// The same for any type this function's file declares.
    fn check_declared(&mut self, state: &mut State, slot: usize, id: TypeId) -> bool {
        let value = state[slot];
        let Some(ty) = self.unit.types.get(id.index()) else {
            return false;
        };
        // An integer is a valid float in both typing modes, and the check
        // itself replaces it, as the interpreter does.
        if value.rep() == Rep::Int
            && ty.mask.intersects(TypeMask::FLOAT)
            && !ty.mask.intersects(TypeMask::INT)
        {
            let bare = self.bare(state, slot);
            let text = format!("({bare} as f64)");
            self.set(state, slot, Slot::FLOAT, &text);
            return true;
        }
        if self
            .world
            .admits(self.unit, Some(id), self.scope, value.ty())
        {
            return true;
        }
        let says_static = ty.classes.iter().any(|name| {
            self.unit
                .names
                .get(name.index())
                .is_some_and(|name| name == "static")
        });
        // Whether the test can be built never depends on the value's text,
        // so a placeholder asks before a box or a class operand is emitted:
        // either would outlive the leave a `false` return makes.
        if says_static && self.scope.is_none() {
            return false;
        }
        let placeholder = if says_static {
            Some("DENSE_CLASS | 0".to_owned())
        } else {
            None
        };
        if self
            .declared_test(self.target, id, placeholder, "Aot2Val::UNDEF")
            .is_none()
        {
            return false;
        }
        let called = if says_static {
            self.called_class(state)
        } else {
            None
        };
        let (boxed, made) = self.boxed(state, Operand::Reg(slot));
        let Some(test) = self.declared_test(self.target, id, called, &boxed) else {
            // The placeholder above already answered this.
            self.drop_boxes(&[made]);
            return false;
        };
        let temp = self.temp();
        self.line(&format!("let {temp} = {test};"));
        self.drop_boxes(&[made]);
        self.decline_if(state, &format!("!{temp}"));
        true
    }

    fn give_back(&mut self, state: &mut State, src: Reg) -> Next {
        self.defined(state, src.index());
        let slot = src.index();
        let mut value = state[slot];
        if value.rep() == Rep::Empty {
            return self.side_exit(state);
        }
        let declared = self.f.return_type;
        let bound = self.world.declared_in(self.target, declared);
        let mut text = self.bare(state, slot);
        if value.rep() == Rep::Int && bound.mask == SoundMask::FLOAT {
            // An integer is a valid float in both typing modes.
            value = Slot::FLOAT;
            text = format!("({text} as f64)");
        } else if !self
            .world
            .admits(self.unit, declared, self.scope, value.ty())
        {
            let Some(id) = declared else {
                return self.side_exit(state);
            };
            let names = &self.unit.types[id.index()].classes;
            let says_static = names.iter().any(|name| {
                self.unit
                    .names
                    .get(name.index())
                    .is_some_and(|name| name == "static")
            });
            let called = if says_static {
                self.called_class(state)
            } else {
                None
            };
            // Not an `Int`: a declared type admits that or never matches it.
            let boxed = self.boxed(state, Operand::Reg(slot)).0;
            let Some(test) = self.declared_test(self.target, id, called, &boxed) else {
                return self.side_exit(state);
            };
            self.decline_if(state, &format!("!{test}"));
            if bound.mask.intersects(value.mask) {
                let mask = SoundMask(bound.mask.0 & VALUE.0);
                self.narrow(state, slot, mask);
                value = state[slot];
                text = self.bare(state, slot);
            }
        }
        if self.mode == Mode::Leaf {
            return self.give_back_leaf(state, slot, value, &text);
        }
        let others = (0..state.len()).any(|other| other != slot && state[other].holds());
        if !others && value.rep() == Rep::Int {
            self.line(&format!("return return_int(rt, {text});"));
            return Next::Ends;
        }
        let boxed = match value.rep() {
            Rep::Int => format!("box_int(rt, {text})"),
            Rep::Bool => format!("Aot2Val::bool({text})"),
            Rep::Float => format!("Aot2Val::float({text})"),
            _ => text,
        };
        if others {
            let moved = [slot];
            let moved: &[usize] = if state[slot].holds() { &moved } else { &[] };
            let site = self.site_at(state, self.pc(), 0, 0, 0, moved);
            let exit = self.temp();
            self.line(&format!("let {exit} = Aot2Exit::Return({boxed});"));
            self.leave_at(state, site, Some(slot), &exit);
        } else {
            self.line(&format!("return Aot2Exit::Return({boxed});"));
        }
        Next::Ends
    }

    /// Returns with the registers but `result` still held. A few are given up
    /// here; for more it is one call, unless none turns out to be counted.
    fn leave_at(&mut self, state: &State, site: usize, result: Option<usize>, exit: &str) {
        const FEW: usize = 3;
        let others = (0..state.len()).filter(|&slot| Some(slot) != result);
        let held: Vec<usize> = others.filter(|&slot| state[slot].holds()).collect();
        if held.len() <= FEW {
            for slot in held {
                let leave = self.break_exit(site, exit);
                self.line(&format!("if !release(rt, r{slot}) {{ {leave} }}"));
                self.line(&format!("r{slot} = Aot2Val::UNDEF;"));
            }
            self.line(&format!("return {exit};"));
            return;
        }
        // Short, interned and pinned strings and the shared empty array
        // need no release. Only an object or resource always has a cell.
        let always = SoundMask::OBJECT.0 | SoundMask::RESOURCE.0 | super::cells::SHARED.0;
        let certain = held.iter().any(|&slot| state[slot].mask.0 & !always == 0);
        if held.len() == FEW + 1 && !certain {
            let counted: Vec<_> = held.iter().map(|slot| format!("r{slot}.is_rc()")).collect();
            self.line(&format!(
                "if !({}) {{ return {exit}; }}",
                counted.join(" || ")
            ));
        }
        let text = self.break_exit(site, exit);
        self.line(&text);
    }

    /// Answers in the representation the function's result always has, so
    /// that the caller gets a bare number without a round trip.
    fn give_back_leaf(&mut self, state: &State, slot: usize, value: Slot, text: &str) -> Next {
        let wanted = super::result_of(self.world, self.f, self.target);
        let text = if wanted.rep() == value.rep() {
            if value.rep() == Rep::Boxed && !value.owned && value.counted {
                format!("own(rt, {text})")
            } else {
                text.to_owned()
            }
        } else if wanted.rep() == Rep::Boxed {
            match value.rep() {
                Rep::Float => format!("Aot2Val::float({text})"),
                _ => self.owned_copy(state, slot),
            }
        } else {
            // A body whose result is wider than what its callers may assume.
            return self.abandon(state);
        };
        let temp = self.temp();
        self.line(&format!("let {temp} = {text};"));
        for (other, value) in state.iter().enumerate() {
            if other != slot && value.holds() {
                self.line(&format!("let _ = release(rt, r{other});"));
            }
        }
        self.line(&format!("return Some({temp});"));
        Next::Ends
    }

    fn give_back_null(&mut self, state: &mut State) -> Next {
        // Falling off the end of a function that declares a type is an error.
        let plain = self.f.return_type.is_none_or(|id| {
            self.unit
                .types
                .get(id.index())
                .is_some_and(|ty| ty.mask == TypeMask::VOID)
        });
        if !plain {
            return self.side_exit(state);
        }
        if self.mode == Mode::Leaf {
            let wanted = super::result_of(self.world, self.f, self.target);
            if wanted.rep() != Rep::Boxed {
                return self.side_exit(state);
            }
            self.line("return Some(Aot2Val::NULL);");
        } else if state.iter().any(|slot| slot.holds()) {
            let site = self.site(state);
            self.leave_at(state, site, None, "Aot2Exit::Return(Aot2Val::NULL)");
        } else {
            self.line("return Aot2Exit::Return(Aot2Val::NULL);");
        }
        Next::Ends
    }
}

fn op_of(body: &Body<'_>, index: usize) -> I {
    match body.flow.steps[index].kind {
        Kind::Op(op) => op,
        _ => I::Nop,
    }
}

pub(super) fn delta(mode: IncDec) -> i32 {
    match mode {
        IncDec::PreIncrement | IncDec::PostIncrement => 1,
        IncDec::PreDecrement | IncDec::PostDecrement => -1,
    }
}

fn is_comparison(op: BinaryOp) -> bool {
    use BinaryOp as B;
    matches!(
        op,
        B::Equal
            | B::NotEqual
            | B::Identical
            | B::NotIdentical
            | B::Less
            | B::LessEqual
            | B::Greater
            | B::GreaterEqual
    )
}

/// A test of a boxed value's tag alone, for the kinds that have one. For an
/// integer it only finds the ones of 48 bits, which is enough where the other
/// answer is to leave.
pub(super) fn inline_test(value: &str, kinds: SoundMask) -> Option<String> {
    Some(match kinds {
        SoundMask::NULL => format!("{value}.is_null()"),
        SoundMask::BOOL => format!("{value}.is_bool()"),
        SoundMask::FLOAT => format!("{value}.is_float()"),
        SoundMask::STRING => format!("{value}.is_string()"),
        SoundMask::ARRAY => format!("{value}.is_array()"),
        SoundMask::OBJECT => format!("{value}.is_object()"),
        SoundMask::INT => format!("{value}.is_int48()"),
        _ => return None,
    })
}

/// The numbers `WordOp` gives these operations.
fn unary_number(op: BuiltinUnary) -> u32 {
    match op {
        BuiltinUnary::Strlen => 0,
        BuiltinUnary::Count => 1,
        BuiltinUnary::Sizeof => 2,
        BuiltinUnary::IsResource => 3,
        BuiltinUnary::GetType => 4,
        BuiltinUnary::GetClass => 5,
        BuiltinUnary::Defined => 6,
        BuiltinUnary::ObjectId => 7,
        BuiltinUnary::StrToLower => 8,
        BuiltinUnary::TypeCheck(mask) => 9 + u32::from(mask.0),
    }
}

/// Whether a call's result is thrown away.
pub(super) fn discarded(result: CallResult) -> bool {
    result == CallResult::Discarded
}

/// The mode number helpers take.
pub(super) fn mode_number(mode: FetchMode) -> u32 {
    mode as u32
}

/// Whether a missing element or property reads as null without a warning.
pub(super) fn is_quiet(mode: FetchMode) -> bool {
    matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty)
}

/// A type only as far as the class goes, for an object fetched from a slot.
pub(super) fn slot_value(ty: SoundType) -> Slot {
    let mask = SoundMask(ty.mask.0 & VALUE.0);
    if mask == SoundMask::NONE {
        return Slot::VALUE;
    }
    Slot::typed(SoundType {
        mask,
        class: if mask.intersects(DESTRUCTIBLE) {
            ty.class
        } else {
            ClassBound::Any
        },
    })
}
