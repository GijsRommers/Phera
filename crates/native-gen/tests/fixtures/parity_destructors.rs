//! Generated native AOT unit `parity_destructors.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, ConstId, FetchMode, FunctionId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b46: {    'b43: {    'b42: {    'b41: {    'b40: {    'b39: {    'b38: {    'b37: {    'b33: {    'b32: {    'b31: {    'b27: {    'b26: {    'b25: {    'b22: {    'b20: {    'b18: {    'b16: {    'b13: {    'b12: {    'b9: {    'b7: {    'b4: {    'b3: {    'b1: {    'b0: {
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
        22 => break 'b22,
        25 => break 'b25,
        26 => break 'b26,
        27 => break 'b27,
        31 => break 'b31,
        32 => break 'b32,
        33 => break 'b33,
        37 => break 'b37,
        38 => break 'b38,
        39 => break 'b39,
        40 => break 'b40,
        41 => break 'b41,
        42 => break 'b42,
        43 => break 'b43,
        46 => break 'b46,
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
    break 'b40;
    }
    match ctx.instance_of_branch(20, (Reg(2), SymbolId(4)), Target(22), true) {
        Ok(21) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b39;
    }
    if let Err(exit) = ctx.assign_take(22, Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(23, Reg(4), ConstId(2)) { return exit; }
    match ctx.call_method_at(24, MethodSiteId(0), Reg(5)) {
        Ok(25) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(25, Reg(0), NameId(2)) {
        Ok(26) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(26, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.concat(27, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(28, Reg(5), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.concat(29, Reg(4), Reg(4), Reg(5)) { return exit; }
    match ctx.call_method_at(30, MethodSiteId(1), Reg(5)) {
        Ok(31) => {}
        Ok(33) => { break 'b33; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(31, Reg(0), NameId(3)) {
        Ok(32) => {}
        Ok(33) => { break 'b33; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(32, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.concat(33, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(34, Reg(5), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(35, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.echo(36, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(37, phera_bytecode::RegisterSet { first: Reg(4), others: 1 }) { return exit; }
    }
    break 'b40;
    }
    return ctx.interpret_at(39);
    }
    match ctx.new_object(40, SymbolId(5)) {
        Ok(41) => {}
        Ok(42) => { break 'b42; }
        Ok(43) => { break 'b43; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(41, ConstId(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(42, Reg(4), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(43, Reg(1), Reg(4)) { return exit; }
    if let Err(exit) = ctx.load_const(44, Reg(6), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.echo(45, Reg(6)) { return exit; }
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 47 }; }
    if ctx.load_int(Reg(6), 1i64) { return CompiledExit::Destructors { ip: 48 }; }
    return ctx.return_at(48, Some(Reg(6)));
}

// PHP: Watch::__construct
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b7: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(2, (Reg(4), Reg(0)), PathId(1), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(4)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 8 }; }
    return ctx.return_at(8, None);
}

// PHP: Watch::__destruct
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b6: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(3, Reg(1), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.echo(5, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 7 }; }
    return ctx.return_at(7, None);
}

// PHP: scoped
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b13: {    'b11: {    'b10: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(2), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(5, (Reg(4), Reg(1)), PathId(0), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.concat(6, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.load_const(7, Reg(4), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(8, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.echo(9, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(10, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(11, BuiltinUnary::Strlen, Reg(3), Reg(0)) { return exit; }
    return ctx.return_at(12, Some(Reg(3)));
    }
    return ctx.return_at(13, None);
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
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(9)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(0), Reg(1)) { return exit; }
    match ctx.new_object(4, SymbolId(5)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(5, ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(1), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(7, Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(8, Reg(1), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(9, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.unset_path(11, PathId(0)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(12, Reg(1), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.echo(13, Reg(1)) { return exit; }
    }
    return ctx.return_at(14, None);
}

// PHP: nested
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b15: {    'b13: {    'b10: {    'b9: {    'b5: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        5 => break 'b5,
        9 => break 'b9,
        10 => break 'b10,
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
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(13)) { return exit; }
    }
    if let Err(exit) = ctx.concat(2, Reg(2), Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.send_take(3, Reg(2)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(4, Reg(2), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(5, Reg(1), Reg(2)) { return exit; }
    match ctx.compare_int_branch(6, BinaryOp::Identical, Reg(0), 0i32) {
        Ok(false) => { break 'b10; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 8 }; }
    return ctx.return_at(8, Some(Reg(4)));
    }
    break 'b10;
    }
    if ctx.load_int(Reg(5), 1i64) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.binary_int(11, BinaryOp::Subtract, Reg(8), Reg(0), 1i32) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(12, FunctionId(4), (Reg(8), 1), (false, Reg(6)), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(13, BinaryOp::Add, Reg(5), Reg(5), Reg(6)) { return exit; }
    return ctx.return_at(14, Some(Reg(5)));
    }
    return ctx.return_at(15, None);
}

// PHP: throws_with_watch
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b8: {    'b7: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(14)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(0), Reg(1)) { return exit; }
    match ctx.new_object(4, SymbolId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(5, ConstId(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(6, Reg(1)) { return exit; }
    }
    return ctx.interpret_at(7);
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 9 }; }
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
