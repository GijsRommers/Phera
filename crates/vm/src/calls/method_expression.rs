//! Evaluate a resolved method only if all checks can precede its effects.
//! A decline leaves the receiver and arguments in place for
//! normal frame entry, including coercions, diagnostics and exception traces.

mod property_argument;
mod returned_list;

use super::execution_loop::Machine;
use super::fast_class_constants::ConstantReader;
use super::method_steps::MethodStep;
use crate::classes::Class;
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};
use crate::unit_caches::{
    ForwardedMethod, IntegerMethod, IntegerWrite, MethodExpression as Expr, SiteOutcome, SiteRecord,
};
use phera_bytecode::{
    BinaryOp, FetchMode, Instruction as I, MethodSite, PathBase, SiteArgument, Step, TypeMask,
};
use phera_value::Shared;
use phera_value::{Object, SlotRead, Value};

const SLOTS: usize = 8;
// Each default pair covers one parameter. Both endpoints fit in four bits.
const _: () = assert!(SLOTS < 16);

pub(super) fn readable_property(
    table: &CodeTable,
    classes: &crate::classes::ClassTable,
    function: FunctionIndex,
    class: &Class,
    id: phera_bytecode::PathId,
) -> Option<crate::classes::property_table::PackedProp> {
    // Resolve property slots in the method's own scope. Hooks, dynamic
    // access and inaccessible or missing properties require a real frame.
    let scope = table.facts(function).class();
    let body = table.function(function);

    let props = class.property_table();
    let path = body.paths.get(id.index())?;
    let (PathBase::This { .. }, [Step::Property(name)]) = (path.base, path.steps.as_slice()) else {
        return None;
    };
    let prop = props.resolve(table.unit_prop_key(function, *name), scope)?;
    if !prop.visible_to(scope, classes) || !prop.is_plain_readable() {
        return None;
    }
    Some(prop)
}

fn property_slot(
    table: &CodeTable,
    classes: &crate::classes::ClassTable,
    function: FunctionIndex,
    class: &Class,
    id: phera_bytecode::PathId,
) -> Option<u16> {
    u16::try_from(readable_property(table, classes, function, class, id)?.slot()).ok()
}

pub(super) fn plain_signature(table: &CodeTable, function: FunctionIndex) -> bool {
    let facts = table.facts(function);
    let body = table.function(function);
    facts.shape == FunctionShape::Plain
        && !body.returns_reference
        && !body.is_generator
        && body.captures == 0
        && body.handlers.is_empty()
        && facts.takes_values_only()
}

/// A lowered builtin reads its only parameter without any sends or coercion.
/// A namespace guard or a default initializer needs the ordinary PHP frame.
fn unary_method(code: &CodeTable, function: FunctionIndex) -> Option<phera_bytecode::BuiltinUnary> {
    let facts = code.facts(function);
    let [
        I::BuiltinUnary { op, dst, src },
        I::Return { src: result },
        I::ReturnNull,
    ] = facts.instructions.as_ref()
    else {
        return None;
    };
    (dst == result && src.index() == 0 && facts.parameters == 1 && facts.required == 1)
        .then_some(*op)
}

fn input_mask(code: &CodeTable, function: FunctionIndex) -> Option<TypeMask> {
    if code.facts(function).is_typed(0) {
        code.parameter_masks(function).first().copied()
    } else {
        Some(TypeMask::MIXED)
    }
}

// An implicit null is only valid for a void or untyped method. Both
// the wrapper and the writing method must accept the argument as an int.
fn write_signature(code: &CodeTable, function: FunctionIndex) -> bool {
    let facts = code.facts(function);
    facts.parameters == 1
        && facts.required == 1
        && facts.return_mask.is_none_or(|mask| mask == TypeMask::VOID)
        && input_mask(code, function).is_some_and(|mask| mask.intersects(TypeMask::INT))
}

fn integer_write(
    table: &CodeTable,
    classes: &crate::classes::ClassTable,
    function: FunctionIndex,
    class: &Class,
) -> Option<IntegerWrite> {
    let facts = table.facts(function);
    if !write_signature(table, function) {
        return None;
    }
    let (path_id, op) = match facts.instructions.as_ref() {
        [
            I::AssignOpPath { op, path, src, .. },
            I::Clear { .. } | I::ClearSet { .. },
            I::ReturnNull,
        ] if src.index() == 0
            && matches!(op, BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply) =>
        {
            (*path, Some(*op))
        }
        [
            I::AssignPathFromLocal { path, src, .. },
            I::ClearSet { .. },
            I::ReturnNull,
        ] if src.index() == 0 => (*path, None),
        _ => return None,
    };
    let prop = readable_property(table, classes, function, class, path_id)?;
    if !prop.is_plain_writable() || !prop.allows_int() {
        return None;
    }
    Some(IntegerWrite {
        slot: u8::try_from(prop.slot()).ok()?,
        op,
    })
}

impl Expr {
    /// Called only for a visible, non-static PHP method with a plain signature.
    pub(crate) fn resolve(
        table: &CodeTable,
        classes: &crate::classes::ClassTable,
        function: FunctionIndex,
        site: &MethodSite,
        class: &Class,
    ) -> Option<Expr> {
        if let Some(step) = MethodStep::of(table, classes, function, site, class) {
            return Some(if step.takes_integers(table, function) {
                if step.is_of_property() {
                    Expr::PropertyStep(step)
                } else {
                    Expr::IntegerStep(step)
                }
            } else {
                Expr::Step(step)
            });
        }
        Self::resolve_shape(table, classes, function, site, class)
    }

    #[cold]
    #[inline(never)]
    fn resolve_shape(
        table: &CodeTable,
        classes: &crate::classes::ClassTable,
        function: FunctionIndex,
        site: &MethodSite,
        class: &Class,
    ) -> Option<Expr> {
        let facts = table.facts(function);
        let code = facts.instructions.as_ref();
        if site.arguments == 0
            && facts.parameters == 0
            && matches!(code.first(), Some(I::NewArray { .. }))
        {
            return returned_list::resolve(table, classes, function, class);
        }
        if site.arguments == 0
            && facts.parameters == 0
            && let Some(expr) = property_argument::resolve(table, classes, function, class)
        {
            return Some(expr);
        }
        if matches!(code.first(), Some(I::BuiltinUnary { .. }))
            && site.arguments == 1
            && plain_signature(table, function)
        {
            return Some(Expr::Unary {
                op: unary_method(table, function)?,
                input: input_mask(table, function)?,
            });
        }
        if let I::CallMethod {
            site: id,
            dst,
            result,
        } = *code.first()?
        {
            // Only the quick site's successful edge executes. Its slow send
            // sequence remains available if either call needs a PHP frame.
            let body = table.function(function);
            let inner = body.method_sites.get(id.index())?;
            // A wrapper that discards the result can only use the write
            // plan below. A wrapper that returns it needs both return checks.
            let discarded = matches!(result, phera_bytecode::CallResult::Discarded);
            let tail = code.get(inner.after.index()..)?;
            let tail_matches = if discarded {
                matches!(tail, [I::Clear { reg }, I::ReturnNull] if *reg == dst)
            } else {
                matches!(tail, [I::Return { src }, I::ReturnNull] if *src == dst)
            };
            if !inner.this
                || facts.parameters != site.arguments
                || facts.required != facts.parameters
                || inner.arguments != site.arguments
                || !tail_matches
                || !body
                    .site_arguments
                    .get(inner.argument_range())?
                    .iter()
                    .enumerate()
                    .all(|(i, a)| matches!(a, SiteArgument::Local(r) if r.index() == i))
            {
                return None;
            }
            if !plain_signature(table, function) {
                return None;
            }
            let target = Machine::named_method_on(table, classes, function, inner.method, class)?;
            // Resolve just one hop. Recursion and longer chains need a frame.
            let callee = table.facts(target);
            if !plain_signature(table, target) {
                return None;
            }
            if discarded {
                if inner.arguments != 1 || !write_signature(table, function) {
                    return None;
                }
                let write = integer_write(table, classes, target, class)?;
                return Some(Expr::Forward {
                    target,
                    plan: ForwardedMethod::Write(write),
                });
            }
            let plan = match callee.instructions.as_ref() {
                [
                    I::FetchProp {
                        dst,
                        path,
                        mode: FetchMode::Read,
                        is_this: true,
                        ..
                    },
                    I::Return { src },
                    I::ReturnNull,
                ] if src == dst && inner.arguments == 0 && callee.parameters == 0 => {
                    ForwardedMethod::Property(
                        u8::try_from(property_slot(table, classes, target, class, *path)?).ok()?,
                    )
                }
                _ if inner.arguments == 1 && unary_method(table, target).is_some() => {
                    ForwardedMethod::Builtin
                }
                _ => {
                    IntegerMethod::signature(table, function, site.arguments)?;
                    ForwardedMethod::Integers(IntegerMethod::resolve(
                        table,
                        target,
                        inner.arguments,
                    )?)
                }
            };
            return Some(Expr::Forward { target, plan });
        }
        if !matches!(
            code.first()?,
            I::FetchProp { .. }
                | I::FetchClassName { .. }
                | I::ReceiveDefault { .. }
                | I::Binary { .. }
                | I::BinaryInt { .. }
        ) {
            return None;
        }
        if facts.parameters != 0 || site.arguments != 0 {
            return IntegerMethod::resolve(table, function, site.arguments).map(Expr::Integers);
        }

        if !plain_signature(table, function) {
            return None;
        }
        let slot = |id| property_slot(table, classes, function, class, id);
        match code {
            [
                I::FetchClassName { dst: target, class },
                I::FetchClassConstant {
                    dst,
                    class: source,
                    name,
                },
                I::Return { src },
                I::ReturnNull,
            ] if target == source && dst == src => {
                let unit = table.unit(function);
                if unit.symbols.get(class.index())?.written != "static"
                    || unit.names.get(name.index())?.eq_ignore_ascii_case("class")
                {
                    return None;
                }
                Some(Expr::Constant(table.unit_prop_key(function, *name)))
            }
            // Only the empty arm is a leaf. Even one element needs a frame.
            [
                I::FetchProp {
                    dst,
                    path,
                    mode: FetchMode::Read,
                    is_this: true,
                    ..
                },
                I::IterStart { iter, src, .. },
                I::IterNext {
                    iter: next, end, ..
                }
                | I::IterNextKeyed {
                    iter: next, end, ..
                },
                ..,
            ] if dst == src
                && iter == next
                && end.index() > 2
                && facts
                    .return_mask
                    .is_none_or(|m| m.intersects(TypeMask::VOID))
                && matches!(code.get(end.index()..)?,
                    [I::IterEnd {iter:stop},I::Clear {reg},I::ReturnNull] if iter==stop && reg==src) =>
            {
                Some(Expr::EmptyIteration(slot(*path)?))
            }
            _ => None,
        }
    }
}

impl Expr {
    /// The answer of a method that reads its receiver, one argument or an
    /// evaluated constant, and has no other effect. Both interpreter tiers ask
    /// it. `None` for the other expressions, and when the call needs a frame.
    #[inline]
    pub(crate) fn read<'v>(
        self,
        code: &CodeTable,
        constants: ConstantReader<'_>,
        function: FunctionIndex,
        object: &Object,
        argument: impl FnOnce() -> Option<&'v Value>,
    ) -> Option<Value> {
        let facts = code.facts(function);
        let value = match self {
            Self::List(sources) => {
                return returned_list::read(object, &code.cache(function).constants, sources);
            }
            Self::EmptyIteration(slot) => {
                return object.with_properties(|properties| {
                    let Value::Array(array) =
                        properties.slot_entry_fast(usize::from(slot))?.as_ref()?
                    else {
                        return None;
                    };
                    array.is_empty().then_some(Value::Null)
                })?;
            }
            Self::Constant(key) => {
                let called = constants.classes.borrow_for_object(object)?;
                constants.read(facts.class(), called, key)?
            }
            Self::Unary { op, input } => unary_value(op, input, argument()?)?,
            _ => return None,
        };
        facts
            .return_mask
            .is_none_or(|mask| super::fast_calls::return_fits(mask, &value))
            .then_some(value)
    }
}

/// What a builtin of one parameter answers for a value `input` takes as it is.
#[inline]
fn unary_value(
    op: phera_bytecode::BuiltinUnary,
    input: TypeMask,
    argument: &Value,
) -> Option<Value> {
    if argument.is_reference() || !input.intersects(crate::types::own_type(argument)) {
        return None;
    }
    crate::builtin_calls::builtin_value(op, argument)
}

impl Machine<'_> {
    #[inline(never)]
    pub(super) fn method_expression(
        &self,
        object: &Shared<Object>,
        function: FunctionIndex,
        expression: Expr,
        base: usize,
        site: &MethodSite,
        arguments: &[SiteArgument],
    ) -> Option<Value> {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        match expression {
            Expr::IntegerStep(step) | Expr::PropertyStep(step) => {
                let lent = arguments.get(site.argument_range())?;
                return self.integer_step(object, function, step, base, lent);
            }
            Expr::Step(step) => {
                let lent = arguments.get(site.argument_range())?;
                return self.method_step(object, function, step, base, lent);
            }
            _ => {}
        }
        let argument = || {
            let register = arguments.get(site.argument_range())?.first()?.register();
            self.registers.stored_at(base + register.index())?.as_ref()
        };
        match expression {
            Expr::List(_) | Expr::Constant(_) | Expr::EmptyIteration(_) | Expr::Unary { .. } => {
                let constants = ConstantReader {
                    classes: self.classes,
                    states: self.class_states,
                    cases: self.enum_cases,
                };
                expression.read(self.code, constants, function, object, argument)
            }
            Expr::Step(_) | Expr::IntegerStep(_) | Expr::PropertyStep(_) => None,
            Expr::Integers(plan) => {
                self.integer_expression(function, plan, base, arguments.get(site.argument_range())?)
            }
            Expr::Forward { target, plan } => {
                let value = match plan {
                    ForwardedMethod::Apply(slot) => {
                        let value = self.apply_to_property(object, function, target, slot)?;
                        self.code.record_hot_if_enabled(target);
                        return Some(value);
                    }
                    ForwardedMethod::Write(write) => {
                        // Both methods return null. No check may decline after the store.
                        let result = self.write_integer(object, write, base, site, arguments)?;
                        self.code.record_hot_if_enabled(target);
                        return Some(result);
                    }
                    ForwardedMethod::Integers(plan) => self.integer_expression(
                        target,
                        plan,
                        base,
                        arguments.get(site.argument_range())?,
                    )?,
                    ForwardedMethod::Property(slot) => {
                        match object.read_slot_fast(usize::from(slot)) {
                            SlotRead::Int(n) => Value::Int(n),
                            SlotRead::Float(f) => Value::Float(f),
                            SlotRead::Value(v) => v,
                            _ => return None,
                        }
                    }
                    ForwardedMethod::Builtin => {
                        let I::BuiltinUnary { op, .. } = self.code.instructions(target).first()?
                        else {
                            return None;
                        };
                        // Both calls must accept this exact value without conversion.
                        let outer = input_mask(self.code, function)?;
                        let inner = input_mask(self.code, target)?;
                        unary_value(*op, TypeMask(outer.0 & inner.0), argument()?)?
                    }
                };
                if !matches!(plan, ForwardedMethod::Integers(_)) {
                    // Both declared returns must accept the result without coercion.
                    for method in [target, function] {
                        if self
                            .code
                            .facts(method)
                            .return_mask
                            .is_some_and(|m| !super::fast_calls::return_fits(m, &value))
                        {
                            return None;
                        }
                    }
                }
                self.code.record_hot_if_enabled(target);
                Some(value)
            }
        }
    }

    fn write_integer(
        &self,
        object: &Object,
        write: IntegerWrite,
        base: usize,
        site: &MethodSite,
        arguments: &[SiteArgument],
    ) -> Option<Value> {
        let arg = arguments.get(site.argument_range())?.first()?.register();
        let Some(Value::Int(input)) = self.registers.stored_at(base + arg.index())? else {
            return None;
        };
        let slot = usize::from(write.slot);
        let next = match write.op {
            None => *input,
            Some(BinaryOp::Add) => {
                object.inc_dec_slot_int_fast(slot, *input, false)?;
                return Some(Value::Null);
            }
            Some(op) => {
                crate::fast::integer_arithmetic(op, object.read_slot_int_fast(slot)?, *input)?
            }
        };
        object
            .write_slot_int_fast(slot, next, false)
            .then_some(Value::Null)
    }

    #[inline(always)]
    fn integer_expression(
        &self,
        function: FunctionIndex,
        plan: IntegerMethod,
        base: usize,
        args: &[SiteArgument],
    ) -> Option<Value> {
        plan.evaluate(self.code.instructions(function), args, |r| {
            let Some(Value::Int(v)) = self.registers.stored_at(base + r)? else {
                return None;
            };
            Some(*v)
        })
        .map(Value::Int)
    }
}

impl IntegerMethod {
    #[cold]
    fn signature(code: &CodeTable, function: FunctionIndex, count: u16) -> Option<()> {
        let facts = code.facts(function);
        let n = usize::from(facts.parameters);
        if count < facts.required
            || count > facts.parameters
            || n == 0
            || usize::from(facts.registers) > SLOTS
            || n > SLOTS
            || facts
                .return_mask
                .is_some_and(|m| !m.intersects(TypeMask::INT))
            || code
                .parameter_masks(function)
                .get(..n)?
                .iter()
                .any(|m| !m.intersects(TypeMask::INT))
        {
            return None;
        }
        Some(())
    }

    /// Check the operand flow once at resolution. No instruction in the
    /// arithmetic slice can observe an uninitialized local or leave the slice.
    #[cold]
    pub(crate) fn resolve(code: &CodeTable, function: FunctionIndex, count: u16) -> Option<Self> {
        if !plain_signature(code, function) {
            return None;
        }
        Self::signature(code, function, count)?;
        let facts = code.facts(function);
        let n = usize::from(facts.parameters);
        let [body @ .., I::Return { src }, I::ReturnNull] = facts.instructions.as_ref() else {
            return None;
        };
        let required = usize::from(facts.required);
        let defaults = 2 * (n - required);
        let (prefix, ops) = body.split_at_checked(defaults)?;
        if ops.is_empty() || ops.len() > SLOTS {
            return None;
        }
        for (i, pair) in prefix.as_chunks::<2>().0.iter().enumerate() {
            let [I::ReceiveDefault { param, passed }, I::LoadInt { dst, .. }] = pair else {
                return None;
            };
            if param != dst || param.index() != required + i || passed.index() != 2 * (i + 1) {
                return None;
            }
        }
        let mut defined = (1u16 << n) - 1;
        for instr in ops {
            let (op, dst, lhs) = match *instr {
                I::Binary { op, dst, lhs, rhs }
                    if rhs.index() < SLOTS && defined & (1 << rhs.index()) != 0 =>
                {
                    (op, dst, lhs)
                }
                I::BinaryInt { op, dst, lhs, .. } => (op, dst, lhs),
                _ => return None,
            };
            if dst.index() >= SLOTS
                || lhs.index() >= SLOTS
                || defined & (1 << lhs.index()) == 0
                || !matches!(
                    op,
                    BinaryOp::Add
                        | BinaryOp::Subtract
                        | BinaryOp::Multiply
                        | BinaryOp::Modulo
                        | BinaryOp::BitwiseAnd
                        | BinaryOp::BitwiseOr
                        | BinaryOp::BitwiseXor
                        | BinaryOp::ShiftLeft
                        | BinaryOp::ShiftRight
                )
            {
                return None;
            }
            defined |= 1 << dst.index();
        }
        if src.index() >= SLOTS || defined & (1 << src.index()) == 0 {
            return None;
        }
        let bounds = (((n - required) << 4) | (usize::from(count) - required)) as u8;
        // A chain uses every parameter exactly once. Prove that the
        // accumulator never replaces a parameter we still have to read.
        // This lets both tiers evaluate mixed operators in PHP order.
        if ops.len() + 1 == n
            && let I::Binary { op, lhs, .. } = ops[0]
            && lhs.index() < n
        {
            let mut accumulator = lhs;
            let mut remaining = ((1u16 << n) - 1) & !(1 << lhs.index());
            let mut ordered = lhs.index() == 0;
            for (i, instruction) in ops.iter().enumerate() {
                let I::Binary {
                    op: next,
                    dst,
                    lhs,
                    rhs,
                } = *instruction
                else {
                    break;
                };
                if lhs != accumulator || remaining & (1 << rhs.index()) == 0 {
                    break;
                }
                remaining &= !(1 << rhs.index());
                if remaining & (1 << dst.index()) != 0 {
                    break;
                }
                ordered &= next == op && rhs.index() == i + 1;
                accumulator = dst;
            }
            if remaining == 0 && accumulator == *src {
                if ordered && usize::from(count) == n {
                    return Some(Self::Fold(op));
                }
                if ordered && defaults == 2 {
                    return Some(Self::FoldDefault(op));
                }
                return Some(Self::Chain(bounds));
            }
        }
        Some(Self::Registers(bounds))
    }

    /// Check every input before committing any result. Overflow, a bad
    /// divisor or an invalid shift replays both methods with real frames.
    #[inline(always)]
    pub(crate) fn evaluate(
        self,
        code: &[I],
        args: &[SiteArgument],
        mut read: impl FnMut(usize) -> Option<i64>,
    ) -> Option<i64> {
        let op = match self {
            Self::Fold(op) | Self::FoldDefault(op) => op,
            Self::Chain(bounds) => return Self::evaluate_chain(bounds, code, args, read),
            Self::Registers(defaults) => {
                return Self::evaluate_registers(defaults, code, args, read);
            }
        };
        let (first, rest) = args.split_first()?;
        let mut value = read(first.register().index())?;
        for argument in rest {
            value = crate::fast::integer_arithmetic(op, value, read(argument.register().index())?)?;
        }
        if let Self::FoldDefault(_) = self {
            let I::LoadInt { value: default, .. } = code[1] else {
                return None;
            };
            value = crate::fast::integer_arithmetic(op, value, i64::from(default))?;
        }
        Some(value)
    }

    #[inline(always)]
    fn evaluate_chain(
        bounds: u8,
        code: &[I],
        args: &[SiteArgument],
        mut read: impl FnMut(usize) -> Option<i64>,
    ) -> Option<i64> {
        let start = 2 * usize::from(bounds >> 4);
        let mut input = |index: usize| {
            if let Some(arg) = args.get(index) {
                return read(arg.register().index());
            }
            let pair = usize::from(bounds & 15) + (index - args.len());
            let I::LoadInt { value, .. } = code[2 * pair + 1] else {
                return None;
            };
            Some(i64::from(value))
        };
        let ops = &code[start..code.len() - 2];
        let I::Binary { lhs, .. } = ops[0] else {
            return None;
        };
        let mut value = input(lhs.index())?;
        for instr in ops {
            let I::Binary { op, rhs, .. } = *instr else {
                return None;
            };
            value = crate::fast::integer_arithmetic(op, value, input(rhs.index())?)?;
        }
        Some(value)
    }

    #[inline(never)]
    fn evaluate_registers(
        defaults: u8,
        code: &[I],
        args: &[SiteArgument],
        mut read: impl FnMut(usize) -> Option<i64>,
    ) -> Option<i64> {
        let [body @ .., I::Return { src }, I::ReturnNull] = code else {
            return None;
        };
        let skip = 2 * usize::from(defaults & 15);
        let end = 2 * usize::from(defaults >> 4);
        let mut values = [0i64; SLOTS];
        for (i, arg) in args.iter().enumerate() {
            values[i] = read(arg.register().index())?;
        }
        for pair in code[skip..end].as_chunks::<2>().0 {
            let I::LoadInt { dst, value } = pair[1] else {
                return None;
            };
            values[dst.index()] = i64::from(value);
        }
        for instr in &body[end..] {
            let (op, dst, lhs, rhs) = match *instr {
                I::Binary { op, dst, lhs, rhs } => (op, dst, lhs, values[rhs.index()]),
                I::BinaryInt { op, dst, lhs, rhs } => (op, dst, lhs, i64::from(rhs)),
                _ => return None,
            };
            values[dst.index()] = crate::fast::integer_arithmetic(op, values[lhs.index()], rhs)?;
        }

        Some(values[src.index()])
    }
}

impl SiteOutcome {
    /// Caller already checked that the signature fits the site record.
    #[cold]
    pub(crate) fn plain(code: &CodeTable, function: FunctionIndex) -> Self {
        let callee_facts = code.facts(function);
        let mut flags = 0u8;
        if callee_facts.typed_parameters() == 0 {
            flags |= SiteOutcome::PLAIN_UNTYPED;
        }
        if callee_facts.takes_values_only() {
            flags |= SiteOutcome::PLAIN_VALUES_ONLY;
        }
        if callee_facts.is_fast_return() {
            flags |= SiteOutcome::PLAIN_FAST_RETURN;
        }
        let param0_mask = if callee_facts.is_typed(0) {
            code.parameter_masks(function)
                .first()
                .copied()
                .unwrap_or(TypeMask(0))
        } else {
            TypeMask::MIXED
        };
        SiteOutcome::EnterPlain {
            function,
            registers: callee_facts.registers.max(callee_facts.parameters).max(1),
            param0_mask,
            parameters: callee_facts.parameters as u8,
            required: callee_facts.required as u8,
            flags,
        }
    }
}

impl SiteRecord {
    /// A loop that visits elements, or arithmetic that needs coercion,
    /// should pay for a failed specialization only once. Keep the
    /// current lookup result and change only how that target is entered.
    #[cold]
    #[inline(never)]
    pub(crate) fn use_frame(
        code: &CodeTable,
        primary: &std::cell::Cell<Self>,
        function: FunctionIndex,
    ) {
        let active = primary.get();
        // An alternate entry can only affect the primary if both already
        // target the very same PHP function. Preserve class and scope.
        if matches!(active.outcome, SiteOutcome::Expression { function: target, .. } if target == function)
        {
            primary.set(Self {
                outcome: SiteOutcome::plain(code, function),
                ..active
            });
        }
    }
}
