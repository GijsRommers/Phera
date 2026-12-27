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
    sequences::{Call, Op, OutputCall, Source},
};
use phera_extension_api::{Registry, RequestState};
use phera_value::Value;

#[inline(never)]
pub(super) fn run(
    registry: &Registry,
    state: &mut RequestState,
    code: &CodeTable,
    (facts, function): (&FunctionFacts, FunctionIndex),
    output_frame: Option<(
        FunctionIndex,
        &std::cell::RefCell<crate::reference_holders::ReferenceHolders>,
    )>,
    entry: usize,
    slots: &mut Window,
) -> usize {
    let program = code.cold_facts(function).code.sequences();
    let cache = code.unit_cache(facts);
    let mut pc = entry;
    // Inspect the tag before loading any operands. Copying an entire Op
    // here makes small branches load and spill the native call fields too.
    while let Some(op) = program.at(pc) {
        pc = match *op {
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
        let operand = slots.get(call.source.into())?;
        let first = operand.as_ref();
        if first.as_ref()?.is_reference() {
            return None;
        }
        if count == 1 {
            return eval_borrowed(pure, &[first]);
        }
        return invoke_multi(slots, call, pure, first);
    }
    if !link.accepts_string_window(count) {
        return None;
    }
    let body = registry.string_window_body(link.id)?;
    let text = slots.string(Reg(u16::from(call.source)))?;
    let integer = |i: usize| {
        let n = call.integers[i];
        if call.registers & (1 << i) == 0 {
            Some(i64::from(n))
        } else {
            slots.integer(Reg(n as u16))
        }
    };
    match count {
        1 => body(state, text, &[]),
        2 => body(state, text, &[integer(0)?]),
        3 => body(state, text, &[integer(0)?, integer(1)?]),
        _ => None,
    }
}

/// The argument moves are by value. References, undefined inputs and a
/// dependency on an earlier scratch write must replay the original moves.
/// Every scratch slot was checked empty before looking at the sources.
#[inline(never)]
fn invoke_multi(
    slots: &Window,
    call: &Call,
    pure: super::sync_native::PureNative,
    first: &Option<Value>,
) -> Option<Value> {
    let extra = |i: usize| {
        let n = call.integers[i];
        if call.registers & (1 << i) == 0 {
            return Some(Argument::Literal(Some(Value::Int(i64::from(n)))));
        }
        let source = slots.get(n as usize)?;
        if source.as_ref().as_ref()?.is_reference() {
            return None;
        }
        Some(Argument::Register(source))
    };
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
    match call.count {
        2 => eval_borrowed(pure, &[first, extra(0)?.get()]),
        3 => eval_borrowed(pure, &[first, extra(0)?.get(), extra(1)?.get()]),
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
