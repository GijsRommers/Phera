//! A value computed into a temporary only to be assigned to a variable is
//! computed into the variable itself.
//!
//! ```php
//! $n = $count + 1;
//! ```
//!
//! ```text
//! before                              after
//! BinaryInt r7 = $count + 1           BinaryInt $n = $count + 1
//! AssignTake $n, r7
//! ```
//!
//! An assignment writes through a PHP reference (`$n = &$other`), where an
//! instruction's destination is simply replaced, so only a variable that can
//! never hold a reference qualifies: one that is not a by-reference
//! parameter or capture, is never passed to a call as a variable (any call
//! may take it by reference), never bound with `&`, `global` or `static`,
//! never the value of a by-reference `foreach`, in a function without
//! dynamic variable access (`$$name`, `extract`, `include`, ...).
//!
//! The old value of the variable is released when the new one is stored, as
//! it was by the assignment right after; an instruction that fails stores
//! nothing, as before. A producer reading the variable keeps the temporary,
//! except a binary operator, which reads its operands before it writes.

use std::collections::HashSet;

use phera_bytecode::{CaptureKind, Function, Handler, Instruction, PathBase, Reg, Target};

use crate::passes::integer_operands::dead_after;

/// Rewrite one function, after the takes pass has formed `AssignTake`.
pub(crate) fn rewrite(function: &mut Function) {
    let Some(plain) = plain_locals(function) else {
        return;
    };
    let entries = entries(function);
    let locals = function.locals.len();
    let mut changed = false;
    for index in 1..function.instructions.len() {
        let (local, temporary, taken) = match function.instructions[index] {
            Instruction::AssignTake { local, src } => (local, src, true),
            Instruction::Assign { local, src } => (local, src, false),
            _ => continue,
        };
        if temporary.index() < locals
            || local.index() >= locals
            || !plain.contains(local)
            || entries.contains(&index)
            || function.lines.get(index - 1) != function.lines.get(index)
            || (!taken && !dead_after(function, index, temporary))
        {
            continue;
        }
        let Some(producer) = retarget(function, function.instructions[index - 1], temporary, local)
        else {
            continue;
        };
        function.instructions[index - 1] = producer;
        function.instructions[index] = Instruction::Nop;
        changed = true;
    }
    if changed {
        crate::passes::takes::remove_nops(function);
    }
    retarget_guarded_natives(function, &plain);
}

/// A guarded built-in call whose fast path jumps straight to `AssignTake $x, tmp`
/// writes `$x` directly and skips the assignment on the fast path; the general
/// namespaced call still writes `tmp` and falls into `AssignTake`.
fn retarget_guarded_natives(function: &mut Function, plain: &LocalSet) {
    let locals = function.locals.len();
    let entries = entries(function);
    let len = function.instructions.len();
    for call in 0..len.saturating_sub(1) {
        let Instruction::CallNativeDirect {
            function: native,
            args,
            count,
            dst,
            result,
        } = function.instructions[call]
        else {
            continue;
        };
        let Instruction::Jump { target } = function.instructions[call + 1] else {
            continue;
        };
        let after = target.index();
        if after <= call + 1
            || entries.contains(&(call + 1))
            || dst.index() < locals
            || function.lines.get(call) != function.lines.get(after)
        {
            continue;
        }
        let Some(&Instruction::AssignTake { local, src }) = function.instructions.get(after) else {
            continue;
        };
        if src != dst
            || local.index() >= locals
            || !plain.contains(local)
            || (args.index()..args.index() + usize::from(count)).contains(&local.index())
            || !same_handlers(&function.handlers, call, after)
        {
            continue;
        }
        function.instructions[call] = Instruction::CallNativeDirect {
            function: native,
            args,
            count,
            dst: local,
            result,
        };
        function.instructions[call + 1] = Instruction::Jump {
            target: Target((after + 1) as u32),
        };
    }
}

fn same_handlers(handlers: &[Handler], a: usize, b: usize) -> bool {
    handlers.iter().all(|h| {
        let in_a = h.start.index() <= a && a < h.end.index();
        let in_b = h.start.index() <= b && b < h.end.index();
        in_a == in_b
    })
}

/// The locals of `function` that can never hold a PHP reference, or `None`
/// when no local can be proven so.
pub(crate) fn plain_locals(function: &Function) -> Option<LocalSet> {
    let first = function.parameters.len();
    let captures = first..first + usize::from(function.captures);
    plain_locals_except(function, captures.map(|capture| Reg(capture as u16)))
}

/// The same, for a caller that knows which captured variables are bound
/// `by_reference`.
pub(super) fn plain_locals_except(
    function: &Function,
    by_reference: impl IntoIterator<Item = Reg>,
) -> Option<LocalSet> {
    let locals = function.locals.len();
    if function.dynamic_scope || locals == 0 {
        return None;
    }
    let mut plain = LocalSet::full(locals);
    for (index, parameter) in function.parameters.iter().enumerate() {
        if parameter.by_reference {
            plain.remove(Reg(index as u16));
        }
    }
    for capture in by_reference {
        plain.remove(capture);
    }
    let by_reference_loops = function
        .instructions
        .iter()
        .any(|instruction| matches!(instruction, Instruction::IterStartReference { .. }));
    let path_root = |path: phera_bytecode::PathId| {
        function
            .paths
            .get(path.index())
            .and_then(|path| match path.base {
                PathBase::Register(root) | PathBase::Named(root) => Some(root),
                _ => None,
            })
    };
    for instruction in function.instructions.iter() {
        match *instruction {
            Instruction::SendLocal { local }
            | Instruction::SendSpread { src: local }
            | Instruction::BindGlobal { local, .. }
            | Instruction::BindStatic { local, .. }
            | Instruction::InitStatic { local, .. }
            | Instruction::Capture {
                src: local,
                kind: CaptureKind::Reference,
            } => plain.remove(local),
            Instruction::MakeReference { path, .. }
            | Instruction::BindReference { path, .. }
            | Instruction::SendPath { path }
            | Instruction::IterStartReference { path, .. } => {
                if let Some(root) = path_root(path) {
                    plain.remove(root);
                }
            }
            Instruction::IterNext { value, .. } if by_reference_loops => plain.remove(value),
            Instruction::IterNextKeyed { key, value, .. } if by_reference_loops => {
                plain.remove(key);
                plain.remove(value);
            }
            Instruction::BindDynamicGlobal { .. } | Instruction::Eval { .. } => return None,
            _ => {}
        }
    }
    for argument in &function.site_arguments {
        if let phera_bytecode::SiteArgument::Local(local) = *argument {
            plain.remove(local);
        }
    }
    Some(plain)
}

/// A bitset of local registers.
pub(crate) struct LocalSet {
    bits: Vec<u64>,
}

impl LocalSet {
    fn full(locals: usize) -> Self {
        let mut bits = vec![u64::MAX; locals.div_ceil(64)];
        if let Some(last) = bits.last_mut()
            && !locals.is_multiple_of(64)
        {
            *last = (1u64 << (locals % 64)) - 1;
        }
        Self { bits }
    }

    fn remove(&mut self, register: Reg) {
        if let Some(word) = self.bits.get_mut(register.index() / 64) {
            *word &= !(1u64 << (register.index() % 64));
        }
    }

    pub(crate) fn contains(&self, register: Reg) -> bool {
        self.bits
            .get(register.index() / 64)
            .is_some_and(|word| word >> (register.index() % 64) & 1 == 1)
    }
}

/// Every position a jump, a handler or a method site's return can enter.
pub(super) fn entries(function: &Function) -> HashSet<usize> {
    let mut entries: HashSet<usize> = function
        .instructions
        .iter()
        .filter_map(crate::passes::optimize::target)
        .map(|target| target.index())
        .collect();
    for handler in &function.handlers {
        entries.extend([handler.start.index(), handler.end.index()]);
        entries.extend(
            [handler.catch, handler.finally]
                .into_iter()
                .flatten()
                .map(|target| target.index()),
        );
    }
    entries.extend(function.method_sites.iter().map(|site| site.after.index()));
    entries
}

/// `producer` writing `local` instead of `temporary`, when it writes
/// nothing else a program could see and its result is a plain value (never
/// a reference, as a call's may be).
fn retarget(
    function: &Function,
    producer: Instruction,
    temporary: Reg,
    local: Reg,
) -> Option<Instruction> {
    use Instruction as I;
    let reads_operands_first = matches!(producer, I::Binary { .. } | I::BinaryInt { .. });
    let mut reads_local = false;
    let mut reads_temporary = false;
    let mut writes_temporary = false;
    let mut writes_local = false;
    let known = crate::passes::operand_regs::visit(
        function,
        producer,
        |read| {
            reads_local |= read == local;
            reads_temporary |= read == temporary;
        },
        |write| {
            writes_temporary |= write == temporary;
            writes_local |= write == local;
        },
    );
    if !known || !writes_temporary || writes_local || (reads_local && !reads_operands_first) {
        return None;
    }
    // `$b = !new A;` replaces its operand, which destroys the `A` before the
    // assignment lets go of what `$b` held. So does `$b = new A == 1;`, whose
    // operand would otherwise stay in its temporary.
    if reads_temporary && (!reads_operands_first || compares(producer)) {
        return None;
    }
    let retargeted = match producer {
        I::LoadConst { dst, constant } if dst == temporary => I::AssignConst { local, constant },
        I::LoadInt { dst, value } if dst == temporary => I::LoadInt { dst: local, value },
        I::LoadNull { dst } if dst == temporary => I::LoadNull { dst: local },
        I::LoadBool { dst, value } if dst == temporary => I::LoadBool { dst: local, value },
        I::Move { dst, src } if dst == temporary => I::Move { dst: local, src },
        I::Binary { op, dst, lhs, rhs } if dst == temporary => I::Binary {
            op,
            dst: local,
            lhs,
            rhs,
        },
        I::BinaryInt { op, dst, lhs, rhs } if dst == temporary => I::BinaryInt {
            op,
            dst: local,
            lhs,
            rhs,
        },
        I::Unary { op, dst, src } if dst == temporary => I::Unary {
            op,
            dst: local,
            src,
        },
        I::Cast { to, dst, src } if dst == temporary => I::Cast {
            to,
            dst: local,
            src,
        },
        I::BuiltinUnary { op, dst, src } if dst == temporary => I::BuiltinUnary {
            op,
            dst: local,
            src,
        },
        I::NamespacedBuiltin { op, dst, src } if dst == temporary => I::NamespacedBuiltin {
            op,
            dst: local,
            src,
        },
        I::BuiltinFrame { op, dst } if dst == temporary => I::BuiltinFrame { op, dst: local },
        I::NewArray { dst, capacity } if dst == temporary => I::NewArray {
            dst: local,
            capacity,
        },
        I::InLiteralArray {
            dst,
            needle,
            haystack,
            strict,
        } if dst == temporary => I::InLiteralArray {
            dst: local,
            needle,
            haystack,
            strict,
        },
        I::FetchIndex {
            dst,
            base,
            index,
            path,
            mode,
        } if dst == temporary => I::FetchIndex {
            dst: local,
            base,
            index,
            path,
            mode,
        },
        I::FetchProp {
            dst,
            object,
            path,
            mode,
            is_this,
        } if dst == temporary => I::FetchProp {
            dst: local,
            object,
            path,
            mode,
            is_this,
        },
        I::CallNativeDirect {
            function,
            args,
            count,
            dst,
            result,
        } if dst == temporary => I::CallNativeDirect {
            function,
            args,
            count,
            dst: local,
            result,
        },
        I::IssetLocal { dst, local: read } if dst == temporary => I::IssetLocal {
            dst: local,
            local: read,
        },
        I::ArrayKeyExists { dst, key, array } if dst == temporary => I::ArrayKeyExists {
            dst: local,
            key,
            array,
        },
        I::InstanceOf { dst, src, class } if dst == temporary => I::InstanceOf {
            dst: local,
            src,
            class,
        },
        I::FetchClassName { dst, class } if dst == temporary => {
            I::FetchClassName { dst: local, class }
        }
        I::FetchNamedClassConstant { dst, class, name } if dst == temporary => {
            I::FetchNamedClassConstant {
                dst: local,
                class,
                name,
            }
        }
        I::FetchConstant { dst, constant } if dst == temporary => I::FetchConstant {
            dst: local,
            constant,
        },
        _ => return None,
    };
    Some(retargeted)
}

/// A comparison can have any value as its operand, also an object with a
/// destructor; arithmetic has numbers.
fn compares(producer: Instruction) -> bool {
    use phera_bytecode::BinaryOp::*;
    let (Instruction::Binary { op, .. } | Instruction::BinaryInt { op, .. }) = producer else {
        return false;
    };
    matches!(
        op,
        Equal
            | NotEqual
            | Identical
            | NotIdentical
            | Less
            | LessEqual
            | Greater
            | GreaterEqual
            | Spaceship
    )
}

#[cfg(test)]
mod tests {
    use phera_bytecode::{Instruction, Reg};

    #[test]
    fn guarded_native_call_writes_plain_local_and_skips_assign_take() {
        let source =
            "<?php namespace App; function f($s, $i) { $c = mb_substr($s, $i, 1); return $c; }";
        let unit = crate::compile_bytes_with_natives(
            source.as_bytes(),
            "guarded.php",
            &crate::NativeFunctions {
                lookup: &|name| match name {
                    "mb_substr" => Some(crate::NativeFunction::Direct {
                        positional: 3,
                        by_reference: 0,
                    }),
                    _ => None,
                },
                parameters: &|_| Vec::new(),
                fold_string_call: &|_, _| None,
                class_constant: &|_, _| None,
            },
        )
        .expect("compiles");
        let func = unit
            .functions
            .into_iter()
            .find(|f| f.name == "App\\f")
            .expect("App\\f");
        let call_ip = func
            .instructions
            .iter()
            .position(|i| matches!(i, Instruction::CallNativeDirect { .. }))
            .expect("CallNativeDirect");
        let Instruction::CallNativeDirect { dst, .. } = func.instructions[call_ip] else {
            unreachable!();
        };
        // `$c` is local 2 (after `$s` = 0, `$i` = 1).
        assert_eq!(dst, Reg(2));
        let Instruction::Jump { target } = func.instructions[call_ip + 1] else {
            panic!(
                "expected Jump after CallNativeDirect: {:?}",
                func.instructions
            );
        };
        assert!(
            matches!(
                func.instructions[target.index()],
                Instruction::Return { src } if src == Reg(2)
            ),
            "expected Jump to land past AssignTake on Return: {:?}",
            func.instructions
        );
    }
}
