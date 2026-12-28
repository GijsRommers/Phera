//! Execute a compiled forward region in its caller's register window.
//! Every exit is an original PC. No work before that PC is replayed.
//! Only the unguarded loop enters here: calls must be non-diagnostic,
//! non-reentrant and must not run user destructors.
use super::{fast_natives::eval_borrowed, registers::Window};
use crate::{
    code_table::{CodeTable, FunctionIndex},
    fast::{ScalarStep, identity_condition, integer_condition},
    function_facts::FunctionFacts,
    unit_caches::UnitCache,
};
use phera_bytecode::{
    PathBase, Reg,
    sequences::{Call, Input, Op, OutputCall, Predicate, Source},
};
use phera_extension_api::{Registry, RequestState};
use phera_value::Value;

#[inline(never)]
pub(super) fn run(
    registry: &Registry,
    state: &mut RequestState,
    code: &CodeTable,
    facts: &FunctionFacts,
    output_frame: Option<(
        FunctionIndex,
        &std::cell::RefCell<crate::reference_holders::ReferenceHolders>,
    )>,
    entry: usize,
    slots: &mut Window,
) -> usize {
    let cache = code.unit_cache(facts);
    let program = facts.instructions.sequences();
    let mut pc = entry;
    // Inspect the tag before loading any operands. Copying an entire Op
    // here makes small branches load and spill the native call fields too.
    while let Some(op) = program.at(pc) {
        pc = match *op {
            Op::Predicate { test, yes, no } => {
                if pc != entry && !facts.builtin_bound(pc + 1) {
                    break;
                }
                let Some(result) = predicate(slots, &cache.constants, test) else {
                    break;
                };
                if result { yes.into() } else { no.into() }
            }
            Op::Unary { op, dst, src, next } => {
                if pc != entry && !facts.builtin_bound(pc + 1) {
                    break;
                }
                if crate::fast::builtin_step::<false, _>(op, dst, src, slots)
                    != ScalarStep::Complete
                {
                    break;
                }
                next.into()
            }
            Op::Call(ref call) => {
                // The caller already resolved the entry guard. A later one
                // may still bind to a namespaced function in this request.
                if call.guarded && pc != entry && !facts.builtin_bound(pc + 1) {
                    break;
                }
                let Some(value) = invoke(registry, state, cache, call, slots) else {
                    break;
                };
                let dst = Reg(u16::from(call.dst));
                let next = usize::from(call.next);
                // Forward directly into an unaliased local if the scratch
                // register is already empty. On either edge it ends empty.
                if let Some(&Op::Take { local, src }) = program.at(next)
                    && src == dst
                    && local != dst
                    && slots.empty_range(dst.index(), 1)
                    && !slots.holds_reference(local)
                    && !value.is_reference()
                {
                    slots.store::<false>(local, value);
                    next + 1
                } else {
                    slots.store::<false>(dst, value);
                    next
                }
            }
            Op::Output(ref call) => {
                if (pc != entry && !facts.builtin_bound(pc + 1)) || facts.local().is_none() {
                    break;
                }
                let Some((frame, references)) = output_frame else {
                    break;
                };
                let Some(value) = invoke_output(
                    registry,
                    state,
                    cache,
                    code.function(frame),
                    references,
                    call,
                    slots,
                ) else {
                    break;
                };
                slots.store::<false>(Reg(u16::from(call.dst)), value);
                call.next.into()
            }
            Op::LiteralBranch {
                dst,
                lhs,
                constant,
                target,
                same,
            } => {
                let Some(literal) = cache.constants.get(constant.index()) else {
                    break;
                };
                let Some(equal) = slots
                    .stored(lhs)
                    .and_then(|v| identity_condition(v, literal))
                else {
                    break;
                };
                slots.store::<false>(dst, crate::fast::duplicate(literal));
                if equal == same { target.into() } else { pc + 2 }
            }
            Op::Branch {
                condition,
                target,
                when,
            } => {
                let Some(truthy) = slots.truthy(condition) else {
                    break;
                };
                if truthy == when {
                    target.into()
                } else {
                    pc + 1
                }
            }
            Op::Compare {
                lhs,
                rhs,
                op,
                target,
                when,
            } => {
                let (Some(a), Some(b)) = (slots.integer(lhs), slots.integer(rhs)) else {
                    break;
                };
                let Some(test) = integer_condition(op, a, b) else {
                    break;
                };
                if test == when { target.into() } else { pc + 1 }
            }
            Op::CompareInt {
                lhs,
                rhs,
                op,
                target,
                when,
            } => {
                let Some(a) = slots.integer(lhs) else { break };
                let Some(test) = integer_condition(op, a, i64::from(rhs)) else {
                    break;
                };
                if test == when { target.into() } else { pc + 1 }
            }
            Op::SetInt { dst, local, value } => {
                if slots.holds_reference(local) {
                    break;
                }
                slots.store::<false>(dst, Value::Int(value.into()));
                slots.store::<false>(local, Value::Int(value.into()));
                pc + 2
            }
            Op::Take { local, src } => {
                if slots.assign_take::<false>(local, src) != ScalarStep::Complete {
                    break;
                }
                pc + 1
            }
            Op::Clear(reg) => {
                slots.clear::<false>(reg);
                pc + 1
            }
            Op::Jump(target) => target.into(),
        };
    }
    // A caller entering on a Move must execute it on an immediate miss.
    pc
}

/// Decline before the first write. The interpreter still owns coercion,
/// undefined-local warnings, references and comparisons that may call PHP.
#[inline]
fn predicate(slots: &mut Window, constants: &[Value], test: Predicate) -> Option<bool> {
    let read = |reg| slots.stored(reg).filter(|v| !v.is_reference());
    let (dst, result) = match test {
        Predicate::Null(value) => return Some(read(value)?.is_null()),
        Predicate::Type { src, mask, dst } => {
            (dst, mask.intersects(crate::types::own_type(read(src)?)))
        }
        Predicate::Key { key, array, dst } => (
            dst,
            crate::fast_values::key_exists(read(key)?, read(array)?)?,
        ),
        Predicate::Contains {
            needle,
            haystack,
            strict,
            dst,
        } => {
            let Value::Array(values) = constants.get(haystack.index())? else {
                return None;
            };
            (
                dst,
                super::fast_natives::literal_contains(values, read(needle)?, strict)?,
            )
        }
    };
    slots.store::<false>(dst, Value::Bool(result));
    Some(result)
}

#[inline(always)]
fn invoke(
    registry: &Registry,
    state: &RequestState,
    cache: &UnitCache,
    call: &Call,
    slots: &Window,
) -> Option<Value> {
    let link = cache.direct_native(call.function.index())?;
    let count = usize::from(call.count);
    // Empty scratch also rules out reading the result of a skipped move.
    if !link.takes(count) || !slots.empty_range(call.base.into(), count) {
        return None;
    }
    if let Some(pure) = link.pure {
        // Keep register-only calls free of owned literal temporaries.
        if let Input::Register(reg) = call.input(0) {
            let first = register(slots, reg)?;
            if count == 1 {
                return eval_borrowed(pure, &[first.as_ref()]);
            }
            if count == 2
                && let Input::Register(reg) = call.input(1)
            {
                let second = register(slots, reg)?;
                return eval_borrowed(pure, &[first.as_ref(), second.as_ref()]);
            }
            return invoke_multi(slots, cache, call, pure, first.as_ref());
        }
        let first = argument(slots, &cache.constants, call.input(0))?;
        if count == 1 {
            return eval_borrowed(pure, &[first.get()]);
        }
        return invoke_multi(slots, cache, call, pure, first.get());
    }
    if !link.accepts_string_window(count) {
        return None;
    }
    let body = registry.string_window_body(link.id)?;
    let text = match call.input(0) {
        Input::Register(reg) => slots.string(reg)?,
        Input::Constant(id) => cache.constants.get(id.index())?.str_ref()?,
        _ => return None,
    };
    let integer = |i: usize| match call.input(i + 1) {
        Input::Integer(n) => Some(i64::from(n)),
        Input::Register(reg) => slots.integer(reg),
        _ => None,
    };
    match count {
        1 => body(state, text, &[]),
        2 => body(state, text, &[integer(0)?]),
        3 => body(state, text, &[integer(0)?, integer(1)?]),
        _ => None,
    }
}

#[inline]
fn register<'a>(slots: &'a Window, reg: Reg) -> Option<super::registers::Operand<'a>> {
    let operand = slots.get(reg.index())?;
    if operand.as_ref().as_ref()?.is_reference() {
        return None;
    }
    Some(operand)
}

enum Argument<'a> {
    Literal(Option<Value>),
    Register(super::registers::Operand<'a>),
}

impl Argument<'_> {
    fn get(&self) -> &Option<Value> {
        match self {
            Self::Literal(value) => value,
            Self::Register(operand) => operand.as_ref(),
        }
    }
}

/// Read-only inputs only. An interned literal needs just its static handle.
/// Leave other pool entries, references and undefined locals to the original
/// argument loads, before any scratch write or native call has taken place.
#[inline]
fn argument<'a>(slots: &'a Window, constants: &[Value], input: Input) -> Option<Argument<'a>> {
    let literal = match input {
        Input::Register(reg) => return Some(Argument::Register(register(slots, reg)?)),
        Input::Constant(id) => {
            let Value::InternedStr(text) = constants.get(id.index())? else {
                return None;
            };
            Value::InternedStr(text)
        }
        Input::Integer(n) => Value::Int(i64::from(n)),
        Input::Boolean(value) => Value::Bool(value),
    };
    Some(Argument::Literal(Some(literal)))
}

#[inline(never)]
fn invoke_multi(
    slots: &Window,
    cache: &UnitCache,
    call: &Call,
    pure: super::sync_native::PureNative,
    first: &Option<Value>,
) -> Option<Value> {
    let second = argument(slots, &cache.constants, call.input(1))?;
    match call.count {
        2 => eval_borrowed(pure, &[first, second.get()]),
        3 => eval_borrowed(
            pure,
            &[
                first,
                second.get(),
                argument(slots, &cache.constants, call.input(2))?.get(),
            ],
        ),
        _ => None,
    }
}

/// Borrow a pre-existing output cell only. The first call, dynamic locals,
/// diagnostics and references among the inputs use the original instructions.
fn invoke_output(
    registry: &Registry,
    state: &mut RequestState,
    cache: &UnitCache,
    caller: &phera_bytecode::Function,
    references: &std::cell::RefCell<crate::reference_holders::ReferenceHolders>,
    call: &OutputCall,
    slots: &Window,
) -> Option<Value> {
    if caller.dynamic_scope || !slots.empty_range(call.base.into(), 3) {
        return None;
    }
    let path = caller.paths.get(call.path.index())?;
    let PathBase::Register(local) = path.base else {
        return None;
    };
    if !path.steps.is_empty() {
        return None;
    }
    let Value::Reference(cell) = slots.stored(local)? else {
        return None;
    };
    crate::typed_references::check_array_output(cell, references).ok()?;
    drop(cell.try_borrow_mut().ok()?);
    let link = cache.direct_native(call.function.index())?;
    if link.selects() || !link.accepts_string_output() {
        return None;
    }
    let handler = registry.string_output_body(link.id)?;
    let first = match call.first {
        Source::Constant(id) => cache.constants.get(id.index())?.str_ref()?,
        Source::Register(src) => slots.string(Reg(u16::from(src)))?,
    };
    let second = slots.string(Reg(u16::from(call.second)))?;
    handler(state, first, second, cell)
}

#[cfg(test)]
mod tests {
    use super::super::registers::Registers;
    use super::*;
    use phera_bytecode::ConstId;

    #[test]
    fn predicates_leave_unsupported_inputs_and_the_destination_untouched() {
        let mut registers = Registers::new();
        registers.grow_to(4);
        let cell = phera_value::Shared::new(std::cell::RefCell::new(Value::Null));
        registers.put_fast(0, Value::Reference(cell.clone()));
        registers.put_fast(2, Value::Int(7));
        let _writer = cell.borrow_mut();
        let mut slots = registers.window_at(0).unwrap();
        for src in [Reg(0), Reg(1)] {
            assert_eq!(predicate(&mut slots, &[], Predicate::Null(src)), None);
            assert_eq!(
                predicate(
                    &mut slots,
                    &[],
                    Predicate::Type {
                        src,
                        mask: phera_bytecode::TypeMask::INT,
                        dst: Reg(2)
                    }
                ),
                None
            );
        }
        let key = Predicate::Key {
            key: Reg(2),
            array: Reg(2),
            dst: Reg(2),
        };
        assert_eq!(predicate(&mut slots, &[], key), None);
        let contains = Predicate::Contains {
            needle: Reg(2),
            haystack: ConstId(0),
            strict: true,
            dst: Reg(2),
        };
        assert_eq!(predicate(&mut slots, &[], contains), None);
        assert_eq!(slots.integer(Reg(2)), Some(7));
        let array = Value::Array(phera_value::Shared::new(
            phera_value::PhpArray::from_values([Value::Int(7)], 1),
        ));
        assert_eq!(predicate(&mut slots, &[array], contains), Some(true));
        assert!(matches!(slots.stored(Reg(2)),Some(Value::Boolean(flag)) if flag.get()));
    }

    #[test]
    fn borrowed_arguments_decline_before_reading_a_reference_or_writing_scratch() {
        let mut registers = Registers::new();
        registers.grow_to(4);
        let cell = phera_value::Shared::new(std::cell::RefCell::new(Value::Int(1)));
        registers.put_fast(0, Value::Reference(cell.clone()));
        let _writer = cell.borrow_mut();
        let slots = registers.window_at(0).unwrap();
        let constants = [Value::interned(b"/"), Value::Int(1)];
        let read = |input| argument(&slots, &constants, input);
        assert!(read(Input::Register(Reg(0))).is_none());
        assert!(read(Input::Register(Reg(1))).is_none());
        assert!(read(Input::Constant(ConstId(1))).is_none());
        assert!(read(Input::Constant(ConstId(2))).is_none());
        assert!(matches!(
            read(Input::Constant(ConstId(0))).unwrap().get(),
            Some(Value::InternedStr(_))
        ));
        assert!(matches!(
            read(Input::Boolean(false)).unwrap().get(),
            Some(Value::Boolean(flag)) if !flag.get()
        ));
        assert!(slots.empty_range(1, 3));
    }
}
