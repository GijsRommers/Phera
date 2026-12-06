//! Generated native AOT unit `parity_cross.php`.
//! Do not edit by hand.

use phera_bytecode::{ClassBinding, ConstId, FunctionId, MethodSiteId, NameId, Reg, SymbolId};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b33: {    'b30: {    'b29: {    'b27: {    'b24: {    'b23: {    'b20: {    'b17: {    'b16: {    'b13: {    'b10: {    'b9: {    'b7: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        7 => break 'b7,
        9 => break 'b9,
        10 => break 'b10,
        13 => break 'b13,
        16 => break 'b16,
        17 => break 'b17,
        20 => break 'b20,
        23 => break 'b23,
        24 => break 'b24,
        27 => break 'b27,
        29 => break 'b29,
        30 => break 'b30,
        33 => break 'b33,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.interpret_at(3);
    }
    if let Err(exit) = ctx.clear_regs(4, &[Reg(0), Reg(1)]) { return exit; }
    return ctx.interpret_at(6);
    }
    if ctx.load_int(Reg(3), 21i64) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.call_direct_compiled(8, FunctionId(2), (Reg(3), 1), (false, Reg(0)), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(9, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.load_const(11, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.echo(12, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 14 }; }
    if ctx.load_int(Reg(3), 3i64) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.call_direct_compiled(15, FunctionId(3), (Reg(3), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(16, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 18 }; }
    if let Err(exit) = ctx.load_const(18, Reg(0), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(19, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 21 }; }
    if ctx.load_int(Reg(3), -1i64) { return CompiledExit::Destructors { ip: 22 }; }
    if let Err(exit) = ctx.call_direct_compiled(22, FunctionId(3), (Reg(3), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(23, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 25 }; }
    if let Err(exit) = ctx.load_const(25, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.echo(26, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 28 }; }
    if let Err(exit) = ctx.call_direct_compiled(28, FunctionId(4), (Reg(3), 0), (false, Reg(0)), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(29, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 31 }; }
    if let Err(exit) = ctx.load_const(31, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.echo(32, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 34 }; }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 35 }; }
    return ctx.return_at(35, Some(Reg(0)));
}

// PHP: Local::name
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(4)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

// PHP: Local::both
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b11: {    'b9: {    'b8: {    'b7: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_static_call(0, (SymbolId(3), SymbolId(4)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(1, Reg(0), super::u1::phera_aot_u1_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(2, Reg(1), ConstId(5)) { return exit; }
    }
    if let Err(exit) = ctx.concat(3, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_this(4, Reg(1)) { return exit; }
    match ctx.call_method_known(5, MethodSiteId(0), Reg(2), phera_aot_u0_f1::<G>) {
        Ok(6) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(6, Reg(1), NameId(0)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 8 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(2), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(9, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(10, Some(Reg(0)));
    }
    return ctx.return_at(11, None);
}

// PHP: use_lib
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b9: {    'b7: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_call(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), super::u1::phera_aot_u1_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(1), Reg(1), Reg(2)) { return exit; }
    match ctx.init_call(5, SymbolId(6)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(2), super::u1::phera_aot_u1_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(7, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(8, Some(Reg(1)));
    }
    return ctx.return_at(9, None);
}

// PHP: guarded
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b25: {    'b24: {    'b23: {    'b21: {    'b20: {    'b19: {    'b15: {    'b14: {    'b13: {    'b10: {    'b7: {    'b6: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        10 => break 'b10,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(7)) { return exit; }
    match ctx.init_call(1, SymbolId(7)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(2, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(3, Reg(4), super::u1::phera_aot_u1_f2::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(4, Reg(3), Reg(3), Reg(4)) { return exit; }
    return ctx.return_at(5, Some(Reg(3)));
    }
    break 'b25;
    }
    if let Err(exit) = ctx.instance_of(7, Reg(4), Reg(2), SymbolId(8)) { return exit; }
    match ctx.is_truthy(8, Reg(4)) {
        Ok(true) => { break 'b10; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b24;
    }
    if let Err(exit) = ctx.assign_take(10, Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(5), ConstId(8)) { return exit; }
    match ctx.call_method_at(12, MethodSiteId(0), Reg(6)) {
        Ok(13) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(13, Reg(1), NameId(3)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(14, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.concat(15, Reg(5), Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.load_const(16, Reg(6), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.concat(17, Reg(5), Reg(5), Reg(6)) { return exit; }
    match ctx.call_method_at(18, MethodSiteId(1), Reg(6)) {
        Ok(19) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(19, Reg(1), NameId(4)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(20, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.concat(21, Reg(5), Reg(5), Reg(6)) { return exit; }
    return ctx.return_at(22, Some(Reg(5)));
    }
    break 'b25;
    }
    return ctx.interpret_at(24);
    }
    return ctx.return_at(25, None);
}

// PHP: objects
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b33: {    'b31: {    'b30: {    'b29: {    'b28: {    'b27: {    'b26: {    'b22: {    'b21: {    'b20: {    'b16: {    'b15: {    'b14: {    'b11: {    'b10: {    'b9: {    'b7: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        20 => break 'b20,
        21 => break 'b21,
        22 => break 'b22,
        26 => break 'b26,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        31 => break 'b31,
        33 => break 'b33,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_static_call(0, (SymbolId(9), SymbolId(10)), ClassBinding::Explicit) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(2), super::u1::phera_aot_u1_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(0), Reg(2)) { return exit; }
    match ctx.init_static_call(4, (SymbolId(11), SymbolId(10)), ClassBinding::Explicit) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(5, ConstId(11)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(3), super::u1::phera_aot_u1_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(3)) { return exit; }
    match ctx.call_method_known(8, MethodSiteId(0), Reg(4), super::u1::phera_aot_u1_f8::<G>) {
        Ok(9) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(9, Reg(0), NameId(7)) {
        Ok(10) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(10, Reg(4), super::u1::phera_aot_u1_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(11, Reg(5), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(12, Reg(4), Reg(4), Reg(5)) { return exit; }
    match ctx.call_method_known(13, MethodSiteId(1), Reg(5), super::u1::phera_aot_u1_f8::<G>) {
        Ok(14) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(14, Reg(1), NameId(7)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(5), super::u1::phera_aot_u1_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(16, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(17, Reg(5), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(18, Reg(4), Reg(4), Reg(5)) { return exit; }
    match ctx.call_method_known(19, MethodSiteId(2), Reg(5), phera_aot_u0_f2::<G>) {
        Ok(20) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(20, Reg(1), NameId(8)) {
        Ok(21) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(21, Reg(5), phera_aot_u0_f2::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(22, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(23, Reg(5), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(24, Reg(4), Reg(4), Reg(5)) { return exit; }
    match ctx.new_object(25, SymbolId(11)) {
        Ok(26) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(26, Reg(5), super::u1::phera_aot_u1_f4::<G>) { return exit; }
    }
    match ctx.call_method_known(27, MethodSiteId(3), Reg(6), super::u1::phera_aot_u1_f6::<G>) {
        Ok(28) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(28, Reg(5), NameId(9)) {
        Ok(29) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 30 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(30, Reg(6), super::u1::phera_aot_u1_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(31, Reg(4), Reg(4), Reg(6)) { return exit; }
    return ctx.return_at(32, Some(Reg(4)));
    }
    return ctx.return_at(33, None);
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub const ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>)),
    (2, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>)),
    (3, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>)),
    (4, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>)),
    (5, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>)),
];
