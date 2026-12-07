//! Generated native AOT unit `parity_destructors.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, ConstId, FetchMode, FunctionId, MethodSiteId, NameId, PathId, Reg, SymbolId};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b49: {    'b46: {    'b45: {    'b44: {    'b43: {    'b42: {    'b41: {    'b40: {    'b36: {    'b35: {    'b34: {    'b30: {    'b29: {    'b28: {    'b23: {    'b20: {    'b18: {    'b16: {    'b13: {    'b12: {    'b9: {    'b7: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        7 => break 'b7,
        9 => break 'b9,
        12 => break 'b12,
        13 => break 'b13,
        16 => break 'b16,
        18 => break 'b18,
        20 => break 'b20,
        23 => break 'b23,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        34 => break 'b34,
        35 => break 'b35,
        36 => break 'b36,
        40 => break 'b40,
        41 => break 'b41,
        42 => break 'b42,
        43 => break 'b43,
        44 => break 'b44,
        45 => break 'b45,
        46 => break 'b46,
        49 => break 'b49,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    if let Err(exit) = ctx.load_const(1, Reg(8), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(2), (Reg(8), 1), (false, Reg(2)), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(3, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.load_const(5, Reg(2), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.call_direct_compiled(8, FunctionId(3), (Reg(8), 0), (false, Reg(2)), phera_aot_u0_f4::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 10 }; }
    if ctx.load_int(Reg(8), 3i64) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.call_direct_compiled(11, FunctionId(4), (Reg(8), 1), (false, Reg(2)), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(12, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.load_const(14, Reg(2), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(15, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 17 }; }
    if let Err(exit) = ctx.call_direct_compiled(17, FunctionId(5), (Reg(8), 0), (false, Reg(3)), phera_aot_u0_f6::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 19 }; }
    break 'b43;
    }
    if let Err(exit) = ctx.instance_of(20, Reg(3), Reg(2), SymbolId(4)) { return exit; }
    match ctx.is_truthy(21, Reg(3)) {
        Ok(true) => { break 'b23; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b42;
    }
    if let Err(exit) = ctx.assign_take(23, Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(24, Reg(4), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(25, Reg(5), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.concat(26, Reg(4), Reg(4), Reg(5)) { return exit; }
    match ctx.call_method_at(27, MethodSiteId(0), Reg(5)) {
        Ok(28) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(28, Reg(0), NameId(2)) {
        Ok(29) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(29, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.concat(30, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(31, Reg(5), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.concat(32, Reg(4), Reg(4), Reg(5)) { return exit; }
    match ctx.call_method_at(33, MethodSiteId(1), Reg(5)) {
        Ok(34) => {}
        Ok(36) => { break 'b36; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(34, Reg(0), NameId(3)) {
        Ok(35) => {}
        Ok(36) => { break 'b36; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(35, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.concat(36, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(37, Reg(5), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(38, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.echo(39, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(40, phera_bytecode::RegisterSet { first: Reg(4), others: 1 }) { return exit; }
    }
    break 'b43;
    }
    return ctx.interpret_at(42);
    }
    match ctx.new_object(43, SymbolId(5)) {
        Ok(44) => {}
        Ok(45) => { break 'b45; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(44, ConstId(5)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(45, Reg(4), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(46, Reg(1), Reg(4)) { return exit; }
    if let Err(exit) = ctx.load_const(47, Reg(6), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.echo(48, Reg(6)) { return exit; }
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 50 }; }
    if ctx.load_int(Reg(6), 1i64) { return CompiledExit::Destructors { ip: 51 }; }
    return ctx.return_at(51, Some(Reg(6)));
}

// PHP: Watch::__construct
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b10: {    'b9: {    'b5: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        5 => break 'b5,
        9 => break 'b9,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(4, (Reg(4), Reg(0)), PathId(1), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(5, Reg(2), Reg(2), Reg(4)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(3), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(8, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(9, phera_bytecode::RegisterSet { first: Reg(2), others: 3 }) { return exit; }
    }
    return ctx.return_at(10, None);
}

// PHP: Watch::__destruct
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b9: {    'b8: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        8 => break 'b8,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(3, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(4, Reg(0), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(5, Reg(1), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.echo(7, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(8, phera_bytecode::RegisterSet { first: Reg(0), others: 3 }) { return exit; }
    }
    return ctx.return_at(9, None);
}

// PHP: scoped
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b15: {    'b13: {    'b12: {    'b8: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        8 => break 'b8,
        12 => break 'b12,
        13 => break 'b13,
        15 => break 'b15,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(2), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(5, Reg(4), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(7, (Reg(4), Reg(1)), PathId(0), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.load_const(9, Reg(4), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(10, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.echo(11, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(12, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(13, BuiltinUnary::Strlen, Reg(3), Reg(0)) { return exit; }
    return ctx.return_at(14, Some(Reg(3)));
    }
    return ctx.return_at(15, None);
}

// PHP: replace
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b14: {    'b12: {    'b10: {    'b7: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        10 => break 'b10,
        12 => break 'b12,
        14 => break 'b14,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(0), Reg(1)) { return exit; }
    match ctx.new_object(4, SymbolId(5)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(5, ConstId(11)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(2), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(7, Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(8, Reg(2), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.echo(9, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.unset_path(11, PathId(0)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(12, Reg(2), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(13, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 15 }; }
    return ctx.return_at(15, None);
}

// PHP: nested
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b18: {    'b16: {    'b13: {    'b12: {    'b7: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        7 => break 'b7,
        12 => break 'b12,
        13 => break 'b13,
        16 => break 'b16,
        18 => break 'b18,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(2)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(2), Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.send_value(5, Reg(2)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(2), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(2)) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 9 }; }
    match ctx.compare_int_branch(9, BinaryOp::Identical, Reg(0), 0i32) {
        Ok(false) => { break 'b13; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 11 }; }
    return ctx.return_at(11, Some(Reg(4)));
    }
    break 'b13;
    }
    if ctx.load_int(Reg(5), 1i64) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.binary_int(14, BinaryOp::Subtract, Reg(9), Reg(0), 1i32) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(15, FunctionId(4), (Reg(9), 1), (false, Reg(6)), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(16, BinaryOp::Add, Reg(5), Reg(5), Reg(6)) { return exit; }
    return ctx.return_at(17, Some(Reg(5)));
    }
    return ctx.return_at(18, None);
}

// PHP: throws_with_watch
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(0), Reg(1)) { return exit; }
    match ctx.new_object(4, SymbolId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(5, ConstId(16)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(6, Reg(2)) { return exit; }
    }
    return ctx.interpret_at(7);
    }
    if let Err(exit) = ctx.clear_set(8, phera_bytecode::RegisterSet { first: Reg(2), others: 1 }) { return exit; }
    }
    return ctx.return_at(9, None);
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>)),
    (2, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>)),
    (3, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>)),
    (4, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>)),
    (5, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>)),
    (6, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>)),
];
