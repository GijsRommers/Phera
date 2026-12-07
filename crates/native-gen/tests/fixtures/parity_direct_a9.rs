//! Generated native AOT unit `parity_direct_a9.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, StaticId, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b7: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    return ctx.interpret_at(1);
    }
    return ctx.interpret_at(2);
    }
    if let Err(exit) = ctx.call_direct_compiled(3, FunctionId(19), (Reg(1), 0), (false, Reg(0)), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.load_const(5, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 8 }; }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 9 }; }
    return ctx.return_at(9, Some(Reg(0)));
}

// PHP: A9\Unit::toName
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f1::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(1)) { return exit; }
    match ctx.compare_branch(1, BinaryOp::Identical, Reg(0), Reg(1)) {
        Ok(false) => { break 'b4; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(2, Reg(2), ConstId(2)) { return exit; }
    return ctx.return_at(3, Some(Reg(2)));
    }
    return ctx.return_at(4, Some(Reg(0)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: A9\Unit::toName (direct form)
#[inline]
pub fn fast_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F1.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F1.give_up(); return None; }
    let value = fast_u0_f1_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F1.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f1_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(1))?; direct::set(&mut r1, value); }
    'b4: {
    if !direct::holds(BinaryOp::Identical, r0?, r1.as_ref()?)? { break 'b4; }
    { let mut value = ctx.direct_const(f, ConstId(2))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = direct::copy(r0?); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(3)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_int(Reg(0), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: A9\Stamp::rawFormat
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f4::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_path(0, Reg(3), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(1, Reg(3)) {
        Ok(false) => { break 'b3; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(4)) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(3)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: A9\Stamp::rawFormat (direct form)
#[inline]
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r0?], true)?; direct::set(&mut r3, value); }
    'b3: {
    if !direct::is_null(r3.as_ref()?) { break 'b3; }
    { let value = ctx.direct_const(f, ConstId(4))?; direct::set(&mut r3, value); }
    }
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Stamp::get
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f5::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(107, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b107: {    'b106: {    'b105: {    'b98: {    'b97: {    'b95: {    'b94: {    'b93: {    'b91: {    'b90: {    'b89: {    'b85: {    'b84: {    'b83: {    'b80: {    'b77: {    'b76: {    'b75: {    'b74: {    'b73: {    'b72: {    'b70: {    'b68: {    'b66: {    'b65: {    'b64: {    'b60: {    'b58: {    'b53: {    'b52: {    'b51: {    'b50: {    'b49: {    'b44: {    'b42: {    'b41: {    'b38: {    'b29: {    'b23: {    'b21: {    'b20: {    'b19: {    'b18: {    'b16: {    'b14: {    'b13: {    'b6: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        13 => break 'b13,
        14 => break 'b14,
        16 => break 'b16,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        23 => break 'b23,
        29 => break 'b29,
        38 => break 'b38,
        41 => break 'b41,
        42 => break 'b42,
        44 => break 'b44,
        49 => break 'b49,
        50 => break 'b50,
        51 => break 'b51,
        52 => break 'b52,
        53 => break 'b53,
        58 => break 'b58,
        60 => break 'b60,
        64 => break 'b64,
        65 => break 'b65,
        66 => break 'b66,
        68 => break 'b68,
        70 => break 'b70,
        72 => break 'b72,
        73 => break 'b73,
        74 => break 'b74,
        75 => break 'b75,
        76 => break 'b76,
        77 => break 'b77,
        80 => break 'b80,
        83 => break 'b83,
        84 => break 'b84,
        85 => break 'b85,
        89 => break 'b89,
        90 => break 'b90,
        91 => break 'b91,
        93 => break 'b93,
        94 => break 'b94,
        95 => break 'b95,
        97 => break 'b97,
        98 => break 'b98,
        105 => break 'b105,
        106 => break 'b106,
        107 => break 'b107,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.bind_static(0, Reg(1), StaticId(0), Target(3)) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(1, Reg(5), ConstId(5)) { return exit; }
    return ctx.interpret_at(2);
    }
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 3, (1, phera_aot_u0_f1::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f1::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(6), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.init_static_call(3, (SymbolId(1), SymbolId(2)), ClassBinding::Explicit) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(6), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(6, Reg(0), Reg(6)) { return exit; }
    if let Err(exit) = ctx.move_reg(7, Reg(6), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(8, Reg(7), (Reg(1), Reg(6)), PathId(0), FetchMode::Isset) { return exit; }
    match ctx.is_null(9, Reg(7)) {
        Ok(true) => { break 'b19; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.fetch_this(11, Reg(6)) { return exit; }
    match ctx.init_method_call(12, Reg(6), NameId(7)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(13, Reg(7), Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_path(14, PathId(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(7), phera_aot_u0_f7::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 17 }; }
    return ctx.return_at(17, Some(Reg(7)));
    }
    break 'b20;
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 20 }; }
    }
    match ctx.bind_static(20, Reg(2), StaticId(1), Target(23)) {
        Ok(21) => {}
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(21, Reg(8), ConstId(6)) { return exit; }
    return ctx.interpret_at(22);
    }
    if ctx.load_bool(Reg(9), true) { return CompiledExit::Destructors { ip: 24 }; }
    if ctx.load_bool(Reg(10), false) { return CompiledExit::Destructors { ip: 25 }; }
    if let Err(exit) = ctx.move_reg(25, Reg(11), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(26, Reg(12), (Reg(2), Reg(11)), PathId(2), FetchMode::Isset) { return exit; }
    match ctx.is_null(27, Reg(12)) {
        Ok(true) => { break 'b29; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(10), true) { return CompiledExit::Destructors { ip: 29 }; }
    }
    match ctx.compare_branch(29, BinaryOp::Equal, Reg(9), Reg(10)) {
        Ok(true) => { break 'b38; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(30, Reg(11), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.identical(31, Reg(10), (Reg(0), Reg(11)), false) { return exit; }
    match ctx.compare_branch(32, BinaryOp::Equal, Reg(9), Reg(10)) {
        Ok(true) => { break 'b60; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(33, Reg(11), ConstId(10)) { return exit; }
    if let Err(exit) = ctx.identical(34, Reg(10), (Reg(0), Reg(11)), false) { return exit; }
    if let Err(exit) = ctx.binary_op(35, BinaryOp::Equal, Reg(11), Reg(9), Reg(10)) { return exit; }
    match ctx.is_truthy(36, Reg(11)) {
        Ok(true) => { break 'b70; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b95;
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 39 }; }
    if let Err(exit) = ctx.fetch_this(39, Reg(10)) { return exit; }
    match ctx.init_method_call(40, Reg(10), NameId(8)) {
        Ok(41) => {}
        Ok(42) => { break 'b42; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(41, Reg(11), Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_path(42, PathId(3)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(43, Reg(11), phera_aot_u0_f4::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 45 }; }
    if let Err(exit) = ctx.assign_take(45, Reg(3), Reg(11)) { return exit; }
    match ctx.guard_builtin(46) {
        Ok(47) => {}
        Ok(50) => { break 'b50; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(47, Reg(25), Reg(3)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(48, SymbolId(4), (Reg(25), 1), Reg(13), CallResult::Used) { return exit; }
    }
    break 'b53;
    }
    match ctx.init_call(50, SymbolId(3)) {
        Ok(51) => {}
        Ok(52) => { break 'b52; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(51, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(52, Reg(13)) { return exit; }
    }
    match ctx.is_truthy(53, Reg(13)) {
        Ok(false) => { break 'b58; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 55 }; }
    if let Err(exit) = ctx.move_reg(55, Reg(14), Reg(3)) { return exit; }
    if let Err(exit) = ctx.cast(56, CastKind::Int, Reg(15), Reg(14)) { return exit; }
    return ctx.return_at(57, Some(Reg(15)));
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 59 }; }
    return ctx.return_at(59, Some(Reg(3)));
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 61 }; }
    if let Err(exit) = ctx.fetch_this(61, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(62, Reg(17), ConstId(11)) { return exit; }
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(16)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f4::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(17)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f4::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(16));
            if let Err(exit) = ctx.direct_result(63, Reg(17), value) { return exit; }
            break 'b68;
        }
    }
    match ctx.call_method_known(63, MethodSiteId(0), Reg(17), phera_aot_u0_f4::<G>) {
        Ok(64) => {}
        Ok(68) => { break 'b68; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(64, Reg(16), NameId(8)) {
        Ok(65) => {}
        Ok(66) => { break 'b66; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(65, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 67 }; }
    if let Err(exit) = ctx.call_prepared_known(67, Reg(17), phera_aot_u0_f4::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(68, BinaryOp::GreaterEqual, Reg(17), Reg(17), 12i32) { return exit; }
    return ctx.return_at(69, Some(Reg(17)));
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 71 }; }
    match ctx.new_object(71, SymbolId(5)) {
        Ok(72) => {}
        Ok(73) => { break 'b73; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(72, ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(73, Reg(19)) { return exit; }
    }
    return ctx.interpret_at(74);
    }
    if let Err(exit) = ctx.clear_set(75, phera_bytecode::RegisterSet { first: Reg(19), others: 1 }) { return exit; }
    }
    break 'b95;
    }
    if let Err(exit) = ctx.instance_of(77, Reg(19), Reg(18), SymbolId(5)) { return exit; }
    match ctx.is_truthy(78, Reg(19)) {
        Ok(true) => { break 'b80; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b94;
    }
    if let Err(exit) = ctx.assign_take(80, Reg(4), Reg(18)) { return exit; }
    if let Err(exit) = ctx.load_const(81, Reg(21), ConstId(13)) { return exit; }
    match ctx.call_method_at(82, MethodSiteId(1), Reg(22)) {
        Ok(83) => {}
        Ok(85) => { break 'b85; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(83, Reg(4), NameId(9)) {
        Ok(84) => {}
        Ok(85) => { break 'b85; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(84, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.concat(85, Reg(21), Reg(21), Reg(22)) { return exit; }
    if let Err(exit) = ctx.load_const(86, Reg(22), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.concat(87, Reg(21), Reg(21), Reg(22)) { return exit; }
    match ctx.call_method_at(88, MethodSiteId(2), Reg(22)) {
        Ok(89) => {}
        Ok(91) => { break 'b91; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(89, Reg(4), NameId(10)) {
        Ok(90) => {}
        Ok(91) => { break 'b91; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(90, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.concat(91, Reg(21), Reg(21), Reg(22)) { return exit; }
    return ctx.return_at(92, Some(Reg(21)));
    }
    break 'b95;
    }
    return ctx.interpret_at(94);
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 96 }; }
    match ctx.new_object(96, SymbolId(6)) {
        Ok(97) => {}
        Ok(98) => { break 'b98; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(97, Reg(22), ConstId(15)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(98, Reg(23), ConstId(16)) { return exit; }
    if let Err(exit) = ctx.concat(99, Reg(22), Reg(22), Reg(23)) { return exit; }
    if let Err(exit) = ctx.concat(100, Reg(22), Reg(22), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(101, Reg(23), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.concat(102, Reg(22), Reg(22), Reg(23)) { return exit; }
    if let Err(exit) = ctx.send_value(103, Reg(22)) { return exit; }
    if let Err(exit) = ctx.call_prepared(104, Reg(22)) { return exit; }
    }
    return ctx.interpret_at(105);
    }
    if let Err(exit) = ctx.clear_set(106, phera_bytecode::RegisterSet { first: Reg(22), others: 1 }) { return exit; }
    }
    return ctx.return_at(107, None);
}

pub(crate) static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: A9\Stamp::get (direct form)
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut r10: Option<Value> = None;
    let mut r11: Option<Value> = None;
    let mut r12: Option<Value> = None;
    let mut r13: Option<Value> = None;
    let mut r14: Option<Value> = None;
    let mut r15: Option<Value> = None;
    let mut r16: Option<Value> = None;
    let mut r17: Option<Value> = None;
    let mut r25: Option<Value> = None;
    let mut s3_0: Option<Value> = None;
    let mut s40_0: Option<Value> = None;
    'b3: {
    { let value = ctx.direct_static_var(f, StaticId(0))?; direct::set(&mut r1, value); }
    break 'b3;
    }
    s3_0 = Some(direct::copy(r0.as_ref()?));
    if RESTARTS_U0_F1.off() { return None; }
    { let (g, how, gc) = ctx.direct_static(f, 3, (1, phera_aot_u0_f1::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f1::<G>(ctx, g, this, gc, depth + 1, Some(s3_0.as_ref()?))?; direct::clear(&mut s3_0); direct::set(&mut r6, value); }
    { let value = direct::take(&mut r6)?; direct::set(&mut r0, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r6, value); }
    { let value = direct::index(r1.as_ref()?, r6.as_ref()?, FetchMode::Isset)?; direct::set(&mut r7, value); }
    'b19: {
    if direct::is_null(r7.as_ref()?) { break 'b19; }
    return None;
    }
    direct::clear(&mut r7);
    'b23: {
    { let value = ctx.direct_static_var(f, StaticId(1))?; direct::set(&mut r2, value); }
    break 'b23;
    }
    { let value = Value::Bool(true); direct::set(&mut r9, value); }
    { let value = Value::Bool(false); direct::set(&mut r10, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r11, value); }
    { let value = direct::index(r2.as_ref()?, r11.as_ref()?, FetchMode::Isset)?; direct::set(&mut r12, value); }
    'b29: {
    if direct::is_null(r12.as_ref()?) { break 'b29; }
    { let value = Value::Bool(true); direct::set(&mut r10, value); }
    }
    'b60: {
    'b38: {
    if direct::holds(BinaryOp::Equal, r9.as_ref()?, r10.as_ref()?)? { break 'b38; }
    { let value = ctx.direct_const(f, ConstId(9))?; direct::set(&mut r11, value); }
    { let value = Value::Bool(direct::holds(BinaryOp::Identical, r0.as_ref()?, r11.as_ref()?)?); direct::set(&mut r10, value); }
    if direct::holds(BinaryOp::Equal, r9.as_ref()?, r10.as_ref()?)? { break 'b60; }
    return None;
    }
    direct::clear(&mut r12);
    { let value = direct::copy(this?); direct::set(&mut r10, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r11, value); }
    s40_0 = Some(direct::index(r2.as_ref()?, r11.as_ref()?, FetchMode::Read)?);
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r10.as_ref()?; let g = ctx.direct_method_named(f, NameId(8), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(s40_0.as_ref()?))?; direct::clear(&mut s40_0); direct::set(&mut r11, value); }
    direct::clear(&mut r10);
    { let value = direct::take(&mut r11)?; direct::set(&mut r3, value); }
    if !ctx.direct_builtin(f, 46) { return None; }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r25, value); }
    { let value = ctx.direct_native(f, SymbolId(4), &[r25.take()])?; direct::set(&mut r13, value); }
    'b53: {
    break 'b53;
    }
    'b58: {
    if !(direct::truthy(r13.as_ref()?)) { break 'b58; }
    direct::clear(&mut r13);
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r14, value); }
    { let value = direct::cast(CastKind::Int, r14.as_ref()?)?; direct::set(&mut r15, value); }
    { let mut value = direct::take(&mut r15)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r13);
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r12);
    { let value = direct::copy(this?); direct::set(&mut r16, value); }
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set(&mut r17, value); }
    'b68: {
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r16.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r17.as_ref()?))?; direct::set(&mut r17, value); }
    break 'b68;
    }
    { let value = Value::Bool(direct::holds(BinaryOp::GreaterEqual, r17.as_ref()?, &Value::Int(12i64))?); direct::set(&mut r17, value); }
    { let mut value = direct::take(&mut r17)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Stamp::__get
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f6::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b7: {    'b6: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_this(0, Reg(1)) { return exit; }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(1, Reg(2), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(1, MethodSiteId(0), Reg(2), phera_aot_u0_f5::<G>) {
        Ok(2) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(2, Reg(1), NameId(11)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(3, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(2), phera_aot_u0_f5::<G>) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(2)));
    }
    return ctx.return_at(7, None);
}

pub(crate) static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: A9\Stamp::__get (direct form)
#[inline]
pub fn fast_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F6.give_up(); return None; }
    let value = fast_u0_f6_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    'b6: {
    if RESTARTS_U0_F5.off() { return None; }
    { let receiver = r1.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f5::<false>)?; let value = fast_u0_f5::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(direct::copy(r0?)))?; direct::set(&mut r2, value); }
    break 'b6;
    }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Stamp::isoFormat
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b19: {    'b17: {    'b15: {    'b14: {    'b13: {    'b12: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        17 => break 'b17,
        19 => break 'b19,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.inc_dec_prop_at(0, IncDec::PostIncrement, (Reg(3), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 2 }; }
    if let Err(exit) = ctx.load_const(2, Reg(2), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.load_const(3, Reg(3), ConstId(18)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(2), Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(3), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(2), Reg(2), Reg(3)) { return exit; }
    match ctx.guard_builtin(8) {
        Ok(9) => {}
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(9, Reg(5), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.move_reg(10, Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(11, SymbolId(8), (Reg(5), 2), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b17;
    }
    match ctx.init_call(13, SymbolId(7)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(14, ConstId(20)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(15, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(16, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.concat(17, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(18, Some(Reg(2)));
    }
    return ctx.return_at(19, None);
}

// PHP: A9\Stamp::call
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_this(0, Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    match ctx.dynamic_method_call(2, Reg(2), Reg(3)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_spread(3, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(4, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(5, phera_bytecode::RegisterSet { first: Reg(2), others: 1 }) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(4)));
    }
    return ctx.return_at(7, None);
}

// PHP: A9\Stamp::pad
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f9::<G>(ctx, resume); }
    'b36: {    'b35: {    'b34: {    'b26: {    'b24: {    'b23: {    'b22: {    'b21: {    'b20: {    'b19: {    'b18: {    'b17: {    'b9: {    'b7: {    'b6: {    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        26 => break 'b26,
        34 => break 'b34,
        35 => break 'b35,
        36 => break 'b36,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(1), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(1), 2i64) { return CompiledExit::Destructors { ip: 2 }; }
    }
    match ctx.guard_builtin(2) {
        Ok(3) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_this(3, Reg(3)) { return exit; }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            if let Err(exit) = ctx.direct_result(4, Reg(4), value) { return exit; }
            break 'b9;
        }
    }
    match ctx.call_method_known(4, MethodSiteId(0), Reg(4), phera_aot_u0_f5::<G>) {
        Ok(5) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(5, Reg(3), NameId(11)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(6, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(4), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.cast(9, CastKind::String, Reg(5), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(10, Reg(6), Reg(5)) { return exit; }
    if let Err(exit) = ctx.move_reg(11, Reg(7), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(12, Reg(3), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.move_reg(13, Reg(8), Reg(3)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(14, Reg(3), SymbolId(11)) { return exit; }
    if let Err(exit) = ctx.move_reg(15, Reg(9), Reg(3)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(16, SymbolId(10), (Reg(6), 4), Reg(2), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(17, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    break 'b35;
    }
    match ctx.init_call(19, SymbolId(9)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(20, Reg(3)) { return exit; }
    }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            if let Err(exit) = ctx.direct_result(21, Reg(4), value) { return exit; }
            break 'b26;
        }
    }
    match ctx.call_method_known(21, MethodSiteId(1), Reg(4), phera_aot_u0_f5::<G>) {
        Ok(22) => {}
        Ok(26) => { break 'b26; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(22, Reg(3), NameId(11)) {
        Ok(23) => {}
        Ok(24) => { break 'b24; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(23, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 25 }; }
    if let Err(exit) = ctx.call_prepared_known(25, Reg(4), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.cast(26, CastKind::String, Reg(5), Reg(4)) { return exit; }
    if let Err(exit) = ctx.send_value(27, Reg(5)) { return exit; }
    if let Err(exit) = ctx.send_local(28, Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(29, Reg(3), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.send_value(30, Reg(3)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(31, Reg(3), SymbolId(11)) { return exit; }
    if let Err(exit) = ctx.send_take(32, Reg(3)) { return exit; }
    if let Err(exit) = ctx.call_prepared(33, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 35 }; }
    }
    return ctx.return_at(35, Some(Reg(2)));
    }
    return ctx.return_at(36, None);
}

pub(crate) static RESTARTS_U0_F9: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F9: [u64; 1] = [0x400020200];

// PHP: A9\Stamp::pad (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
    if G { return CompiledExit::InterpretFrame { ip: resume }; }
    let depth = ctx.direct_depth();
    let f = ctx.direct_here();
    let called = ctx.direct_called();
    let lent = ctx.direct_lend_this();
    let this = lent.get();
    let mut refs = false;
    let mut r0: Option<Value> = ctx.framed_take(Reg(0), &mut refs);
    let mut r1: Option<Value> = ctx.framed_take(Reg(1), &mut refs);
    let mut r2: Option<Value> = ctx.framed_take(Reg(2), &mut refs);
    let mut r3: Option<Value> = ctx.framed_take(Reg(3), &mut refs);
    let mut r4: Option<Value> = ctx.framed_take(Reg(4), &mut refs);
    let mut r5: Option<Value> = ctx.framed_take(Reg(5), &mut refs);
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut r9: Option<Value> = ctx.framed_take(Reg(9), &mut refs);
    let mut r10: Option<Value> = ctx.framed_take(Reg(10), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F9.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b35: {
    'b34: {
    'b17: {
    'b9: {
    'b2: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 9 => break 'b9, 17 => break 'b17, 34 => break 'b34, _ => return None, }
    at = 0;
    if r1.is_some() { break 'b2; }
    at = 1;
    { let value = Value::Int(2i64); direct::set(&mut r1, value); }
    }
    at = 2;
    if !ctx.direct_builtin(f, 2) { return None; }
    at = 3;
    { let value = direct::copy(this?); direct::set(&mut r3, value); }
    at = 4;
    if RESTARTS_U0_F5.off() { return None; }
    { let receiver = r3.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f5::<false>)?; let value = fast_u0_f5::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(direct::copy(r0.as_ref()?)))?; direct::clear(&mut r3); direct::set(&mut r4, value); }
    break 'b9;
    }
    at = 9;
    { let value = direct::cast(CastKind::String, r4.as_ref()?)?; direct::set(&mut r5, value); }
    at = 10;
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r7, value); }
    at = 11;
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r8, value); }
    at = 12;
    { let value = ctx.direct_const(f, ConstId(21))?; direct::set(&mut r3, value); }
    at = 13;
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r9, value); }
    at = 14;
    { let value = ctx.direct_constant(f, SymbolId(11))?; direct::set(&mut r3, value); }
    at = 15;
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r10, value); }
    at = 2147483664; return None;
    }
    at = 17;
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    at = 18;
    break 'b35;
    }
    at = 34;
    direct::clear(&mut r4);
    }
    at = 35;
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { r2 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F9.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    if let Some(value) = r9 { ctx.framed_put(Reg(9), value); }
    if let Some(value) = r10 { ctx.framed_put(Reg(10), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: A9\counter
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b5: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.bind_static(0, Reg(0), StaticId(0), Target(3)) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.interpret_at(2);
    }
    if let Err(exit) = ctx.inc_dec_local(3, IncDec::PostIncrement, Reg(2), Reg(0)) { return exit; }
    return ctx.return_at(4, Some(Reg(0)));
    }
    return ctx.return_at(5, None);
}

// PHP: A9\table
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f11::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b7: {    'b6: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.bind_static(0, Reg(1), StaticId(0), Target(3)) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(22)) { return exit; }
    return ctx.interpret_at(2);
    }
    if let Err(exit) = ctx.fetch_index_at(3, Reg(4), (Reg(1), Reg(0)), PathId(0), FetchMode::Quiet) { return exit; }
    match ctx.is_null(4, Reg(4)) {
        Ok(false) => { break 'b6; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(4), -1i64) { return CompiledExit::Destructors { ip: 6 }; }
    }
    return ctx.return_at(6, Some(Reg(4)));
    }
    return ctx.return_at(7, None);
}

pub(crate) static RESTARTS_U0_F11: Restarts = Restarts::new();

// PHP: A9\table (direct form)
#[inline]
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r4: Option<Value> = None;
    'b3: {
    { let value = ctx.direct_static_var(f, StaticId(0))?; direct::set(&mut r1, value); }
    break 'b3;
    }
    { let value = direct::index(r1.as_ref()?, r0?, FetchMode::Quiet)?; direct::set(&mut r4, value); }
    'b6: {
    if !direct::is_null(r4.as_ref()?) { break 'b6; }
    { let value = Value::Int(-1i64); direct::set(&mut r4, value); }
    }
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\recursive_static
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f12::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(13, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b13: {    'b11: {    'b10: {    'b6: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.bind_static(0, Reg(1), StaticId(0), Target(3)) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_null(Reg(2)) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.interpret_at(2);
    }
    match ctx.compare_int_branch(3, BinaryOp::Greater, Reg(0), 0i32) {
        Ok(false) => { break 'b11; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.binary_int(4, BinaryOp::Subtract, Reg(5), Reg(0), 1i32) { return exit; }
    'c5: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(5, Reg(3), value) { return exit; }
            break 'c5;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(5, FunctionId(11), (Reg(5), 1), (false, Reg(3)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.load_const(6, Reg(4), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.concat(8, Reg(3), Reg(3), Reg(0)) { return exit; }
    return ctx.return_at(9, Some(Reg(3)));
    }
    break 'b11;
    }
    if let Err(exit) = ctx.load_const(11, Reg(4), ConstId(25)) { return exit; }
    return ctx.return_at(12, Some(Reg(4)));
    }
    return ctx.return_at(13, None);
}

pub(crate) static RESTARTS_U0_F12: Restarts = Restarts::new();

// PHP: A9\recursive_static (direct form)
#[inline]
pub fn fast_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F12.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F12.give_up(); return None; }
    let value = fast_u0_f12_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F12.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f12_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    'b3: {
    { let value = ctx.direct_static_var(f, StaticId(0))?; direct::set(&mut r1, value); }
    break 'b3;
    }
    'b11: {
    if !direct::holds(BinaryOp::Greater, r0?, &Value::Int(0i64))? { break 'b11; }
    { let value = direct::binary(BinaryOp::Subtract, r0?, &Value::Int(1i64))?; direct::set(&mut r5, value); }
    if RESTARTS_U0_F12.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>)?; let value = fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r5.as_ref()?))?; direct::clear(&mut r5); direct::set(&mut r3, value); }
    { let value = ctx.direct_const(f, ConstId(24))?; direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r0?)?; direct::set(&mut r3, value); }
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(25))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\normalize
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b14: {    'b12: {    'b8: {    'b7: {    'b6: {    'b5: {    'b0: {
    match resume {
        0 => break 'b0,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        12 => break 'b12,
        14 => break 'b14,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(3), ConstId(26)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(4), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.move_reg(3, Reg(5), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(4, SymbolId(14), (Reg(3), 3), Reg(1), CallResult::Used) { return exit; }
    }
    break 'b12;
    }
    match ctx.init_call(6, SymbolId(13)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(7, ConstId(26)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(8, Reg(2), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.send_value(9, Reg(2)) { return exit; }
    if let Err(exit) = ctx.send_local(10, Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_prepared(11, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(12, Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(13, Some(Reg(0)));
    }
    return ctx.return_at(14, None);
}

// PHP: A9\spread_sum
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(1, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(16), (Reg(2), 1), Reg(1), CallResult::Used) { return exit; }
    }
    break 'b7;
    }
    match ctx.init_call(4, SymbolId(15)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(5, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(6, Reg(1)) { return exit; }
    }
    return ctx.return_at(7, Some(Reg(1)));
    }
    return ctx.return_at(8, None);
}

// PHP: A9\spread
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_call(0, SymbolId(17)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_spread(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f14::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

// PHP: A9\Forwarder::__call
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f16::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(15, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b15: {    'b11: {    'b9: {    'b8: {    'b7: {    'b6: {    'b0: {
    match resume {
        0 => break 'b0,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        15 => break 'b15,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.concat(1, Reg(2), Reg(0), Reg(3)) { return exit; }
    match ctx.guard_builtin(2) {
        Ok(3) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(3, Reg(5), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.move_reg(4, Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(5, SymbolId(8), (Reg(5), 2), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b11;
    }
    match ctx.init_call(7, SymbolId(7)) {
        Ok(8) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(8, ConstId(20)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(9, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(10, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.concat(11, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(12, Reg(3), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.concat(13, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(14, Some(Reg(2)));
    }
    return ctx.return_at(15, None);
}

pub(crate) static RESTARTS_U0_F16: Restarts = Restarts::new();

// PHP: A9\Forwarder::__call (direct form)
#[inline]
pub fn fast_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F16.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F16.give_up(); return None; }
    let value = fast_u0_f16_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F16.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f16_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(28))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r0?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    if !ctx.direct_builtin(f, 2) { return None; }
    { let value = ctx.direct_const(f, ConstId(20))?; direct::set(&mut r5, value); }
    { let value = direct::copy(r1?); direct::set(&mut r6, value); }
    { let value = ctx.direct_native(f, SymbolId(8), &[r5.take(), r6.take()])?; direct::set(&mut r3, value); }
    'b11: {
    break 'b11;
    }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(19))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Forwarder::viaDynamic
pub fn phera_aot_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_this(0, Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    match ctx.dynamic_method_call(2, Reg(2), Reg(3)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_spread(3, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(4, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(5, phera_bytecode::RegisterSet { first: Reg(2), others: 1 }) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(4)));
    }
    return ctx.return_at(7, None);
}

// PHP: A9\Forwarder::secret
pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f18::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b0: {
    match resume {
        0 => break 'b0,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(2), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(3), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(30)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(2), Reg(2), Reg(1)) { return exit; }
    return ctx.return_at(7, Some(Reg(2)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F18: Restarts = Restarts::new();

// PHP: A9\Forwarder::secret (direct form)
#[inline]
pub fn fast_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F18.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F18.give_up(); return None; }
    let value = fast_u0_f18_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F18.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f18_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(15))?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(29))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r0?)?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(30))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r1?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Forwarder::callSecret
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(1), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.fetch_this(1, Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(2, Reg(3), Reg(1)) { return exit; }
    match ctx.dynamic_method_call(3, Reg(2), Reg(3)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_spread(4, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(5, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(6, phera_bytecode::RegisterSet { first: Reg(2), others: 1 }) { return exit; }
    }
    return ctx.return_at(7, Some(Reg(4)));
    }
    return ctx.return_at(8, None);
}

// PHP: A9\run
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b393: {    'b390: {    'b389: {    'b387: {    'b386: {    'b385: {    'b382: {    'b381: {    'b379: {    'b376: {    'b375: {    'b374: {    'b373: {    'b371: {    'b368: {    'b367: {    'b366: {    'b365: {    'b364: {    'b360: {    'b357: {    'b355: {    'b353: {    'b352: {    'b351: {    'b347: {    'b344: {    'b343: {    'b342: {    'b341: {    'b340: {    'b337: {    'b334: {    'b333: {    'b331: {    'b330: {    'b329: {    'b325: {    'b324: {    'b323: {    'b322: {    'b320: {    'b317: {    'b316: {    'b315: {    'b314: {    'b312: {    'b309: {    'b306: {    'b304: {    'b301: {    'b300: {    'b298: {    'b297: {    'b295: {    'b292: {    'b291: {    'b290: {    'b289: {    'b287: {    'b284: {    'b283: {    'b282: {    'b281: {    'b280: {    'b276: {    'b273: {    'b271: {    'b268: {    'b265: {    'b262: {    'b261: {    'b259: {    'b258: {    'b257: {    'b253: {    'b250: {    'b249: {    'b247: {    'b246: {    'b245: {    'b241: {    'b238: {    'b237: {    'b235: {    'b231: {    'b230: {    'b229: {    'b228: {    'b223: {    'b220: {    'b219: {    'b216: {    'b213: {    'b212: {    'b209: {    'b207: {    'b204: {    'b203: {    'b200: {    'b197: {    'b196: {    'b194: {    'b190: {    'b187: {    'b186: {    'b183: {    'b180: {    'b179: {    'b176: {    'b173: {    'b170: {    'b169: {    'b165: {    'b162: {    'b160: {    'b158: {    'b151: {    'b148: {    'b147: {    'b145: {    'b144: {    'b142: {    'b141: {    'b139: {    'b136: {    'b135: {    'b134: {    'b133: {    'b130: {    'b128: {    'b126: {    'b125: {    'b124: {    'b118: {    'b116: {    'b115: {    'b111: {    'b108: {    'b107: {    'b106: {    'b105: {    'b103: {    'b100: {    'b99: {    'b98: {    'b97: {    'b95: {    'b92: {    'b91: {    'b90: {    'b89: {    'b87: {    'b84: {    'b83: {    'b82: {    'b81: {    'b80: {    'b76: {    'b73: {    'b71: {    'b70: {    'b69: {    'b68: {    'b65: {    'b62: {    'b61: {    'b59: {    'b58: {    'b57: {    'b53: {    'b50: {    'b49: {    'b47: {    'b46: {    'b45: {    'b41: {    'b38: {    'b35: {    'b34: {    'b30: {    'b29: {    'b28: {    'b27: {    'b24: {    'b23: {    'b22: {    'b15: {    'b13: {    'b11: {    'b10: {    'b9: {    'b8: {    'b7: {    'b5: {    'b2: {    'b1: {    'b0: {
    match state {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        5 => break 'b5,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        13 => break 'b13,
        15 => break 'b15,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        34 => break 'b34,
        35 => break 'b35,
        38 => break 'b38,
        41 => break 'b41,
        45 => break 'b45,
        46 => break 'b46,
        47 => break 'b47,
        49 => break 'b49,
        50 => break 'b50,
        53 => break 'b53,
        57 => break 'b57,
        58 => break 'b58,
        59 => break 'b59,
        61 => break 'b61,
        62 => break 'b62,
        65 => break 'b65,
        68 => break 'b68,
        69 => break 'b69,
        70 => break 'b70,
        71 => break 'b71,
        73 => break 'b73,
        76 => break 'b76,
        80 => break 'b80,
        81 => break 'b81,
        82 => break 'b82,
        83 => break 'b83,
        84 => break 'b84,
        87 => break 'b87,
        89 => break 'b89,
        90 => break 'b90,
        91 => break 'b91,
        92 => break 'b92,
        95 => break 'b95,
        97 => break 'b97,
        98 => break 'b98,
        99 => break 'b99,
        100 => break 'b100,
        103 => break 'b103,
        105 => break 'b105,
        106 => break 'b106,
        107 => break 'b107,
        108 => break 'b108,
        111 => break 'b111,
        115 => break 'b115,
        116 => break 'b116,
        118 => break 'b118,
        124 => break 'b124,
        125 => break 'b125,
        126 => break 'b126,
        128 => break 'b128,
        130 => break 'b130,
        133 => break 'b133,
        134 => break 'b134,
        135 => break 'b135,
        136 => break 'b136,
        139 => break 'b139,
        141 => break 'b141,
        142 => break 'b142,
        144 => break 'b144,
        145 => break 'b145,
        147 => break 'b147,
        148 => break 'b148,
        151 => break 'b151,
        158 => break 'b158,
        160 => break 'b160,
        162 => break 'b162,
        165 => break 'b165,
        169 => break 'b169,
        170 => break 'b170,
        173 => break 'b173,
        176 => break 'b176,
        179 => break 'b179,
        180 => break 'b180,
        183 => break 'b183,
        186 => break 'b186,
        187 => break 'b187,
        190 => break 'b190,
        194 => break 'b194,
        196 => break 'b196,
        197 => break 'b197,
        200 => break 'b200,
        203 => break 'b203,
        204 => break 'b204,
        207 => break 'b207,
        209 => break 'b209,
        212 => break 'b212,
        213 => break 'b213,
        216 => break 'b216,
        219 => break 'b219,
        220 => break 'b220,
        223 => break 'b223,
        228 => break 'b228,
        229 => break 'b229,
        230 => break 'b230,
        231 => break 'b231,
        235 => break 'b235,
        237 => break 'b237,
        238 => break 'b238,
        241 => break 'b241,
        245 => break 'b245,
        246 => break 'b246,
        247 => break 'b247,
        249 => break 'b249,
        250 => break 'b250,
        253 => break 'b253,
        257 => break 'b257,
        258 => break 'b258,
        259 => break 'b259,
        261 => break 'b261,
        262 => break 'b262,
        265 => break 'b265,
        268 => break 'b268,
        271 => break 'b271,
        273 => break 'b273,
        276 => break 'b276,
        280 => break 'b280,
        281 => break 'b281,
        282 => break 'b282,
        283 => break 'b283,
        284 => break 'b284,
        287 => break 'b287,
        289 => break 'b289,
        290 => break 'b290,
        291 => break 'b291,
        292 => break 'b292,
        295 => break 'b295,
        297 => break 'b297,
        298 => break 'b298,
        300 => break 'b300,
        301 => break 'b301,
        304 => break 'b304,
        306 => break 'b306,
        309 => break 'b309,
        312 => break 'b312,
        314 => break 'b314,
        315 => break 'b315,
        316 => break 'b316,
        317 => break 'b317,
        320 => break 'b320,
        322 => break 'b322,
        323 => break 'b323,
        324 => break 'b324,
        325 => break 'b325,
        329 => break 'b329,
        330 => break 'b330,
        331 => break 'b331,
        333 => break 'b333,
        334 => break 'b334,
        337 => break 'b337,
        340 => break 'b340,
        341 => break 'b341,
        342 => break 'b342,
        343 => break 'b343,
        344 => break 'b344,
        347 => break 'b347,
        351 => break 'b351,
        352 => break 'b352,
        353 => break 'b353,
        355 => break 'b355,
        357 => break 'b357,
        360 => break 'b360,
        364 => break 'b364,
        365 => break 'b365,
        366 => break 'b366,
        367 => break 'b367,
        368 => break 'b368,
        371 => break 'b371,
        373 => break 'b373,
        374 => break 'b374,
        375 => break 'b375,
        376 => break 'b376,
        379 => break 'b379,
        381 => break 'b381,
        382 => break 'b382,
        385 => break 'b385,
        386 => break 'b386,
        387 => break 'b387,
        389 => break 'b389,
        390 => break 'b390,
        393 => break 'b393,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    match ctx.new_object(0, SymbolId(18)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(1, Reg(9)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(2, Reg(0), Reg(9)) { return exit; }
    if let Err(exit) = ctx.load_const(3, Reg(10), ConstId(32)) { return exit; }
    if let Err(exit) = ctx.iter_start(4, IterId(11), Reg(10)) { return exit; }
    }
    match ctx.iter_next(5, IterId(11), Reg(1), Target(15)) {
        Ok(6) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    match ctx.init_call(6, SymbolId(19)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(7, Reg(12), value) { return exit; }
            break 'b11;
        }
    }
    match ctx.call_method_known(7, MethodSiteId(0), Reg(12), phera_aot_u0_f5::<G>) {
        Ok(8) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(8, Reg(0), NameId(11)) {
        Ok(9) => {}
        Ok(10) => { break 'b10; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(9, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(10, Reg(12), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(11, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared(12, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 14 }; }
    if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(15, IterId(11)) { return exit; }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 17 }; }
    if ctx.load_int(Reg(12), 0i64) { return CompiledExit::Destructors { ip: 18 }; }
    if let Err(exit) = ctx.assign_reg(18, Reg(2), Reg(12)) { return exit; }
    if ctx.load_int(Reg(13), 0i64) { return CompiledExit::Destructors { ip: 20 }; }
    if let Err(exit) = ctx.assign_reg(20, Reg(3), Reg(13)) { return exit; }
    break 'b35;
    }
    if let Err(exit) = ctx.fetch_prop_at(22, (Reg(14), Reg(0)), PathId(0), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(23, (Reg(15), Reg(0)), PathId(1), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(24, BinaryOp::Add, Reg(14), Reg(14), Reg(15)) { return exit; }
    if let Err(exit) = ctx.load_const(25, Reg(15), ConstId(33)) { return exit; }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(26, Reg(15), value) { return exit; }
            break 'b30;
        }
    }
    match ctx.call_method_known(26, MethodSiteId(1), Reg(15), phera_aot_u0_f5::<G>) {
        Ok(27) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(27, Reg(0), NameId(11)) {
        Ok(28) => {}
        Ok(29) => { break 'b29; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(28, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(29, Reg(15), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(30, BinaryOp::Add, Reg(14), Reg(14), Reg(15)) { return exit; }
    if let Err(exit) = ctx.assign_op(31, BinaryOp::Add, (Reg(2), Reg(14)), false) { return exit; }
    if let Err(exit) = ctx.move_reg(32, Reg(15), Reg(2)) { return exit; }
    if let Err(exit) = ctx.clear_set(33, phera_bytecode::RegisterSet { first: Reg(14), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(34, IncDec::PostIncrement, Reg(16), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(35, BinaryOp::Less, Reg(3), 300i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(22) { return exit; } state = 22; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(36, Reg(17), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(37, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 39 }; }
    if let Err(exit) = ctx.load_const(39, Reg(17), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(40, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 42 }; }
    if let Err(exit) = ctx.load_const(42, Reg(17), ConstId(35)) { return exit; }
    if ctx.load_int(Reg(44), 4i64) { return CompiledExit::Destructors { ip: 44 }; }
    match ctx.call_method_known(44, MethodSiteId(2), Reg(17), phera_aot_u0_f9::<G>) {
        Ok(45) => {}
        Ok(49) => { break 'b49; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(45, Reg(0), NameId(37)) {
        Ok(46) => {}
        Ok(47) => { break 'b47; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(46, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(47, Reg(44)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(48, Reg(17), phera_aot_u0_f9::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(49, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Err(exit) = ctx.load_const(51, Reg(17), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(52, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 54 }; }
    if let Err(exit) = ctx.load_const(54, Reg(17), ConstId(37)) { return exit; }
    if ctx.load_int(Reg(45), 5i64) { return CompiledExit::Destructors { ip: 56 }; }
    match ctx.call_method_known(56, MethodSiteId(3), Reg(17), phera_aot_u0_f9::<G>) {
        Ok(57) => {}
        Ok(61) => { break 'b61; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(57, Reg(0), NameId(37)) {
        Ok(58) => {}
        Ok(59) => { break 'b59; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(58, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(59, Reg(45)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(60, Reg(17), phera_aot_u0_f9::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(61, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.load_const(63, Reg(17), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(64, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 66 }; }
    if let Err(exit) = ctx.load_const(66, Reg(18), ConstId(38)) { return exit; }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(18)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(67, Reg(18), value) { return exit; }
            break 'b71;
        }
    }
    match ctx.call_method_known(67, MethodSiteId(4), Reg(18), phera_aot_u0_f5::<G>) {
        Ok(68) => {}
        Ok(71) => { break 'b71; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(68, Reg(0), NameId(11)) {
        Ok(69) => {}
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(69, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(70, Reg(18), phera_aot_u0_f5::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 72 }; }
    break 'b134;
    }
    if let Err(exit) = ctx.instance_of(73, Reg(18), Reg(17), SymbolId(6)) { return exit; }
    match ctx.is_truthy(74, Reg(18)) {
        Ok(true) => { break 'b76; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b133;
    }
    if let Err(exit) = ctx.assign_take(76, Reg(4), Reg(17)) { return exit; }
    match ctx.guard_builtin(77) {
        Ok(78) => {}
        Ok(80) => { break 'b80; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(78, BuiltinUnary::GetClass, Reg(19), Reg(4)) { return exit; }
    break 'b83;
    }
    match ctx.init_call(80, SymbolId(20)) {
        Ok(81) => {}
        Ok(82) => { break 'b82; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(81, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(82, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.echo(83, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 85 }; }
    if let Err(exit) = ctx.load_const(85, Reg(19), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.echo(86, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 88 }; }
    match ctx.call_method_at(88, MethodSiteId(5), Reg(19)) {
        Ok(89) => {}
        Ok(91) => { break 'b91; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(89, Reg(4), NameId(9)) {
        Ok(90) => {}
        Ok(91) => { break 'b91; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(90, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.echo(91, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 93 }; }
    if let Err(exit) = ctx.load_const(93, Reg(19), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.echo(94, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 96 }; }
    match ctx.call_method_at(96, MethodSiteId(6), Reg(19)) {
        Ok(97) => {}
        Ok(99) => { break 'b99; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(97, Reg(4), NameId(10)) {
        Ok(98) => {}
        Ok(99) => { break 'b99; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(98, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.echo(99, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 101 }; }
    if let Err(exit) = ctx.load_const(101, Reg(19), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(102, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 104 }; }
    match ctx.call_method_at(104, MethodSiteId(7), Reg(19)) {
        Ok(105) => {}
        Ok(107) => { break 'b107; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(105, Reg(4), NameId(38)) {
        Ok(106) => {}
        Ok(107) => { break 'b107; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(106, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(107, IterId(20), Reg(19)) { return exit; }
    }
    match ctx.iter_next(108, IterId(20), Reg(5), Target(130)) {
        Ok(109) => {}
        Ok(130) => { break 'b130; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(109, Reg(21), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.echo(110, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 112 }; }
    if let Err(exit) = ctx.load_const(112, Reg(21), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(113, Reg(22), (Reg(5), Reg(21)), PathId(2), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(114, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(115, phera_bytecode::RegisterSet { first: Reg(21), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(116, Reg(21), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.echo(117, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 119 }; }
    if let Err(exit) = ctx.load_const(119, Reg(21), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(120, Reg(22), (Reg(5), Reg(21)), PathId(3), FetchMode::Quiet) { return exit; }
    match ctx.is_null(121, Reg(22)) {
        Ok(false) => { break 'b124; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(122, Reg(23), ConstId(45)) { return exit; }
    if let Err(exit) = ctx.move_reg(123, Reg(22), Reg(23)) { return exit; }
    }
    if let Err(exit) = ctx.echo(124, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(125, phera_bytecode::RegisterSet { first: Reg(21), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(126, Reg(21), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(127, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 129 }; }
    if let Some(exit) = ctx.check_yield(108) { return exit; } state = 108; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(130, IterId(20)) { return exit; }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 132 }; }
    break 'b134;
    }
    return ctx.interpret_at(133);
    }
    if let Err(exit) = ctx.fetch_prop_at(134, (Reg(21), Reg(0)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(135, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 137 }; }
    if let Err(exit) = ctx.load_const(137, Reg(21), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(138, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 140 }; }
    if let Err(exit) = ctx.call_direct_compiled(140, FunctionId(9), (Reg(41), 0), (false, Reg(21)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(141, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 143 }; }
    if let Err(exit) = ctx.call_direct_compiled(143, FunctionId(9), (Reg(41), 0), (false, Reg(21)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(144, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 146 }; }
    if let Err(exit) = ctx.call_direct_compiled(146, FunctionId(9), (Reg(41), 0), (false, Reg(21)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(147, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 149 }; }
    if let Err(exit) = ctx.load_const(149, Reg(21), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(150, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 152 }; }
    if ctx.load_int(Reg(21), 0i64) { return CompiledExit::Destructors { ip: 153 }; }
    if let Err(exit) = ctx.assign_reg(153, Reg(6), Reg(21)) { return exit; }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 155 }; }
    if ctx.load_int(Reg(24), 0i64) { return CompiledExit::Destructors { ip: 156 }; }
    if let Err(exit) = ctx.assign_reg(156, Reg(3), Reg(24)) { return exit; }
    break 'b170;
    }
    if let Err(exit) = ctx.load_const(158, Reg(41), ConstId(46)) { return exit; }
    'c159: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(41)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(41));
            if let Err(exit) = ctx.direct_result(159, Reg(25), value) { return exit; }
            break 'c159;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(159, FunctionId(10), (Reg(41), 1), (false, Reg(25)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.load_const(160, Reg(41), ConstId(47)) { return exit; }
    'c161: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(41)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(41));
            if let Err(exit) = ctx.direct_result(161, Reg(26), value) { return exit; }
            break 'c161;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(161, FunctionId(10), (Reg(41), 1), (false, Reg(26)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(162, BinaryOp::Add, Reg(25), Reg(25), Reg(26)) { return exit; }
    if let Err(exit) = ctx.load_const(163, Reg(41), ConstId(48)) { return exit; }
    'c164: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(41)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(41));
            if let Err(exit) = ctx.direct_result(164, Reg(26), value) { return exit; }
            break 'c164;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(164, FunctionId(10), (Reg(41), 1), (false, Reg(26)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(165, BinaryOp::Add, Reg(25), Reg(25), Reg(26)) { return exit; }
    if let Err(exit) = ctx.assign_op(166, BinaryOp::Add, (Reg(6), Reg(25)), false) { return exit; }
    if let Err(exit) = ctx.move_reg(167, Reg(26), Reg(6)) { return exit; }
    if let Err(exit) = ctx.clear_set(168, phera_bytecode::RegisterSet { first: Reg(25), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(169, IncDec::PostIncrement, Reg(27), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(170, BinaryOp::Less, Reg(3), 200i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(158) { return exit; } state = 158; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(171, Reg(28), Reg(6)) { return exit; }
    if let Err(exit) = ctx.echo(172, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 174 }; }
    if let Err(exit) = ctx.load_const(174, Reg(28), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(175, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 177 }; }
    if ctx.load_int(Reg(41), 3i64) { return CompiledExit::Destructors { ip: 178 }; }
    'c178: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(41)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(41));
            if let Err(exit) = ctx.direct_result(178, Reg(28), value) { return exit; }
            break 'c178;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(178, FunctionId(11), (Reg(41), 1), (false, Reg(28)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(179, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 181 }; }
    if let Err(exit) = ctx.load_const(181, Reg(28), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(182, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 184 }; }
    if ctx.load_int(Reg(41), 1i64) { return CompiledExit::Destructors { ip: 185 }; }
    'c185: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(41)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(41));
            if let Err(exit) = ctx.direct_result(185, Reg(28), value) { return exit; }
            break 'c185;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(185, FunctionId(11), (Reg(41), 1), (false, Reg(28)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(186, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 188 }; }
    if let Err(exit) = ctx.load_const(188, Reg(28), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(189, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 191 }; }
    if ctx.load_int(Reg(28), 0i64) { return CompiledExit::Destructors { ip: 192 }; }
    if let Err(exit) = ctx.assign_reg(192, Reg(3), Reg(28)) { return exit; }
    break 'b209;
    }
    if let Err(exit) = ctx.load_const(194, Reg(41), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(195, FunctionId(12), (Reg(41), 1), (false, Reg(29)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(196, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 198 }; }
    if let Err(exit) = ctx.load_const(198, Reg(29), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(199, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 201 }; }
    if let Err(exit) = ctx.load_const(201, Reg(41), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(202, FunctionId(12), (Reg(41), 1), (false, Reg(29)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(203, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 205 }; }
    if let Err(exit) = ctx.load_const(205, Reg(29), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(206, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 208 }; }
    if let Err(exit) = ctx.inc_dec_local(208, IncDec::PostIncrement, Reg(30), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(209, BinaryOp::Less, Reg(3), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(194) { return exit; } state = 194; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(210, Reg(41), ConstId(51)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(211, FunctionId(14), (Reg(41), 1), (false, Reg(31)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(212, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 214 }; }
    if let Err(exit) = ctx.load_const(214, Reg(31), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(215, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 217 }; }
    if let Err(exit) = ctx.load_const(217, Reg(41), ConstId(52)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(218, FunctionId(14), (Reg(41), 1), (false, Reg(31)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(219, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 221 }; }
    if let Err(exit) = ctx.load_const(221, Reg(31), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(222, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 224 }; }
    match ctx.guard_builtin(224) {
        Ok(225) => {}
        Ok(229) => { break 'b229; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(42), 1i64) { return CompiledExit::Destructors { ip: 226 }; }
    if ctx.load_int(Reg(43), 10i64) { return CompiledExit::Destructors { ip: 227 }; }
    if let Err(exit) = ctx.call_native_direct(227, SymbolId(26), (Reg(42), 2), Reg(31), CallResult::Used) { return exit; }
    }
    break 'b235;
    }
    match ctx.init_call(229, SymbolId(25)) {
        Ok(230) => {}
        Ok(231) => { break 'b231; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(32), 1i64) { return CompiledExit::Destructors { ip: 231 }; }
    }
    if let Err(exit) = ctx.send_value(231, Reg(32)) { return exit; }
    if ctx.load_int(Reg(32), 10i64) { return CompiledExit::Destructors { ip: 233 }; }
    if let Err(exit) = ctx.send_value(233, Reg(32)) { return exit; }
    if let Err(exit) = ctx.call_prepared(234, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(235, Reg(41), Reg(31)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(236, FunctionId(14), (Reg(41), 1), (false, Reg(31)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(237, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 239 }; }
    if let Err(exit) = ctx.load_const(239, Reg(31), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(240, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 242 }; }
    if let Err(exit) = ctx.load_const(242, Reg(31), ConstId(53)) { return exit; }
    if let Err(exit) = ctx.load_const(243, Reg(46), ConstId(54)) { return exit; }
    match ctx.call_method_known(244, MethodSiteId(8), Reg(31), phera_aot_u0_f8::<G>) {
        Ok(245) => {}
        Ok(249) => { break 'b249; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(245, Reg(0), NameId(39)) {
        Ok(246) => {}
        Ok(247) => { break 'b247; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(246, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(247, Reg(46)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(248, Reg(31), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(249, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 251 }; }
    if let Err(exit) = ctx.load_const(251, Reg(31), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(252, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 254 }; }
    if let Err(exit) = ctx.load_const(254, Reg(31), ConstId(55)) { return exit; }
    if let Err(exit) = ctx.load_const(255, Reg(47), ConstId(56)) { return exit; }
    match ctx.call_method_known(256, MethodSiteId(9), Reg(31), phera_aot_u0_f8::<G>) {
        Ok(257) => {}
        Ok(261) => { break 'b261; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(257, Reg(0), NameId(39)) {
        Ok(258) => {}
        Ok(259) => { break 'b259; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(258, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(259, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(260, Reg(31), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(261, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 263 }; }
    if let Err(exit) = ctx.load_const(263, Reg(31), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(264, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 266 }; }
    if let Err(exit) = ctx.load_const(266, Reg(41), ConstId(57)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(267, FunctionId(14), (Reg(41), 1), (false, Reg(32)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 269 }; }
    if let Err(exit) = ctx.load_const(269, Reg(32), ConstId(58)) { return exit; }
    if let Err(exit) = ctx.echo(270, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 272 }; }
    break 'b298;
    }
    if let Err(exit) = ctx.instance_of(273, Reg(32), Reg(31), SymbolId(27)) { return exit; }
    match ctx.is_truthy(274, Reg(32)) {
        Ok(true) => { break 'b276; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b297;
    }
    if let Err(exit) = ctx.assign_take(276, Reg(4), Reg(31)) { return exit; }
    match ctx.guard_builtin(277) {
        Ok(278) => {}
        Ok(280) => { break 'b280; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(278, BuiltinUnary::GetClass, Reg(33), Reg(4)) { return exit; }
    break 'b283;
    }
    match ctx.init_call(280, SymbolId(20)) {
        Ok(281) => {}
        Ok(282) => { break 'b282; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(281, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(282, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(283, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 285 }; }
    if let Err(exit) = ctx.load_const(285, Reg(33), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.echo(286, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 288 }; }
    match ctx.call_method_at(288, MethodSiteId(10), Reg(33)) {
        Ok(289) => {}
        Ok(291) => { break 'b291; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(289, Reg(4), NameId(9)) {
        Ok(290) => {}
        Ok(291) => { break 'b291; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(290, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(291, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 293 }; }
    if let Err(exit) = ctx.load_const(293, Reg(33), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(294, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 296 }; }
    break 'b298;
    }
    return ctx.interpret_at(297);
    }
    if let Err(exit) = ctx.load_const(298, Reg(41), ConstId(59)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(299, FunctionId(14), (Reg(41), 1), (false, Reg(34)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(300, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 302 }; }
    if let Err(exit) = ctx.load_const(302, Reg(34), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(303, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 305 }; }
    break 'b323;
    }
    if let Err(exit) = ctx.instance_of(306, Reg(34), Reg(33), SymbolId(28)) { return exit; }
    match ctx.is_truthy(307, Reg(34)) {
        Ok(true) => { break 'b309; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b322;
    }
    if let Err(exit) = ctx.assign_take(309, Reg(4), Reg(33)) { return exit; }
    if let Err(exit) = ctx.load_const(310, Reg(35), ConstId(60)) { return exit; }
    if let Err(exit) = ctx.echo(311, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 313 }; }
    match ctx.call_method_at(313, MethodSiteId(11), Reg(35)) {
        Ok(314) => {}
        Ok(316) => { break 'b316; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(314, Reg(4), NameId(9)) {
        Ok(315) => {}
        Ok(316) => { break 'b316; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(315, Reg(35)) { return exit; }
    }
    if let Err(exit) = ctx.echo(316, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 318 }; }
    if let Err(exit) = ctx.load_const(318, Reg(35), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(319, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 321 }; }
    break 'b323;
    }
    return ctx.interpret_at(322);
    }
    match ctx.new_object(323, SymbolId(29)) {
        Ok(324) => {}
        Ok(325) => { break 'b325; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(324, Reg(35)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(325, Reg(7), Reg(35)) { return exit; }
    if let Err(exit) = ctx.load_const(326, Reg(36), ConstId(61)) { return exit; }
    if let Err(exit) = ctx.load_const(327, Reg(48), ConstId(62)) { return exit; }
    match ctx.call_method_known(328, MethodSiteId(12), Reg(36), phera_aot_u0_f17::<G>) {
        Ok(329) => {}
        Ok(333) => { break 'b333; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(329, Reg(7), NameId(40)) {
        Ok(330) => {}
        Ok(331) => { break 'b331; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(330, Reg(36)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(331, Reg(48)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(332, Reg(36), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(333, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 335 }; }
    if let Err(exit) = ctx.load_const(335, Reg(36), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(336, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 338 }; }
    if let Err(exit) = ctx.load_const(338, Reg(36), ConstId(63)) { return exit; }
    match ctx.call_method_known(339, MethodSiteId(13), Reg(36), phera_aot_u0_f19::<G>) {
        Ok(340) => {}
        Ok(343) => { break 'b343; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(340, Reg(7), NameId(41)) {
        Ok(341) => {}
        Ok(342) => { break 'b342; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(341, Reg(36)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(342, Reg(36), phera_aot_u0_f19::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(343, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 345 }; }
    if let Err(exit) = ctx.load_const(345, Reg(36), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(346, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 348 }; }
    if let Err(exit) = ctx.load_const(348, Reg(37), ConstId(64)) { return exit; }
    if let Err(exit) = ctx.load_const(349, Reg(49), ConstId(52)) { return exit; }
    match ctx.call_method_known(350, MethodSiteId(14), Reg(37), phera_aot_u0_f8::<G>) {
        Ok(351) => {}
        Ok(355) => { break 'b355; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(351, Reg(0), NameId(39)) {
        Ok(352) => {}
        Ok(353) => { break 'b353; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(352, Reg(37)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(353, Reg(49)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(354, Reg(37), phera_aot_u0_f8::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(37)) { return CompiledExit::Destructors { ip: 356 }; }
    break 'b382;
    }
    if let Err(exit) = ctx.instance_of(357, Reg(37), Reg(36), SymbolId(27)) { return exit; }
    match ctx.is_truthy(358, Reg(37)) {
        Ok(true) => { break 'b360; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b381;
    }
    if let Err(exit) = ctx.assign_take(360, Reg(4), Reg(36)) { return exit; }
    match ctx.guard_builtin(361) {
        Ok(362) => {}
        Ok(364) => { break 'b364; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(362, BuiltinUnary::GetClass, Reg(38), Reg(4)) { return exit; }
    break 'b367;
    }
    match ctx.init_call(364, SymbolId(20)) {
        Ok(365) => {}
        Ok(366) => { break 'b366; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(365, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(366, Reg(38)) { return exit; }
    }
    if let Err(exit) = ctx.echo(367, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 369 }; }
    if let Err(exit) = ctx.load_const(369, Reg(38), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.echo(370, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 372 }; }
    match ctx.call_method_at(372, MethodSiteId(15), Reg(38)) {
        Ok(373) => {}
        Ok(375) => { break 'b375; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(373, Reg(4), NameId(9)) {
        Ok(374) => {}
        Ok(375) => { break 'b375; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(374, Reg(38)) { return exit; }
    }
    if let Err(exit) = ctx.echo(375, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 377 }; }
    if let Err(exit) = ctx.load_const(377, Reg(38), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(378, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 380 }; }
    break 'b382;
    }
    return ctx.interpret_at(381);
    }
    if let Err(exit) = ctx.assign_const(382, Reg(8), ConstId(65)) { return exit; }
    if let Err(exit) = ctx.load_const(383, Reg(39), ConstId(55)) { return exit; }
    match ctx.call_method_known(384, MethodSiteId(16), Reg(39), phera_aot_u0_f8::<G>) {
        Ok(385) => {}
        Ok(389) => { break 'b389; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(385, Reg(0), NameId(39)) {
        Ok(386) => {}
        Ok(387) => { break 'b387; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(386, Reg(39)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(387, Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(388, Reg(39), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(389, Reg(39)) { return exit; }
    }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 391 }; }
    if let Err(exit) = ctx.load_const(391, Reg(39), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(392, Reg(39)) { return exit; }
    }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 394 }; }
    return ctx.return_at(394, None);
    }
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>, &RESTARTS_U0_F1).leaf()),
    (2, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>)),
    (3, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>)),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>, &RESTARTS_U0_F4).leaf()),
    (5, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>, &RESTARTS_U0_F5)),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6)),
    (7, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>)),
    (8, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>)),
    (9, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>, &RESTARTS_U0_F9, &RESUMES_U0_F9)),
    (10, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>)),
    (11, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>, &RESTARTS_U0_F11).leaf()),
    (12, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>, &RESTARTS_U0_F12)),
    (13, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>)),
    (14, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>)),
    (15, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>)),
    (16, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f16::<false>, phera_aot_u0_f16::<true>, &RESTARTS_U0_F16).leaf()),
    (17, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f17::<false>, phera_aot_u0_f17::<true>)),
    (18, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f18::<false>, phera_aot_u0_f18::<true>, &RESTARTS_U0_F18).leaf()),
    (19, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>)),
    (20, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>)),
];
