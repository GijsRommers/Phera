//! Reorder IR register operands so named locals precede temporary slots.
//!
//! Input registers reflect allocation order. The caller supplies a complete
//! mapping; output rewrites every operand without changing instructions.
//! For example, a local allocated as r3 can become r0, including in paths.

use phera_bytecode::Reg;

use crate::ir::{Instruction, Place};

impl Instruction {
    /// Visits all register operands, including writable argument paths.
    pub fn map_registers(&mut self, mut map: impl FnMut(Reg) -> Reg) {
        /// Walk indexed targets iteratively, then evaluate index expressions from root to leaf.
        fn place(target: &mut Place, mapping: &mut impl FnMut(Reg) -> Reg) {
            target.base = mapping(target.base);
            if let crate::ir::PlaceScope::Global(scratch) = &mut target.scope {
                *scratch = mapping(*scratch);
            }
            if let crate::ir::PlaceScope::StaticProperty { name, scratch } = &mut target.scope {
                *name = mapping(*name);
                *scratch = mapping(*scratch);
            }
            if let crate::ir::PlaceScope::NamedStaticProperty { scratch, .. } = &mut target.scope {
                *scratch = mapping(*scratch);
            }
            for step in &mut target.path {
                if let crate::ir::PathStep::Index(register)
                | crate::ir::PathStep::DynamicProperty(register) = step
                {
                    *register = mapping(*register);
                }
            }
        }
        match self {
            Instruction::GeneratorStart => {}
            Instruction::Yield {
                destination,
                key,
                value,
            } => {
                *destination = map(*destination);
                *key = key.map(&mut map);
                *value = value.map(&mut map);
            }
            Instruction::YieldFrom {
                destination,
                source,
            } => {
                *destination = map(*destination);
                *source = map(*source);
            }
            Instruction::AttributeDiagnostics => {}
            Instruction::ThisOrNull { destination } => *destination = map(*destination),
            Instruction::Capture { source, .. } => *source = map(*source),
            Instruction::Closure { destination, .. } => *destination = map(*destination),
            Instruction::CheckReturn { source } | Instruction::ReturnChecked { source } => {
                *source = map(*source)
            }
            Instruction::FinallyCall { state, .. }
            | Instruction::FinallyReturn { state }
            | Instruction::FinallyDiscard { state } => *state = map(*state),
            Instruction::Throw { source } => *source = map(*source),
            Instruction::DynamicClassConstant {
                destination,
                class,
                name,
            } => {
                *destination = map(*destination);
                *class = map(*class);
                *name = map(*name);
            }
            Instruction::ClassConstant {
                destination, class, ..
            } => {
                *destination = map(*destination);
                *class = map(*class);
            }
            Instruction::NamedClassConstant { destination, .. } => {
                *destination = map(*destination);
            }

            Instruction::NewDynamic { class } => *class = map(*class),
            Instruction::DynamicMethodCall { receiver, method } => {
                *receiver = map(*receiver);
                *method = map(*method);
            }
            Instruction::StaticCall { class, method, .. } => {
                *class = map(*class);
                *method = map(*method);
            }
            Instruction::DynamicInstanceOf {
                destination,
                source,
                class,
            } => {
                *destination = map(*destination);
                *source = map(*source);
                *class = map(*class);
            }
            Instruction::DeclareClass(_)
            | Instruction::New { .. }
            | Instruction::KnownStaticCall { .. } => {}
            Instruction::ClassName { destination, .. } | Instruction::This { destination } => {
                *destination = map(*destination)
            }
            Instruction::MethodCall { receiver, .. } => *receiver = map(*receiver),
            Instruction::Clone {
                destination,
                source,
                with,
            } => {
                *destination = map(*destination);
                *source = map(*source);
                *with = with.map(map);
            }
            Instruction::InstanceOf {
                destination,
                source,
                ..
            } => {
                *destination = map(*destination);
                *source = map(*source);
            }
            Instruction::DefaultCheck {
                parameter: param, ..
            } => *param = map(*param),
            Instruction::StaticCheck { local, .. } => *local = map(*local),
            Instruction::StaticInit {
                local, source: src, ..
            } => {
                *local = map(*local);
                *src = map(*src);
            }
            Instruction::Check { local, .. } => *local = map(*local),
            Instruction::DynamicGlobal { name } => *name = map(*name),
            Instruction::Clear { register } => *register = map(*register),
            Instruction::StartCall { .. } => {}
            Instruction::InitUserCallback { callback, .. }
            | Instruction::SendUserCallback {
                source: callback, ..
            } => *callback = map(*callback),
            Instruction::StartDynamicCall { callee } => *callee = map(*callee),
            Instruction::FinishCall {
                destination: dst, ..
            }
            | Instruction::FinishCallable { destination: dst } => *dst = map(*dst),
            Instruction::Send { argument } => match &mut argument.source {
                crate::ir::ArgumentSource::Value(register) => *register = map(*register),
                crate::ir::ArgumentSource::Place(target) => place(target, &mut map),
            },
            Instruction::IncPlace {
                destination: dst,
                place: target,
                ..
            } => {
                *dst = map(*dst);
                place(target, &mut map);
            }
            Instruction::Compound {
                destination: dst,
                place: target,
                source,
                ..
            } => {
                *dst = map(*dst);
                *source = map(*source);
                place(target, &mut map);
            }

            Instruction::Load {
                destination: dst, ..
            }
            | Instruction::Constant {
                destination: dst, ..
            }
            | Instruction::BuiltinFrame {
                destination: dst, ..
            }
            | Instruction::Array(dst, _)
            | Instruction::PreparedArray(dst, _)
            | Instruction::Echo(dst)
            | Instruction::ReturnReference(dst)
            | Instruction::Return(dst)
            | Instruction::Exit(dst) => *dst = map(*dst),
            Instruction::Eval {
                destination: dst,
                source: src,
            }
            | Instruction::Include {
                destination: dst,
                path: src,
                ..
            }
            | Instruction::Move {
                destination: dst,
                source: src,
            }
            | Instruction::Unary {
                destination: dst,
                source: src,
                ..
            }
            | Instruction::BuiltinUnary {
                destination: dst,
                source: src,
                ..
            }
            | Instruction::NamespacedBuiltin {
                destination: dst,
                source: src,
                ..
            }
            | Instruction::InLiteralArray {
                destination: dst,
                needle: src,
                ..
            } => {
                *dst = map(*dst);
                *src = map(*src)
            }
            Instruction::ArrayKeyExists {
                destination,
                key,
                array,
            } => {
                *destination = map(*destination);
                *key = map(*key);
                *array = map(*array);
            }
            Instruction::Reference {
                destination: dst,
                place: target,
            }
            | Instruction::Read {
                destination: dst,
                place: target,
                ..
            } => {
                *dst = map(*dst);
                place(target, &mut map)
            }
            Instruction::Rebind {
                place: target,
                source: src,
            }
            | Instruction::Write {
                place: target,
                source: src,
            } => {
                place(target, &mut map);
                *src = map(*src)
            }
            Instruction::WriteFromLocal {
                place: target,
                source: src,
                destination: dst,
            } => {
                place(target, &mut map);
                *src = map(*src);
                *dst = map(*dst);
            }
            Instruction::Bind {
                place: target,
                source,
            } => {
                place(target, &mut map);
                place(source, &mut map)
            }
            Instruction::Unset(target) => place(target, &mut map),
            Instruction::Binary {
                destination: dst,
                left: lhs,
                right: rhs,
                ..
            } => {
                *dst = map(*dst);
                *lhs = map(*lhs);
                *rhs = map(*rhs)
            }
            Instruction::Branch { value, .. }
            | Instruction::BranchNull { value, .. }
            | Instruction::BranchNotNull { value, .. }
            | Instruction::Define { source: value, .. }
            | Instruction::Global { local: value, .. } => *value = map(*value),
            Instruction::BranchCompare { left, right, .. } => {
                *left = map(*left);
                *right = map(*right)
            }
            Instruction::BranchCompareInt { left, .. } => *left = map(*left),
            Instruction::BranchInstanceOf { source, .. } => *source = map(*source),
            Instruction::BranchDynamicInstanceOf { source, class, .. } => {
                *source = map(*source);
                *class = map(*class)
            }
            Instruction::Call {
                destination: dst,
                name,
                arguments,
                ..
            } => {
                *dst = map(*dst);
                *name = map(*name);
                for argument in arguments {
                    match &mut argument.source {
                        crate::ir::ArgumentSource::Value(register) => *register = map(*register),
                        crate::ir::ArgumentSource::Place(target) => place(target, &mut map),
                    }
                }
            }
            Instruction::ArrayFill { array, value, .. } => {
                *array = map(*array);
                *value = map(*value);
            }
            Instruction::ArrayPush {
                array, key, value, ..
            } => {
                *array = map(*array);
                *value = map(*value);
                if let Some(key_register) = key {
                    *key_register = map(*key_register)
                }
            }
            Instruction::IterInit {
                iterator: id,
                source: src,
                place: target,
            } => {
                *id = map(*id);
                *src = map(*src);
                if let Some(target) = target {
                    place(target, &mut map)
                }
            }
            Instruction::IterEnd(iterator) => *iterator = map(*iterator),
            Instruction::IterNext {
                iterator: id,
                key,
                value,
                ..
            } => {
                *id = map(*id);
                if let Some(key) = key {
                    *key = map(*key);
                }
                *value = map(*value)
            }
            Instruction::MatchError { subject } => *subject = map(*subject),
            Instruction::Nop
            | Instruction::Jump(_)
            | Instruction::GuardBuiltin { .. }
            | Instruction::Suppress(_)
            | Instruction::Declare(_)
            | Instruction::ReturnNull
            | Instruction::ReturnMissing => {}
        }
    }
}

fn branch_target(op: &Instruction) -> Option<usize> {
    use Instruction as I;
    Some(match op {
        I::Jump(t)
        | I::Branch { target: t, .. }
        | I::BranchNull { target: t, .. }
        | I::BranchNotNull { target: t, .. }
        | I::BranchCompare { target: t, .. }
        | I::BranchCompareInt { target: t, .. }
        | I::BranchInstanceOf { target: t, .. }
        | I::BranchDynamicInstanceOf { target: t, .. }
        | I::GuardBuiltin { call: t, .. }
        | I::IterNext { end: t, .. }
        | I::DefaultCheck { passed: t, .. }
        | I::StaticCheck { initialized: t, .. } => t.0,
        _ => return None,
    })
}

/// Pack registers from mutually exclusive arms in the same frame slots.
/// The bit for a temporary stays set from *any* mention until an explicit
/// clear. Thus even a read, a delayed argument path or a conditional write
/// conservatively reserves its slot. A clear must itself conflict with every
/// other occupied slot, including on paths where its operand was empty.
///
/// Keep registers in ascending order whenever they can coexist: unwinding
/// an interrupted expression must release its objects in the original order.
fn pack_branches(function: &mut crate::ir::Function) -> bool {
    use Instruction as I;
    let locals = function.locals.len();
    let temps = function.registers - locals;
    let code = &mut function.instructions;
    // Bound scratch space and compile time. Finally subroutines resume at
    // dynamic targets, which the ordinary branch graph does not describe.
    if !(8..=128).contains(&temps)
        || code.len() > 8192
        || function.handlers.len() > 4
        || function.handlers.iter().any(|h| h.finally.is_some())
    {
        return false;
    }
    let bit = |reg: Reg| reg.index().checked_sub(locals).map_or(0, |i| 1u128 << i);
    let mut pinned = 0;
    for handler in &function.handlers {
        pinned |= bit(handler.exception);
        for &reg in &handler.cleanup {
            pinned |= bit(reg);
        }
    }
    let mut operands = Vec::with_capacity(code.len());
    for op in code.iter_mut() {
        let mut touched = 0;
        op.map_registers(|reg| {
            touched |= bit(reg);
            reg
        });
        operands.push(touched);
    }
    let mut incoming = vec![0u128; code.len() + 1];
    let mut conflicts = [pinned; 128];
    for pass in 0..8 {
        let mut changed = false;
        for (ip, op) in code.iter().enumerate() {
            let touched = operands[ip];
            let during = incoming[ip] | touched;
            let mut bits = touched;
            while bits != 0 {
                let i = bits.trailing_zeros() as usize;
                conflicts[i] |= during;
                bits &= bits - 1;
            }
            // Catch entry may see the state before or after a failing
            // instruction. Exception and cleanup registers are never shared.
            for handler in &function.handlers {
                if (handler.start.index()..handler.end.index()).contains(&ip)
                    && let Some(target) = handler.catch
                {
                    let entry = &mut incoming[target.index()];
                    changed |= target.index() <= ip && during & !*entry != 0;
                    *entry |= during;
                }
            }
            let after = if matches!(op, I::Clear { .. }) {
                during & !touched
            } else {
                during
            };
            if let Some(target) = branch_target(op) {
                changed |= target <= ip && after & !incoming[target] != 0;
                incoming[target] |= after;
            }
            if !matches!(
                op,
                I::Jump(_)
                    | I::Return(_)
                    | I::ReturnNull
                    | I::ReturnMissing
                    | I::ReturnReference(_)
                    | I::Throw { .. }
                    | I::Exit(_)
            ) {
                incoming[ip + 1] |= after;
            }
        }
        if !changed {
            break;
        }
        if pass == 7 {
            return false;
        }
    }
    // A lower-numbered register may have been touched after a higher one.
    // Symmetrize before assigning the lowest slot above all earlier neighbors.
    for i in 0..temps {
        let mut bits = conflicts[i];
        while bits != 0 {
            conflicts[bits.trailing_zeros() as usize] |= 1u128 << i;
            bits &= bits - 1;
        }
    }
    let mut mapping = [Reg(0); 128];
    let mut slots = locals;
    for i in 0..temps {
        let mut earlier = conflicts[i] & ((1u128 << i) - 1);
        let mut next = locals;
        while earlier != 0 {
            next = next.max(mapping[earlier.trailing_zeros() as usize].index() + 1);
            earlier &= earlier - 1;
        }
        mapping[i] = Reg(next as u16);
        slots = slots.max(next + 1);
    }
    if slots >= function.registers {
        return false;
    }
    let map = |reg: Reg| reg.index().checked_sub(locals).map_or(reg, |i| mapping[i]);
    for op in code {
        op.map_registers(map);
    }
    for handler in &mut function.handlers {
        handler.exception = map(handler.exception);
        for reg in &mut handler.cleanup {
            *reg = map(*reg);
        }
    }
    function.registers = slots;
    true
}

/// Neighboring temporaries with disjoint, explicitly cleared lifetimes can
/// occupy the same slot. Keeping the map monotone preserves release order
/// even if an instruction aborts before the end of one of those lifetimes.
/// Only ranges contained in one basic block participate: on every edge the
/// shared slot is empty. Exception and generator continuations keep their
/// original allocation.
pub(crate) fn coalesce(function: &mut crate::ir::Function) {
    use Instruction as I;
    let locals = function.locals.len();
    let count = function.registers;
    if count <= locals + 1
        || function.dynamic_scope
        || function.is_generator
        || pack_branches(function)
        || !function.handlers.is_empty()
    {
        return;
    }
    let code = &mut function.instructions;
    let mut boundaries = vec![0u64; (code.len() + 1).div_ceil(64)];
    for (ip, op) in code.iter().enumerate() {
        let Some(target) = branch_target(op) else {
            continue;
        };
        for edge in [target, ip + 1] {
            boundaries[edge / 64] |= 1 << (edge % 64);
        }
    }

    let mut ranges = vec![(usize::MAX, 0, 0); count - locals];
    let mut block = 0;
    for (ip, op) in code.iter_mut().enumerate() {
        if boundaries[ip / 64] & (1 << (ip % 64)) != 0 {
            block = ip;
        }
        op.map_registers(|reg| {
            if let Some(index) = reg.index().checked_sub(locals) {
                let (first, last, last_block) = &mut ranges[index];
                *first = (*first).min(ip);
                *last = ip;
                *last_block = block;
            }
            reg
        });
    }
    let mut slots = locals;
    let mut previous_end = None;
    let mut mapping = Vec::with_capacity(ranges.len());
    for (offset, (first, last, last_block)) in ranges.into_iter().enumerate() {
        let reg = Reg((locals + offset) as u16);
        // No instruction or continuation mentions an unallocated gap.
        if first == usize::MAX {
            mapping.push(reg);
            continue;
        }
        let closed =
            first >= last_block && matches!(code[last], I::Clear { register } if register == reg);
        if !(closed && previous_end.is_some_and(|end| end < first)) {
            slots += 1;
        }
        mapping.push(Reg((slots - 1) as u16));
        previous_end = closed.then_some(last);
    }
    if slots != count {
        for op in code {
            op.map_registers(|reg| reg.index().checked_sub(locals).map_or(reg, |i| mapping[i]));
        }
        function.registers = slots;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Function, Target};

    fn load(index: u16) -> Instruction {
        Instruction::Load {
            destination: Reg(index),
            constant: 0,
        }
    }

    fn destination(function: &Function, ip: usize) -> Reg {
        let Instruction::Load { destination, .. } = function.instructions[ip] else {
            panic!("expected load");
        };
        destination
    }

    #[test]
    fn exclusive_returns_share_registers_but_keep_release_order() {
        let mut f = Function {
            registers: 8,
            instructions: vec![
                load(0),
                Instruction::Branch {
                    value: Reg(0),
                    target: Target(5),
                    when: true,
                },
                load(2),
                load(1),
                Instruction::Return(Reg(1)),
                load(3),
                load(4),
                Instruction::Return(Reg(4)),
            ],
            ..Function::default()
        };
        coalesce(&mut f);
        assert_eq!(f.registers, 3);
        assert_eq!(destination(&f, 3), destination(&f, 5));
        assert_eq!(destination(&f, 2), destination(&f, 6));
        assert!(destination(&f, 3).index() < destination(&f, 2).index());
    }

    #[test]
    fn a_backedge_keeps_the_previous_iterations_value_alive() {
        let mut f = Function {
            registers: 8,
            instructions: vec![
                load(0),
                Instruction::Clear { register: Reg(0) },
                load(1),
                Instruction::Jump(Target(0)),
            ],
            ..Function::default()
        };
        coalesce(&mut f);
        assert_ne!(destination(&f, 0), destination(&f, 2));
    }

    #[test]
    fn an_empty_clear_cannot_clobber_another_value() {
        let mut f = Function {
            registers: 8,
            instructions: vec![
                load(7),
                Instruction::Clear { register: Reg(0) },
                Instruction::Return(Reg(7)),
            ],
            ..Function::default()
        };
        coalesce(&mut f);
        let Instruction::Clear { register } = f.instructions[1] else {
            unreachable!()
        };
        assert_ne!(destination(&f, 0), register);
    }

    #[test]
    fn catch_keeps_outer_values_and_separate_exception_and_cleanup_slots() {
        let mut f = Function {
            registers: 8,
            instructions: vec![
                load(0),
                load(4),
                Instruction::Throw { source: Reg(4) },
                load(6),
                Instruction::Return(Reg(0)),
            ],
            handlers: vec![phera_bytecode::Handler {
                start: phera_bytecode::Target(1),
                end: phera_bytecode::Target(3),
                catch: Some(phera_bytecode::Target(3)),
                finally: None,
                exception: Reg(3),
                cleanup: vec![Reg(4)],
            }],
            ..Function::default()
        };
        coalesce(&mut f);
        assert_eq!(f.registers, 4);
        assert_eq!(destination(&f, 0), Reg(0));
        assert_eq!(f.handlers[0].exception, Reg(1));
        assert_eq!(f.handlers[0].cleanup, [destination(&f, 1)]);
        assert_eq!(destination(&f, 1), Reg(2));
        assert_eq!(destination(&f, 3), Reg(3));
    }

    #[test]
    fn disjoint_cleared_intervals_can_share_a_slot() {
        let mut f = Function {
            registers: 2,
            instructions: vec![
                Instruction::Load {
                    destination: Reg(0),
                    constant: 0,
                },
                Instruction::Clear { register: Reg(0) },
                Instruction::Jump(Target(3)),
                Instruction::Load {
                    destination: Reg(1),
                    constant: 0,
                },
                Instruction::Clear { register: Reg(1) },
            ],
            ..Function::default()
        };
        let mut bypass = f.clone();
        bypass.instructions.insert(1, Instruction::Jump(Target(3)));
        coalesce(&mut bypass);
        assert_eq!(bypass.registers, 2);
        coalesce(&mut f);
        assert_eq!(f.registers, 1);
        assert!(matches!(
            f.instructions[4],
            Instruction::Clear { register: Reg(0) }
        ));
    }
}
