//! Skip a run of rejected keys in a by-value foreach. The first round runs
//! normally, so namespace guards bind at their real call sites. Run the last
//! miss normally too: it materializes both loop variables and every temporary
//! before a hit, an unsupported element, a yield or the end of the array.

use phera_bytecode::{CallResult, Instruction as Op, Reg};
use phera_value::{PhpArray, Value};

use super::{IteratorState, Walked};
use crate::builtin_guards::Resolution;
use crate::calls::execution_loop::Position;
use crate::calls::registers::Tail;
use crate::calls::sync_native::PureNative;
use crate::code_table::CodeTable;

impl IteratorState {
    #[inline(never)]
    pub(crate) fn skip_key_misses(
        &mut self,
        code: &CodeTable,
        position: Position,
        slots: &Tail<'_>,
        (key, value): (Reg, Reg),
        budget: usize,
    ) -> usize {
        let Walked::Array { array, .. } = &self.walked else {
            return 0;
        };
        if array.len() < 8 || array.map_slot(self.next).is_none() || code.records_hot() {
            return 0;
        }
        let Some(filter) = Filter::recognize(code, position, slots, key, value) else {
            return 0;
        };
        let mut misses = 0usize;
        while misses < budget {
            let Some((key, Some(value))) = array.map_slot(self.next + misses) else {
                break;
            };
            let Some(bytes) = key.as_str_bytes() else {
                break;
            };
            if !scalar(value) || filter.accepts(bytes) {
                break;
            }
            misses += 1;
        }
        let skipped = misses.saturating_sub(1);
        self.next += skipped;
        skipped
    }
}

// Never elide a write through a reference, a destructor or a resource release.
fn scalar(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Boolean(_)
            | Value::Int(_)
            | Value::Double(_)
            | Value::String(_)
            | Value::InternedStr(_)
    )
}

struct Filter<'a> {
    affix: Option<(PureNative, &'a [u8])>,
    literals: Option<&'a PhpArray>,
}

impl<'a> Filter<'a> {
    #[inline]
    fn accepts(&self, key: &[u8]) -> bool {
        self.affix.is_some_and(|(op, bytes)| match op {
            PureNative::StrStartsWith => key.starts_with(bytes),
            PureNative::StrEndsWith => key.ends_with(bytes),
            _ => true,
        }) || self
            .literals
            .is_some_and(|items| items.values().any(|item| item.as_str_bytes() == Some(key)))
    }

    /// Follow only the false edges of a string test and/or strict literal
    /// membership test. Any other work on that path requires the interpreter.
    fn recognize(
        code: &'a CodeTable,
        position: Position,
        slots: &Tail<'_>,
        key: Reg,
        value: Reg,
    ) -> Option<Self> {
        let function = position.frame.function;
        let ops = code.instructions(function);
        let body = code.function(function);
        let locals = body.locals.len();
        let plain = |reg| slots.stored(reg).is_none_or(scalar);
        let scratch = |reg: Reg| reg.index() >= locals && reg.0 < body.registers && plain(reg);
        if key == value || key.index().max(value.index()) >= locals || !plain(key) || !plain(value)
        {
            return None;
        }
        let cache = code.cache(function);
        let mut ip = position.ip;
        let guarded = matches!(ops.get(ip)?, Op::GuardBuiltin { .. });
        if guarded {
            ip += 1;
            if !code.facts(function).builtin_bound(ip)
                && !matches!(
                    code.builtin_resolution(function, ip),
                    Some(Resolution::Builtin)
                )
            {
                return None;
            }
        }
        let mut affix = None;
        if let Op::Move { dst: first, src } = *ops.get(ip)? {
            if src != key || !scratch(first) {
                return None;
            }
            ip += 1;
            let Op::LoadConst {
                dst: literal,
                constant,
            } = *ops.get(ip)?
            else {
                return None;
            };
            if literal == first || !scratch(literal) {
                return None;
            }
            ip += 1;
            // A guarded call may load the literal into a temporary shared
            // with its fallback, then copy it into the argument window.
            let second = match *ops.get(ip)? {
                Op::Move { dst, src } if src == literal => {
                    ip += 1;
                    dst
                }
                _ => literal,
            };
            if second.index() != first.index() + 1 || !scratch(second) {
                return None;
            }
            let Op::CallNativeDirect {
                function: symbol,
                args,
                count: 2,
                dst,
                result: CallResult::Used,
            } = *ops.get(ip)?
            else {
                return None;
            };
            let link = cache.direct_native(symbol.index())?;
            let op = link.pure?;
            if args != first
                || !scratch(dst)
                || !link.runs_in_place(2)
                || !matches!(op, PureNative::StrStartsWith | PureNative::StrEndsWith)
            {
                return None;
            }
            affix = Some((op, cache.constants.get(constant.index())?.as_str_bytes()?));
            ip += 1;
            if guarded {
                let Op::Jump { target } = *ops.get(ip)? else {
                    return None;
                };
                ip = target.index();
            }
            ip = rejected(ops, ip, dst)?;
        } else if guarded {
            return None;
        }
        let mut literals = None;
        if let Op::InLiteralArray {
            dst,
            needle,
            haystack,
            strict: true,
        } = *ops.get(ip)?
        {
            if needle != key || !scratch(dst) {
                return None;
            }
            let Value::Array(items) = cache.constants.get(haystack.index())? else {
                return None;
            };
            if items.len() > 8 || !items.values().all(scalar) {
                return None;
            }
            literals = Some(items.as_ref());
            ip = rejected(ops, ip + 1, dst)?;
        }
        let Op::Jump { target } = *ops.get(ip)? else {
            return None;
        };
        if target.index() + 1 != position.ip || (affix.is_none() && literals.is_none()) {
            return None;
        }
        Some(Self { affix, literals })
    }
}

fn rejected(ops: &[Op], ip: usize, result: Reg) -> Option<usize> {
    let Op::JumpIfNot { condition, target } = *ops.get(ip)? else {
        return None;
    };
    if condition != result || target.index() <= ip {
        return None;
    }
    let next = target.index();
    Some(next + usize::from(matches!(*ops.get(next)?, Op::Clear { reg } if reg == result)))
}

#[test]
fn literal_filter_stops_short_of_a_hit_or_the_work_limit() {
    use std::sync::Arc;

    use phera_compiler::{NativeFunction, NativeFunctions};
    use phera_extension_api::Registry;
    use phera_value::ArrayKey;

    use crate::{Vm, calls::frame::Frame};

    let natives = NativeFunctions {
        lookup: &|name| {
            (name == "in_array").then_some(NativeFunction::Direct {
                positional: 3,
                by_reference: 0,
            })
        },
        parameters: &|_| Vec::new(),
        fold_string_call: &|_, _| None,
        class_constant: &|_, _| None,
    };
    let source = br#"<?php
        foreach ($data as $k => $v) {
            if (in_array($k, ['x', 'y'], true)) { echo $v; }
        }
    "#;
    let unit = phera_compiler::compile_bytes_with_natives(source, "filter.php", &natives).unwrap();
    let mut vm = Vm::new(Arc::new(Registry::new()));
    vm.registers.grow_to(unit.main.registers as usize);
    let main = vm.code.load(&Arc::new(unit));
    let frame = Frame::new(main, 0, None);
    let (position, pair) = vm
        .code
        .instructions(main)
        .iter()
        .enumerate()
        .find_map(|(ip, op)| {
            let Op::IterNextKeyed { key, value, .. } = *op else {
                return None;
            };
            Some((Position { frame, ip: ip + 1 }, (key, value)))
        })
        .unwrap();
    let mut data = PhpArray::new();
    for key in ["a", "b", "c", "d", "e", "f", "x", "g"] {
        data.insert(ArrayKey::str(key), Value::Null);
    }
    let slots = vm.registers.tail_mut(0);
    let mut state = IteratorState::over_array(phera_value::Shared::new(data));
    for (budget, expected) in [(0, 0), (1, 0), (3, 2), (100, 4)] {
        state.next = 1;
        let spent = state.skip_key_misses(&vm.code, position, &slots, pair, budget);
        assert_eq!(spent, expected);
        assert_eq!(state.next, expected + 1);
    }
}
