//! Built-ins called with their arguments where they are.
//!
//! ```php
//! if (strcmp($a, $b) === 0) { ... }
//! ```
//!
//! `CallNativeDirect` puts the arguments side by side in the caller's frame.
//! A function that finishes without the VM can read them there: the call
//! needs no frame, no record and no copy, and the interpreter loop keeps its
//! window on the registers ([`call_in_window`]). What such a function raises
//! is kept for the VM to publish (see `calls::lean_natives`). Any other
//! call has changed nothing and goes the general way.

use phera_bytecode::{Instruction, Reg};
use phera_extension_api::{LeanFn, Registry, RequestState, Selector};
use phera_value::Value;

use super::fast_native_methods::QuietEnv;
use super::fast_natives::{as_int, eval_pure_native};
use super::lean_natives::{LeanReplay, LoopEnv, Raised};
use super::registers::Tail;
use super::sync_native::{LeanBody, NativeLink, PureNative};
use crate::classes::ClassTable;
use crate::code_table::CodeTable;
use crate::fast::ScalarStep;
use crate::function_facts::FunctionFacts;
use crate::ini::IniView;

/// The most arguments of such a call: those a [`NativeLink`] checks.
const ARGUMENTS: usize = 4;

/// What a built-in called from a loop may use of the VM. One part of the
/// loop's `Machine`, so that it can be borrowed next to the registers.
pub(crate) struct Natives<'a> {
    pub(crate) registry: &'a Registry,
    pub(crate) functions: &'a crate::function_table::FunctionTable,
    /// The request's extension state.
    pub(crate) state: &'a mut RequestState,
    /// The request's INI overrides.
    pub(crate) ini_overrides: &'a crate::ini::IniOverrides,
    pub(crate) output: Option<&'a crate::output::Output>,
    pub(crate) property_references:
        &'a std::cell::RefCell<crate::reference_holders::ReferenceHolders>,
    /// Whether functions that need a [`LoopEnv`] run here (see
    /// `Machine::runs_lean`).
    pub(crate) lean: bool,
    pub(crate) reflection: Option<&'a crate::reflection::ReflectionCache>,
    /// What the last call leaves for the VM to publish.
    pub(crate) raised: Option<Box<LeanReplay>>,
}

impl Natives<'_> {
    /// The environment of a function called from a file with these
    /// `strict_types`.
    #[inline(always)]
    pub(crate) fn environment(&mut self, strict_types: bool) -> LoopEnv<'_> {
        let web_dev = self
            .output
            .and_then(crate::output::Output::web_diagnostics_dev);
        LoopEnv::new(
            &mut *self.state,
            IniView::new(self.registry, self.ini_overrides, web_dev),
            self.output,
            strict_types,
            self.property_references,
        )
    }
}

/// `CallNativeDirect`, by the interpreter loop, in its register window or,
/// for a function with more registers than that, in the whole register file.
/// `Fallback` has changed nothing, unless [`Natives::raised`] is set: then
/// the function has run.
#[inline(never)]
pub(super) fn call_in_window<const GUARDED: bool, const FIXED: bool>(
    natives: &mut Natives<'_>,
    code: &CodeTable,
    classes: &mut ClassTable,
    facts: &FunctionFacts,
    instruction: &Instruction,
    mut next: Option<&mut usize>,
    slots: &mut Tail<'_, FIXED>,
) -> ScalarStep {
    let Instruction::CallNativeDirect {
        function,
        args,
        count,
        dst,
        ..
    } = *instruction
    else {
        return ScalarStep::Fallback;
    };
    let count = usize::from(count);
    let link = match code.unit_cache(facts).direct_native(function.index()) {
        Some(link) if link.runs_in_place(count) => link,
        _ => return ScalarStep::Fallback,
    };
    let Some(values) = slots.arguments(args, count) else {
        return ScalarStep::Fallback;
    };
    let answer = if !GUARDED
        && let Some(PureNative::ArrayKeys | PureNative::ArrayValues) = link.pure
        && let [Some(Value::Array(array))] = values
        && let Some(ip) = next.as_deref_mut()
        && let Some((result, after)) = count_of_list(facts, *ip, dst)
    {
        *ip = after;
        Some((result, Value::Int(array.len() as i64)))
    } else {
        link.pure
            .and_then(|pure| eval_pure_native(pure, values))
            .map(|value| (dst, value))
    };
    if let Some((result, value)) = answer {
        // The call owns its argument registers and empties them.
        let released = clear::<GUARDED, _>(slots, args, count);
        if result != dst {
            slots.clear::<false>(dst);
        }
        if !GUARDED && let Some(ip) = next {
            let mut stored = store_result(facts, ip, slots, result, value);
            while stored == ScalarStep::Complete
                && let Some(instructions @ [Instruction::Move { .. }, ..]) =
                    facts.instructions.get(*ip..)
                && let Some((consumed, result, answer)) = super::fast_natives::borrowed_native(
                    code.unit_cache(facts),
                    instructions,
                    slots,
                )
            {
                *ip += consumed;
                stored = store_result(facts, ip, slots, result, answer);
            }
            return stored;
        }
        return match slots.store::<GUARDED>(result, value) {
            ScalarStep::Complete if released => ScalarStep::Released,
            stored => stored,
        };
    }
    if !natives.lean {
        return ScalarStep::Fallback;
    }
    let call = Places {
        args,
        count: count as u16,
        dst,
    };
    natives.run_in_window::<GUARDED, _>(link, code, classes, facts, call, slots)
}

/// Keep scalar results in hand through an in-place integer cast and
/// an immediately following compound assignment. Preserve the result
/// register as the scalar loop does. Overflow, aliases and conversions
/// resume at the assignment, without repeating the call or the cast.
#[inline(always)]
pub(super) fn store_result<const FIXED: bool>(
    facts: &FunctionFacts,
    ip: &mut usize,
    slots: &mut Tail<'_, FIXED>,
    dst: Reg,
    value: Value,
) -> ScalarStep {
    use phera_bytecode::{CastKind, Instruction as I};
    let code = &facts.instructions;
    // A resolved namespace guard can jump over the local fallback.
    if let Some(&I::Jump { target }) = code.get(*ip)
        && target.index() > *ip
    {
        *ip = target.index();
    }
    let integer = match value {
        Value::Boolean(flag) if matches!(code.get(*ip), Some(&I::Cast { to: CastKind::Int, dst: to, src }) if to == dst && src == dst) =>
        {
            *ip += 1;
            i64::from(flag.get())
        }
        Value::Int(n) => n,
        value => return slots.store::<false>(dst, value),
    };
    let stored = crate::fast::store_integer::<false, _>(slots, dst, integer);
    if let Some(&(I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src })) =
        code.get(*ip)
        && src == dst
        && local != dst
        && let Some(Some(Value::Int(left))) = slots.slot_mut(local)
        && let Some(result) = crate::fast::integer_arithmetic(op, *left, integer)
    {
        *left = result;
        *ip += 1;
    }
    stored
}

/// A one-argument array_keys or array_values preserves the number of
/// entries, including for sparse arrays. If its result is counted and
/// immediately cleared, the list itself never escapes. The only possible
/// intervening instruction is the jump over a namespace fallback. Both
/// namespace guards have already selected the built-ins.
pub(super) fn count_of_list(facts: &FunctionFacts, ip: usize, list: Reg) -> Option<(Reg, usize)> {
    use Instruction as I;
    use phera_bytecode::BuiltinUnary::{Count, Sizeof};
    let code = &facts.instructions;
    let at = match *code.get(ip)? {
        I::Jump { target } if target.index() > ip => target.index(),
        _ => ip,
    };
    let (I::NamespacedBuiltin {
        op: Count | Sizeof,
        dst,
        src,
    }
    | I::BuiltinUnary {
        op: Count | Sizeof,
        dst,
        src,
    }) = *code.get(at)?
    else {
        return None;
    };
    if src != list {
        return None;
    }
    if dst == list {
        return Some((dst, at + 1));
    }
    matches!(*code.get(at + 1)?, I::Clear { reg } if reg == list).then_some((dst, at + 2))
}

/// Where a call's `count` arguments and its result are.
#[derive(Clone, Copy)]
struct Places {
    args: Reg,
    count: u16,
    dst: Reg,
}

/// Empties the argument registers. True when that may have made a
/// destructor due.
#[inline(always)]
fn clear<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    args: Reg,
    count: usize,
) -> bool {
    let mut released = false;
    for offset in 0..count as u16 {
        released |= slots.clear::<GUARDED>(Reg(args.0 + offset)) == ScalarStep::Released;
    }
    released
}

/// How a call through [`Natives::answer`] ended.
enum Called {
    Answer(Value),
    Raised(Box<Raised>),
    /// The function takes its arguments as one slice of values: the caller
    /// moves them there ([`Natives::answer_owned`]).
    Owned(LeanFn),
    /// Nothing has happened.
    Declined,
}

impl Natives<'_> {
    /// Runs the function of `link` that is not pure, or declined as such, on
    /// arguments read where they are.
    #[inline(always)]
    fn answer(
        &mut self,
        link: &NativeLink,
        (code, classes): (&CodeTable, &mut ClassTable),
        strict_types: impl FnOnce() -> bool,
        values: &[Option<Value>],
    ) -> Called {
        if link.accepts_string_window(values.len())
            && let Some(value) = self.string_answer(link, values)
        {
            return Called::Answer(value);
        }
        if !link.accepts(values) && !link.accepts_objects(self.registry, values) {
            return Called::Declined;
        }
        let body = match link.lean {
            Some(body) => body,
            None => match self.registry.sync_selector_at(link.id) {
                Some(Selector::Lean(select)) => match select(values) {
                    Some(pair) => LeanBody::Window(pair.window),
                    None => return Called::Declined,
                },
                Some(Selector::Quiet(handler, _)) => {
                    let reflection = self.reflection;
                    let mut env = QuietEnv {
                        native: self.environment(strict_types()),
                        code,
                        classes,
                        reflection,
                    };
                    return handler(&mut env, values).map_or(Called::Declined, Called::Answer);
                }
                _ => return Called::Declined,
            },
        };
        let body = match (body, values) {
            (LeanBody::Slice(body), [_, _, ..]) => return Called::Owned(body),
            (body, _) => body,
        };
        let mut env = self.environment(strict_types());
        let result = match (body, values) {
            (LeanBody::Window(body), _) => body(&mut env, values),
            (LeanBody::Slice(body), [Some(value)]) => body(&mut env, std::slice::from_ref(value)),
            (LeanBody::Slice(body), _) => body(&mut env, &[]),
        };
        match env.finish(result) {
            Ok(value) => Called::Answer(value),
            Err(raised) => Called::Raised(raised),
        }
    }

    /// The rest of [`Called::Owned`].
    #[inline(always)]
    fn answer_owned(
        &mut self,
        body: LeanFn,
        strict_types: bool,
        arguments: &[Value],
    ) -> Result<Value, Box<Raised>> {
        let mut env = self.environment(strict_types);
        let result = body(&mut env, arguments);
        env.finish(result)
    }

    /// A function that reads a string and at most two numbers.
    #[inline]
    fn string_answer(&self, link: &NativeLink, values: &[Option<Value>]) -> Option<Value> {
        let body = self.registry.string_window_body(link.id)?;
        let text = values.first()?.as_ref()?.str_ref()?;
        let number = |index: usize| values[index].as_ref().and_then(as_int);
        match values.len() {
            1 => body(self.state, text, &[]),
            2 => body(self.state, text, &[number(1)?]),
            3 => body(self.state, text, &[number(1)?, number(2)?]),
            _ => None,
        }
    }

    /// The part of [`call_in_window`] for a function with a body of its own.
    /// What it needs comes in registers, not in a tuple: the callee would
    /// read that in wider pieces than it was written, and wait for them.
    #[inline(never)]
    fn run_in_window<const GUARDED: bool, const FIXED: bool>(
        &mut self,
        link: &NativeLink,
        code: &CodeTable,
        classes: &mut ClassTable,
        facts: &FunctionFacts,
        Places { args, count, dst }: Places,
        slots: &mut Tail<'_, FIXED>,
    ) -> ScalarStep {
        let count = usize::from(count);
        let Some(values) = slots.arguments(args, count) else {
            return ScalarStep::Fallback;
        };
        match self.answer(link, (code, classes), || facts.strict_types(), values) {
            Called::Answer(value) => {
                clear::<false, _>(slots, args, count);
                store_answer::<GUARDED, _>(slots, dst, value)
            }
            Called::Raised(raised) => {
                let arguments = (0..count).map(|offset| take(slots, args, offset));
                self.keep_raised(link, *raised, arguments, dst)
            }
            Called::Owned(body) => {
                let call = (link, body, facts.strict_types());
                match count {
                    2 => self.run_owned::<GUARDED, FIXED, 2>(call, args, dst, slots),
                    3 => self.run_owned::<GUARDED, FIXED, 3>(call, args, dst, slots),
                    _ => self.run_owned::<GUARDED, FIXED, ARGUMENTS>(call, args, dst, slots),
                }
            }
            Called::Declined => ScalarStep::Fallback,
        }
    }

    /// [`Called::Owned`] with `N` arguments, which move out of their
    /// registers.
    fn run_owned<const GUARDED: bool, const FIXED: bool, const N: usize>(
        &mut self,
        (link, body, strict_types): (&NativeLink, LeanFn, bool),
        args: Reg,
        dst: Reg,
        slots: &mut Tail<'_, FIXED>,
    ) -> ScalarStep {
        let arguments: [Value; N] = std::array::from_fn(|offset| take(slots, args, offset));
        match self.answer_owned(body, strict_types, &arguments) {
            Ok(value) => {
                drop(arguments);
                store_answer::<GUARDED, _>(slots, dst, value)
            }
            Err(raised) => self.keep_raised(link, *raised, arguments.into_iter(), dst),
        }
    }

    /// Keeps what a function raised for the VM to publish.
    #[cold]
    #[inline(never)]
    fn keep_raised(
        &mut self,
        link: &NativeLink,
        raised: Raised,
        arguments: impl ExactSizeIterator<Item = Value>,
        dst: Reg,
    ) -> ScalarStep {
        let entry = self.registry.function_at(link.id);
        let name = entry.expect("a linked built-in").name;
        self.raised = Some(Box::new(raised.replay_owned(name, arguments, dst)));
        ScalarStep::Fallback
    }
}

/// Stores what a function answered. In the guarded loop the function, its
/// arguments and the old value of `dst` can each have made a destructor due.
#[inline(always)]
fn store_answer<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    dst: Reg,
    value: Value,
) -> ScalarStep {
    slots.store::<false>(dst, value);
    match GUARDED {
        true => ScalarStep::Released,
        false => ScalarStep::Complete,
    }
}

/// Moves argument `offset` out of its register.
#[inline(always)]
fn take<const FIXED: bool>(slots: &mut Tail<'_, FIXED>, args: Reg, offset: usize) -> Value {
    let slot = slots.slot_mut(Reg(args.0 + offset as u16));
    slot.and_then(Option::take).unwrap_or_default()
}
