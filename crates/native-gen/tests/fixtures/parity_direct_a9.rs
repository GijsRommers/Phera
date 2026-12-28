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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(5, &RESTARTS_U0_F1, fast_u0_f1_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F4, fast_u0_f4_body::<G>); }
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
        if let Some(value) = value { return ctx.direct_entered(101, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b101: {    'b100: {    'b99: {    'b93: {    'b92: {    'b91: {    'b90: {    'b89: {    'b88: {    'b86: {    'b85: {    'b84: {    'b80: {    'b79: {    'b78: {    'b75: {    'b73: {    'b72: {    'b71: {    'b70: {    'b69: {    'b68: {    'b67: {    'b65: {    'b63: {    'b62: {    'b60: {    'b58: {    'b56: {    'b51: {    'b50: {    'b49: {    'b48: {    'b47: {    'b42: {    'b40: {    'b39: {    'b38: {    'b35: {    'b23: {    'b21: {    'b20: {    'b19: {    'b18: {    'b16: {    'b14: {    'b13: {    'b12: {    'b6: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        16 => break 'b16,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        23 => break 'b23,
        35 => break 'b35,
        38 => break 'b38,
        39 => break 'b39,
        40 => break 'b40,
        42 => break 'b42,
        47 => break 'b47,
        48 => break 'b48,
        49 => break 'b49,
        50 => break 'b50,
        51 => break 'b51,
        56 => break 'b56,
        58 => break 'b58,
        60 => break 'b60,
        62 => break 'b62,
        63 => break 'b63,
        65 => break 'b65,
        67 => break 'b67,
        68 => break 'b68,
        69 => break 'b69,
        70 => break 'b70,
        71 => break 'b71,
        72 => break 'b72,
        73 => break 'b73,
        75 => break 'b75,
        78 => break 'b78,
        79 => break 'b79,
        80 => break 'b80,
        84 => break 'b84,
        85 => break 'b85,
        86 => break 'b86,
        88 => break 'b88,
        89 => break 'b89,
        90 => break 'b90,
        91 => break 'b91,
        92 => break 'b92,
        93 => break 'b93,
        99 => break 'b99,
        100 => break 'b100,
        101 => break 'b101,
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
    if let Err(exit) = ctx.fetch_index_at(7, Reg(7), (Reg(1), Reg(0)), PathId(0), FetchMode::Isset) { return exit; }
    match ctx.is_null(8, Reg(7)) {
        Ok(true) => { break 'b19; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.fetch_this(10, Reg(6)) { return exit; }
    match ctx.init_method_call(11, Reg(6), NameId(7)) {
        Ok(12) => {}
        Ok(13) => { break 'b13; }
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(12, Reg(7), Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_path(13, PathId(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 15 }; }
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
    if let Err(exit) = ctx.load_const(21, Reg(6), ConstId(6)) { return exit; }
    return ctx.interpret_at(22);
    }
    if ctx.load_bool(Reg(7), true) { return CompiledExit::Destructors { ip: 24 }; }
    if let Err(exit) = ctx.fetch_index_at(24, Reg(9), (Reg(2), Reg(0)), PathId(2), FetchMode::Isset) { return exit; }
    match ctx.is_null(25, Reg(9)) {
        Ok(false) => { break 'b35; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 27 }; }
    if let Err(exit) = ctx.load_const(27, Reg(9), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.identical(28, Reg(8), (Reg(0), Reg(9)), false) { return exit; }
    match ctx.compare_branch(29, BinaryOp::Equal, Reg(7), Reg(8)) {
        Ok(true) => { break 'b58; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(30, Reg(9), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.identical(31, Reg(8), (Reg(0), Reg(9)), false) { return exit; }
    if let Err(exit) = ctx.binary_op(32, BinaryOp::Equal, Reg(9), Reg(7), Reg(8)) { return exit; }
    match ctx.is_truthy(33, Reg(9)) {
        Ok(true) => { break 'b67; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b90;
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 36 }; }
    if let Err(exit) = ctx.fetch_this(36, Reg(8)) { return exit; }
    match ctx.init_method_call(37, Reg(8), NameId(8)) {
        Ok(38) => {}
        Ok(39) => { break 'b39; }
        Ok(40) => { break 'b40; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(38, Reg(9), Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_path(39, PathId(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 41 }; }
    if let Err(exit) = ctx.call_prepared_known(41, Reg(9), phera_aot_u0_f4::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 43 }; }
    if let Err(exit) = ctx.assign_take(43, Reg(3), Reg(9)) { return exit; }
    match ctx.guard_builtin(44) {
        Ok(45) => {}
        Ok(48) => { break 'b48; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(45, Reg(19), Reg(3)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(46, SymbolId(4), (Reg(19), 1), Reg(8), CallResult::Used) { return exit; }
    }
    break 'b51;
    }
    match ctx.init_call(48, SymbolId(3)) {
        Ok(49) => {}
        Ok(50) => { break 'b50; }
        Ok(51) => { break 'b51; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(49, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(50, Reg(8)) { return exit; }
    }
    match ctx.is_truthy(51, Reg(8)) {
        Ok(false) => { break 'b56; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 53 }; }
    if let Err(exit) = ctx.move_reg(53, Reg(8), Reg(3)) { return exit; }
    if let Err(exit) = ctx.cast(54, CastKind::Int, Reg(9), Reg(8)) { return exit; }
    return ctx.return_at(55, Some(Reg(9)));
    }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 57 }; }
    return ctx.return_at(57, Some(Reg(3)));
    }
    if let Err(exit) = ctx.load_const(58, Reg(11), ConstId(10)) { return exit; }
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f4::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(11)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f4::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(59, Reg(11), value) { return exit; }
            break 'b65;
        }
    }
    match ctx.call_method_known(59, MethodSiteId(0), Reg(11), phera_aot_u0_f4::<G>) {
        Ok(60) => {}
        Ok(65) => { break 'b65; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(60, Reg(10)) { return exit; }
    match ctx.init_method_call(61, Reg(10), NameId(8)) {
        Ok(62) => {}
        Ok(63) => { break 'b63; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(62, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 64 }; }
    if let Err(exit) = ctx.call_prepared_known(64, Reg(11), phera_aot_u0_f4::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(65, BinaryOp::GreaterEqual, Reg(11), Reg(11), 12i32) { return exit; }
    return ctx.return_at(66, Some(Reg(11)));
    }
    match ctx.new_object(67, SymbolId(5)) {
        Ok(68) => {}
        Ok(69) => { break 'b69; }
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(68, ConstId(11)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(69, Reg(13)) { return exit; }
    }
    return ctx.interpret_at(70);
    }
    if let Err(exit) = ctx.clear_set(71, phera_bytecode::RegisterSet { first: Reg(13), others: 1 }) { return exit; }
    }
    break 'b90;
    }
    match ctx.instance_of_branch(73, (Reg(12), SymbolId(5)), Target(75), true) {
        Ok(74) => {}
        Ok(75) => { break 'b75; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b89;
    }
    if let Err(exit) = ctx.assign_take(75, Reg(4), Reg(12)) { return exit; }
    if let Err(exit) = ctx.load_const(76, Reg(15), ConstId(12)) { return exit; }
    match ctx.call_method_at(77, MethodSiteId(1), Reg(16)) {
        Ok(78) => {}
        Ok(80) => { break 'b80; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(78, Reg(4), NameId(9)) {
        Ok(79) => {}
        Ok(80) => { break 'b80; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(79, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.concat(80, Reg(15), Reg(15), Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(81, Reg(16), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.concat(82, Reg(15), Reg(15), Reg(16)) { return exit; }
    match ctx.call_method_at(83, MethodSiteId(2), Reg(16)) {
        Ok(84) => {}
        Ok(86) => { break 'b86; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(84, Reg(4), NameId(10)) {
        Ok(85) => {}
        Ok(86) => { break 'b86; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(85, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.concat(86, Reg(15), Reg(15), Reg(16)) { return exit; }
    return ctx.return_at(87, Some(Reg(15)));
    }
    break 'b90;
    }
    return ctx.interpret_at(89);
    }
    match ctx.new_object(90, SymbolId(6)) {
        Ok(91) => {}
        Ok(92) => { break 'b92; }
        Ok(93) => { break 'b93; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(91, Reg(16), ConstId(14)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(92, Reg(17), ConstId(15)) { return exit; }
    }
    if let Err(exit) = ctx.concat(93, Reg(16), Reg(16), Reg(17)) { return exit; }
    if let Err(exit) = ctx.concat(94, Reg(16), Reg(16), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(95, Reg(17), ConstId(16)) { return exit; }
    if let Err(exit) = ctx.concat(96, Reg(16), Reg(16), Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_value(97, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(98, Reg(16)) { return exit; }
    }
    return ctx.interpret_at(99);
    }
    if let Err(exit) = ctx.clear_set(100, phera_bytecode::RegisterSet { first: Reg(16), others: 1 }) { return exit; }
    }
    return ctx.interpret_at(101);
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
    let mut r8: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut r10: Option<Value> = None;
    let mut r11: Option<Value> = None;
    let mut r19: Option<Value> = None;
    let mut s3_0: Option<Value> = None;
    let mut s37_0: Option<Value> = None;
    'b3: {
    { let value = ctx.direct_static_var(f, StaticId(0))?; direct::set(&mut r1, value); }
    break 'b3;
    }
    s3_0 = Some(direct::copy(r0.as_ref()?));
    if RESTARTS_U0_F1.off() { return None; }
    { let (g, how, gc) = ctx.direct_static(f, 3, (1, phera_aot_u0_f1::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f1::<G>(ctx, g, this, gc, depth + 1, Some(s3_0.as_ref()?))?; direct::clear(&mut s3_0); direct::set(&mut r6, value); }
    { let value = direct::take(&mut r6)?; direct::set(&mut r0, value); }
    { let value = direct::index(r1.as_ref()?, r0.as_ref()?, FetchMode::Isset)?; direct::set(&mut r7, value); }
    'b19: {
    if direct::is_null(r7.as_ref()?) { break 'b19; }
    return None;
    }
    direct::clear(&mut r7);
    'b23: {
    { let value = ctx.direct_static_var(f, StaticId(1))?; direct::set(&mut r2, value); }
    break 'b23;
    }
    { let value = Value::Bool(true); direct::set(&mut r7, value); }
    { let value = direct::index(r2.as_ref()?, r0.as_ref()?, FetchMode::Isset)?; direct::set(&mut r9, value); }
    'b58: {
    'b35: {
    if !direct::is_null(r9.as_ref()?) { break 'b35; }
    direct::clear(&mut r9);
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r9, value); }
    { let value = Value::Bool(direct::holds(BinaryOp::Identical, r0.as_ref()?, r9.as_ref()?)?); direct::set(&mut r8, value); }
    if direct::holds(BinaryOp::Equal, r7.as_ref()?, r8.as_ref()?)? { break 'b58; }
    return None;
    }
    direct::clear(&mut r9);
    { let value = direct::copy(this?); direct::set(&mut r8, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r9, value); }
    s37_0 = Some(direct::index(r2.as_ref()?, r9.as_ref()?, FetchMode::Read)?);
    direct::clear(&mut r9);
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r8.as_ref()?; let g = ctx.direct_method_named(f, NameId(8), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(s37_0.as_ref()?))?; direct::clear(&mut s37_0); direct::set(&mut r9, value); }
    direct::clear(&mut r8);
    { let value = direct::take(&mut r9)?; direct::set(&mut r3, value); }
    if !ctx.direct_builtin(f, 44) { return None; }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r19, value); }
    { let value = ctx.direct_native(f, SymbolId(4), &[r19.take()])?; direct::set(&mut r8, value); }
    'b51: {
    break 'b51;
    }
    'b56: {
    if !(direct::condition(r8.as_ref()?)?) { break 'b56; }
    direct::clear(&mut r8);
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r8, value); }
    { let value = direct::cast(CastKind::Int, r8.as_ref()?)?; direct::set(&mut r9, value); }
    { let mut value = direct::take(&mut r9)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r8);
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = ctx.direct_const(f, ConstId(10))?; direct::set(&mut r11, value); }
    'b65: {
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r10.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r11.as_ref()?))?; direct::set(&mut r11, value); }
    break 'b65;
    }
    { let value = Value::Bool(direct::holds(BinaryOp::GreaterEqual, r11.as_ref()?, &Value::Int(12i64))?); direct::set(&mut r11, value); }
    { let mut value = direct::take(&mut r11)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Stamp::__get
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F6, fast_u0_f6_body::<G>); }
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
    'b7: {    'b6: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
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
            if let Err(exit) = ctx.direct_result(0, Reg(2), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(2), phera_aot_u0_f5::<G>) {
        Ok(1) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(1, Reg(1)) { return exit; }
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
    if let Err(exit) = ctx.load_const(2, Reg(2), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.load_const(3, Reg(3), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(2), Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(3), ConstId(18)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(2), Reg(2), Reg(3)) { return exit; }
    match ctx.guard_builtin(8) {
        Ok(9) => {}
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(9, Reg(5), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.move_reg(10, Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(11, SymbolId(8), (Reg(5), 2), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b17;
    }
    match ctx.init_call(13, SymbolId(7)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(14, ConstId(19)) { return exit; }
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
    'b35: {    'b34: {    'b26: {    'b24: {    'b23: {    'b21: {    'b20: {    'b19: {    'b18: {    'b9: {    'b7: {    'b6: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        23 => break 'b23,
        24 => break 'b24,
        26 => break 'b26,
        34 => break 'b34,
        35 => break 'b35,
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
            if let Err(exit) = ctx.direct_result(3, Reg(4), value) { return exit; }
            break 'b9;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(0), Reg(4), phera_aot_u0_f5::<G>) {
        Ok(4) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(4, Reg(3)) { return exit; }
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
    if let Err(exit) = ctx.cast(9, CastKind::String, Reg(4), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(10, Reg(5), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(11, Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(12, Reg(3), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.move_reg(13, Reg(7), Reg(3)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(14, Reg(3), SymbolId(11)) { return exit; }
    if let Err(exit) = ctx.move_reg(15, Reg(8), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 17 }; }
    if let Err(exit) = ctx.call_native_direct(17, SymbolId(10), (Reg(5), 4), Reg(2), CallResult::Used) { return exit; }
    }
    break 'b34;
    }
    match ctx.init_call(19, SymbolId(9)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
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
            if let Err(exit) = ctx.direct_result(20, Reg(4), value) { return exit; }
            break 'b26;
        }
    }
    match ctx.call_method_known(20, MethodSiteId(1), Reg(4), phera_aot_u0_f5::<G>) {
        Ok(21) => {}
        Ok(26) => { break 'b26; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(21, Reg(3)) { return exit; }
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
    if let Err(exit) = ctx.cast(26, CastKind::String, Reg(4), Reg(4)) { return exit; }
    if let Err(exit) = ctx.send_value(27, Reg(4)) { return exit; }
    if let Err(exit) = ctx.send_local(28, Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(29, Reg(3), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.send_value(30, Reg(3)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(31, Reg(3), SymbolId(11)) { return exit; }
    if let Err(exit) = ctx.send_take(32, Reg(3)) { return exit; }
    if let Err(exit) = ctx.call_prepared(33, Reg(2)) { return exit; }
    }
    return ctx.return_at(34, Some(Reg(2)));
    }
    return ctx.return_at(35, None);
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F11, fast_u0_f11_body::<G>); }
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
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(21)) { return exit; }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(13, &RESTARTS_U0_F12, fast_u0_f12_body::<G>); }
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
    if let Err(exit) = ctx.load_const(6, Reg(4), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.concat(8, Reg(3), Reg(3), Reg(0)) { return exit; }
    return ctx.return_at(9, Some(Reg(3)));
    }
    break 'b11;
    }
    if let Err(exit) = ctx.load_const(11, Reg(4), ConstId(24)) { return exit; }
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
    { let value = ctx.direct_const(f, ConstId(23))?; direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r0?)?; direct::set(&mut r3, value); }
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(24))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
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
    if let Err(exit) = ctx.load_const(1, Reg(3), ConstId(25)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(4), ConstId(26)) { return exit; }
    if let Err(exit) = ctx.move_reg(3, Reg(5), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(4, SymbolId(14), (Reg(3), 3), Reg(1), CallResult::Used) { return exit; }
    }
    break 'b12;
    }
    match ctx.init_call(6, SymbolId(13)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(7, ConstId(25)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(8, Reg(2), ConstId(26)) { return exit; }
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
        Ok(7) => { break 'b7; }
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
        Ok(3) => { break 'b3; }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(15, &RESTARTS_U0_F16, fast_u0_f16_body::<G>); }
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
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.concat(1, Reg(2), Reg(0), Reg(3)) { return exit; }
    match ctx.guard_builtin(2) {
        Ok(3) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(3, Reg(5), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.move_reg(4, Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(5, SymbolId(8), (Reg(5), 2), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b11;
    }
    match ctx.init_call(7, SymbolId(7)) {
        Ok(8) => {}
        Ok(9) => { break 'b9; }
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(8, ConstId(19)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(9, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(10, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.concat(11, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(12, Reg(3), ConstId(18)) { return exit; }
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
    { let value = ctx.direct_const(f, ConstId(27))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r0?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    if !ctx.direct_builtin(f, 2) { return None; }
    { let value = ctx.direct_const(f, ConstId(19))?; direct::set(&mut r5, value); }
    { let value = direct::copy(r1?); direct::set(&mut r6, value); }
    { let value = ctx.direct_native(f, SymbolId(8), &[r5.take(), r6.take()])?; direct::set(&mut r3, value); }
    'b11: {
    break 'b11;
    }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(18))?; direct::set(&mut r3, value); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(8, &RESTARTS_U0_F18, fast_u0_f18_body::<G>); }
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
    if let Err(exit) = ctx.load_const(0, Reg(2), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(3), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(29)) { return exit; }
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
    { let value = ctx.direct_const(f, ConstId(14))?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(28))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r0?)?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(29))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r1?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Forwarder::callSecret
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b8: {    'b6: {    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(1), ConstId(30)) { return exit; }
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
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 7 }; }
    return ctx.return_at(7, Some(Reg(4)));
    }
    return ctx.return_at(8, None);
}

// PHP: A9\run
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b388: {    'b385: {    'b384: {    'b382: {    'b381: {    'b380: {    'b377: {    'b376: {    'b374: {    'b371: {    'b370: {    'b369: {    'b368: {    'b366: {    'b363: {    'b362: {    'b361: {    'b360: {    'b359: {    'b355: {    'b353: {    'b351: {    'b349: {    'b348: {    'b347: {    'b343: {    'b340: {    'b339: {    'b338: {    'b337: {    'b336: {    'b333: {    'b330: {    'b329: {    'b327: {    'b326: {    'b325: {    'b321: {    'b320: {    'b319: {    'b318: {    'b316: {    'b313: {    'b312: {    'b311: {    'b310: {    'b308: {    'b305: {    'b303: {    'b301: {    'b298: {    'b297: {    'b295: {    'b294: {    'b292: {    'b289: {    'b288: {    'b287: {    'b286: {    'b284: {    'b281: {    'b280: {    'b279: {    'b278: {    'b277: {    'b273: {    'b271: {    'b269: {    'b266: {    'b263: {    'b260: {    'b259: {    'b257: {    'b256: {    'b255: {    'b251: {    'b248: {    'b247: {    'b245: {    'b244: {    'b243: {    'b239: {    'b236: {    'b235: {    'b232: {    'b228: {    'b227: {    'b226: {    'b225: {    'b220: {    'b217: {    'b216: {    'b213: {    'b210: {    'b209: {    'b206: {    'b204: {    'b201: {    'b200: {    'b197: {    'b194: {    'b193: {    'b191: {    'b187: {    'b184: {    'b183: {    'b180: {    'b177: {    'b176: {    'b173: {    'b170: {    'b167: {    'b163: {    'b160: {    'b158: {    'b156: {    'b149: {    'b146: {    'b145: {    'b143: {    'b142: {    'b140: {    'b139: {    'b137: {    'b134: {    'b133: {    'b132: {    'b131: {    'b128: {    'b126: {    'b124: {    'b123: {    'b122: {    'b116: {    'b114: {    'b113: {    'b109: {    'b106: {    'b105: {    'b104: {    'b103: {    'b101: {    'b98: {    'b97: {    'b96: {    'b95: {    'b93: {    'b90: {    'b89: {    'b88: {    'b87: {    'b85: {    'b82: {    'b81: {    'b80: {    'b79: {    'b78: {    'b74: {    'b72: {    'b70: {    'b69: {    'b68: {    'b67: {    'b64: {    'b61: {    'b60: {    'b58: {    'b57: {    'b56: {    'b52: {    'b49: {    'b48: {    'b46: {    'b45: {    'b44: {    'b40: {    'b37: {    'b34: {    'b30: {    'b29: {    'b28: {    'b27: {    'b24: {    'b23: {    'b22: {    'b15: {    'b13: {    'b11: {    'b10: {    'b9: {    'b8: {    'b7: {    'b5: {    'b2: {    'b1: {    'b0: {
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
        37 => break 'b37,
        40 => break 'b40,
        44 => break 'b44,
        45 => break 'b45,
        46 => break 'b46,
        48 => break 'b48,
        49 => break 'b49,
        52 => break 'b52,
        56 => break 'b56,
        57 => break 'b57,
        58 => break 'b58,
        60 => break 'b60,
        61 => break 'b61,
        64 => break 'b64,
        67 => break 'b67,
        68 => break 'b68,
        69 => break 'b69,
        70 => break 'b70,
        72 => break 'b72,
        74 => break 'b74,
        78 => break 'b78,
        79 => break 'b79,
        80 => break 'b80,
        81 => break 'b81,
        82 => break 'b82,
        85 => break 'b85,
        87 => break 'b87,
        88 => break 'b88,
        89 => break 'b89,
        90 => break 'b90,
        93 => break 'b93,
        95 => break 'b95,
        96 => break 'b96,
        97 => break 'b97,
        98 => break 'b98,
        101 => break 'b101,
        103 => break 'b103,
        104 => break 'b104,
        105 => break 'b105,
        106 => break 'b106,
        109 => break 'b109,
        113 => break 'b113,
        114 => break 'b114,
        116 => break 'b116,
        122 => break 'b122,
        123 => break 'b123,
        124 => break 'b124,
        126 => break 'b126,
        128 => break 'b128,
        131 => break 'b131,
        132 => break 'b132,
        133 => break 'b133,
        134 => break 'b134,
        137 => break 'b137,
        139 => break 'b139,
        140 => break 'b140,
        142 => break 'b142,
        143 => break 'b143,
        145 => break 'b145,
        146 => break 'b146,
        149 => break 'b149,
        156 => break 'b156,
        158 => break 'b158,
        160 => break 'b160,
        163 => break 'b163,
        167 => break 'b167,
        170 => break 'b170,
        173 => break 'b173,
        176 => break 'b176,
        177 => break 'b177,
        180 => break 'b180,
        183 => break 'b183,
        184 => break 'b184,
        187 => break 'b187,
        191 => break 'b191,
        193 => break 'b193,
        194 => break 'b194,
        197 => break 'b197,
        200 => break 'b200,
        201 => break 'b201,
        204 => break 'b204,
        206 => break 'b206,
        209 => break 'b209,
        210 => break 'b210,
        213 => break 'b213,
        216 => break 'b216,
        217 => break 'b217,
        220 => break 'b220,
        225 => break 'b225,
        226 => break 'b226,
        227 => break 'b227,
        228 => break 'b228,
        232 => break 'b232,
        235 => break 'b235,
        236 => break 'b236,
        239 => break 'b239,
        243 => break 'b243,
        244 => break 'b244,
        245 => break 'b245,
        247 => break 'b247,
        248 => break 'b248,
        251 => break 'b251,
        255 => break 'b255,
        256 => break 'b256,
        257 => break 'b257,
        259 => break 'b259,
        260 => break 'b260,
        263 => break 'b263,
        266 => break 'b266,
        269 => break 'b269,
        271 => break 'b271,
        273 => break 'b273,
        277 => break 'b277,
        278 => break 'b278,
        279 => break 'b279,
        280 => break 'b280,
        281 => break 'b281,
        284 => break 'b284,
        286 => break 'b286,
        287 => break 'b287,
        288 => break 'b288,
        289 => break 'b289,
        292 => break 'b292,
        294 => break 'b294,
        295 => break 'b295,
        297 => break 'b297,
        298 => break 'b298,
        301 => break 'b301,
        303 => break 'b303,
        305 => break 'b305,
        308 => break 'b308,
        310 => break 'b310,
        311 => break 'b311,
        312 => break 'b312,
        313 => break 'b313,
        316 => break 'b316,
        318 => break 'b318,
        319 => break 'b319,
        320 => break 'b320,
        321 => break 'b321,
        325 => break 'b325,
        326 => break 'b326,
        327 => break 'b327,
        329 => break 'b329,
        330 => break 'b330,
        333 => break 'b333,
        336 => break 'b336,
        337 => break 'b337,
        338 => break 'b338,
        339 => break 'b339,
        340 => break 'b340,
        343 => break 'b343,
        347 => break 'b347,
        348 => break 'b348,
        349 => break 'b349,
        351 => break 'b351,
        353 => break 'b353,
        355 => break 'b355,
        359 => break 'b359,
        360 => break 'b360,
        361 => break 'b361,
        362 => break 'b362,
        363 => break 'b363,
        366 => break 'b366,
        368 => break 'b368,
        369 => break 'b369,
        370 => break 'b370,
        371 => break 'b371,
        374 => break 'b374,
        376 => break 'b376,
        377 => break 'b377,
        380 => break 'b380,
        381 => break 'b381,
        382 => break 'b382,
        384 => break 'b384,
        385 => break 'b385,
        388 => break 'b388,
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
    if let Err(exit) = ctx.load_const(3, Reg(9), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.iter_start(4, IterId(10), Reg(9)) { return exit; }
    }
    match ctx.iter_next(5, IterId(10), Reg(1), Target(15)) {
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
            if let Err(exit) = ctx.direct_result(7, Reg(11), value) { return exit; }
            break 'b11;
        }
    }
    match ctx.call_method_known(7, MethodSiteId(0), Reg(11), phera_aot_u0_f5::<G>) {
        Ok(8) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(8, Reg(0), NameId(11)) {
        Ok(9) => {}
        Ok(10) => { break 'b10; }
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(9, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(10, Reg(11), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(11, Reg(11)) { return exit; }
    if let Err(exit) = ctx.call_prepared(12, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 14 }; }
    if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(15, IterId(10)) { return exit; }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 17 }; }
    if ctx.load_int(Reg(11), 0i64) { return CompiledExit::Destructors { ip: 18 }; }
    if let Err(exit) = ctx.assign_reg(18, Reg(2), Reg(11)) { return exit; }
    if ctx.load_int(Reg(9), 0i64) { return CompiledExit::Destructors { ip: 20 }; }
    if let Err(exit) = ctx.assign_reg(20, Reg(3), Reg(9)) { return exit; }
    break 'b34;
    }
    if let Err(exit) = ctx.fetch_prop_at(22, (Reg(9), Reg(0)), PathId(0), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(23, (Reg(10), Reg(0)), PathId(1), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(24, BinaryOp::Add, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.load_const(25, Reg(10), ConstId(32)) { return exit; }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(26, Reg(10), value) { return exit; }
            break 'b30;
        }
    }
    match ctx.call_method_known(26, MethodSiteId(1), Reg(10), phera_aot_u0_f5::<G>) {
        Ok(27) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(27, Reg(0), NameId(11)) {
        Ok(28) => {}
        Ok(29) => { break 'b29; }
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(28, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(29, Reg(10), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(30, BinaryOp::Add, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.assign_op(31, BinaryOp::Add, (Reg(2), Reg(9)), true) { return exit; }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 33 }; }
    if let Err(exit) = ctx.inc_dec_local(33, IncDec::PostIncrement, Reg(11), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(34, BinaryOp::Less, Reg(3), 300i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(22) { return exit; } state = 22; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(35, Reg(12), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(36, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 38 }; }
    if let Err(exit) = ctx.load_const(38, Reg(12), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(39, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 41 }; }
    if let Err(exit) = ctx.load_const(41, Reg(12), ConstId(34)) { return exit; }
    if ctx.load_int(Reg(34), 4i64) { return CompiledExit::Destructors { ip: 43 }; }
    match ctx.call_method_known(43, MethodSiteId(2), Reg(12), phera_aot_u0_f9::<G>) {
        Ok(44) => {}
        Ok(48) => { break 'b48; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(44, Reg(0), NameId(37)) {
        Ok(45) => {}
        Ok(46) => { break 'b46; }
        Ok(48) => { break 'b48; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(45, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(46, Reg(34)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(47, Reg(12), phera_aot_u0_f9::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(48, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 50 }; }
    if let Err(exit) = ctx.load_const(50, Reg(12), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(51, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 53 }; }
    if let Err(exit) = ctx.load_const(53, Reg(12), ConstId(36)) { return exit; }
    if ctx.load_int(Reg(35), 5i64) { return CompiledExit::Destructors { ip: 55 }; }
    match ctx.call_method_known(55, MethodSiteId(3), Reg(12), phera_aot_u0_f9::<G>) {
        Ok(56) => {}
        Ok(60) => { break 'b60; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(56, Reg(0), NameId(37)) {
        Ok(57) => {}
        Ok(58) => { break 'b58; }
        Ok(60) => { break 'b60; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(57, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(58, Reg(35)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(59, Reg(12), phera_aot_u0_f9::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(60, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 62 }; }
    if let Err(exit) = ctx.load_const(62, Reg(12), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(63, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 65 }; }
    if let Err(exit) = ctx.load_const(65, Reg(13), ConstId(37)) { return exit; }
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 1, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(13)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(66, Reg(13), value) { return exit; }
            break 'b70;
        }
    }
    match ctx.call_method_known(66, MethodSiteId(4), Reg(13), phera_aot_u0_f5::<G>) {
        Ok(67) => {}
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(67, Reg(0), NameId(11)) {
        Ok(68) => {}
        Ok(69) => { break 'b69; }
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(68, Reg(13)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(69, Reg(13), phera_aot_u0_f5::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 71 }; }
    break 'b132;
    }
    match ctx.instance_of_branch(72, (Reg(12), SymbolId(6)), Target(74), true) {
        Ok(73) => {}
        Ok(74) => { break 'b74; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b131;
    }
    if let Err(exit) = ctx.assign_take(74, Reg(4), Reg(12)) { return exit; }
    match ctx.guard_builtin(75) {
        Ok(76) => {}
        Ok(78) => { break 'b78; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(76, BuiltinUnary::GetClass, Reg(14), Reg(4)) { return exit; }
    break 'b81;
    }
    match ctx.init_call(78, SymbolId(20)) {
        Ok(79) => {}
        Ok(80) => { break 'b80; }
        Ok(81) => { break 'b81; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(79, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(80, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(81, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 83 }; }
    if let Err(exit) = ctx.load_const(83, Reg(14), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(84, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 86 }; }
    match ctx.call_method_at(86, MethodSiteId(5), Reg(14)) {
        Ok(87) => {}
        Ok(89) => { break 'b89; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(87, Reg(4), NameId(9)) {
        Ok(88) => {}
        Ok(89) => { break 'b89; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(88, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(89, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 91 }; }
    if let Err(exit) = ctx.load_const(91, Reg(14), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.echo(92, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 94 }; }
    match ctx.call_method_at(94, MethodSiteId(6), Reg(14)) {
        Ok(95) => {}
        Ok(97) => { break 'b97; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(95, Reg(4), NameId(10)) {
        Ok(96) => {}
        Ok(97) => { break 'b97; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(96, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(97, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 99 }; }
    if let Err(exit) = ctx.load_const(99, Reg(14), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(100, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 102 }; }
    match ctx.call_method_at(102, MethodSiteId(7), Reg(14)) {
        Ok(103) => {}
        Ok(105) => { break 'b105; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(103, Reg(4), NameId(38)) {
        Ok(104) => {}
        Ok(105) => { break 'b105; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(104, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(105, IterId(15), Reg(14)) { return exit; }
    }
    match ctx.iter_next(106, IterId(15), Reg(5), Target(128)) {
        Ok(107) => {}
        Ok(128) => { break 'b128; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(107, Reg(16), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.echo(108, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 110 }; }
    if let Err(exit) = ctx.load_const(110, Reg(16), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(111, Reg(17), (Reg(5), Reg(16)), PathId(2), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(112, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(113, phera_bytecode::RegisterSet { first: Reg(16), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(114, Reg(16), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(115, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 117 }; }
    if let Err(exit) = ctx.load_const(117, Reg(16), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(118, Reg(17), (Reg(5), Reg(16)), PathId(3), FetchMode::Quiet) { return exit; }
    match ctx.is_null(119, Reg(17)) {
        Ok(false) => { break 'b122; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(120, Reg(18), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.move_reg(121, Reg(17), Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(122, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(123, phera_bytecode::RegisterSet { first: Reg(16), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(124, Reg(16), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(125, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 127 }; }
    if let Some(exit) = ctx.check_yield(106) { return exit; } state = 106; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(128, IterId(15)) { return exit; }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 130 }; }
    break 'b132;
    }
    return ctx.interpret_at(131);
    }
    if let Err(exit) = ctx.fetch_prop_at(132, (Reg(16), Reg(0)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(133, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 135 }; }
    if let Err(exit) = ctx.load_const(135, Reg(16), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(136, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 138 }; }
    if let Err(exit) = ctx.call_direct_compiled(138, FunctionId(9), (Reg(31), 0), (false, Reg(16)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(139, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 141 }; }
    if let Err(exit) = ctx.call_direct_compiled(141, FunctionId(9), (Reg(31), 0), (false, Reg(16)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(142, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 144 }; }
    if let Err(exit) = ctx.call_direct_compiled(144, FunctionId(9), (Reg(31), 0), (false, Reg(16)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(145, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 147 }; }
    if let Err(exit) = ctx.load_const(147, Reg(16), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(148, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 150 }; }
    if ctx.load_int(Reg(16), 0i64) { return CompiledExit::Destructors { ip: 151 }; }
    if let Err(exit) = ctx.assign_reg(151, Reg(6), Reg(16)) { return exit; }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 153 }; }
    if ctx.load_int(Reg(19), 0i64) { return CompiledExit::Destructors { ip: 154 }; }
    if let Err(exit) = ctx.assign_reg(154, Reg(3), Reg(19)) { return exit; }
    break 'b167;
    }
    if let Err(exit) = ctx.load_const(156, Reg(31), ConstId(45)) { return exit; }
    'c157: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(157, Reg(19), value) { return exit; }
            break 'c157;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(157, FunctionId(10), (Reg(31), 1), (false, Reg(19)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.load_const(158, Reg(31), ConstId(46)) { return exit; }
    'c159: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(159, Reg(20), value) { return exit; }
            break 'c159;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(159, FunctionId(10), (Reg(31), 1), (false, Reg(20)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(160, BinaryOp::Add, Reg(19), Reg(19), Reg(20)) { return exit; }
    if let Err(exit) = ctx.load_const(161, Reg(31), ConstId(47)) { return exit; }
    'c162: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(162, Reg(20), value) { return exit; }
            break 'c162;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(162, FunctionId(10), (Reg(31), 1), (false, Reg(20)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(163, BinaryOp::Add, Reg(19), Reg(19), Reg(20)) { return exit; }
    if let Err(exit) = ctx.assign_op(164, BinaryOp::Add, (Reg(6), Reg(19)), true) { return exit; }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 166 }; }
    if let Err(exit) = ctx.inc_dec_local(166, IncDec::PostIncrement, Reg(21), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(167, BinaryOp::Less, Reg(3), 200i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(156) { return exit; } state = 156; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(168, Reg(22), Reg(6)) { return exit; }
    if let Err(exit) = ctx.echo(169, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 171 }; }
    if let Err(exit) = ctx.load_const(171, Reg(22), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(172, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 174 }; }
    if ctx.load_int(Reg(31), 3i64) { return CompiledExit::Destructors { ip: 175 }; }
    'c175: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(175, Reg(22), value) { return exit; }
            break 'c175;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(175, FunctionId(11), (Reg(31), 1), (false, Reg(22)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(176, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 178 }; }
    if let Err(exit) = ctx.load_const(178, Reg(22), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(179, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 181 }; }
    if ctx.load_int(Reg(31), 1i64) { return CompiledExit::Destructors { ip: 182 }; }
    'c182: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(182, Reg(22), value) { return exit; }
            break 'c182;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(182, FunctionId(11), (Reg(31), 1), (false, Reg(22)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(183, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 185 }; }
    if let Err(exit) = ctx.load_const(185, Reg(22), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(186, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 188 }; }
    if ctx.load_int(Reg(22), 0i64) { return CompiledExit::Destructors { ip: 189 }; }
    if let Err(exit) = ctx.assign_reg(189, Reg(3), Reg(22)) { return exit; }
    break 'b206;
    }
    if let Err(exit) = ctx.load_const(191, Reg(31), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(192, FunctionId(12), (Reg(31), 1), (false, Reg(22)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(193, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 195 }; }
    if let Err(exit) = ctx.load_const(195, Reg(22), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(196, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 198 }; }
    if let Err(exit) = ctx.load_const(198, Reg(31), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(199, FunctionId(12), (Reg(31), 1), (false, Reg(22)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(200, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 202 }; }
    if let Err(exit) = ctx.load_const(202, Reg(22), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(203, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 205 }; }
    if let Err(exit) = ctx.inc_dec_local(205, IncDec::PostIncrement, Reg(23), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(206, BinaryOp::Less, Reg(3), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(191) { return exit; } state = 191; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(207, Reg(31), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(208, FunctionId(14), (Reg(31), 1), (false, Reg(24)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(209, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 211 }; }
    if let Err(exit) = ctx.load_const(211, Reg(24), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(212, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 214 }; }
    if let Err(exit) = ctx.load_const(214, Reg(31), ConstId(51)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(215, FunctionId(14), (Reg(31), 1), (false, Reg(24)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(216, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 218 }; }
    if let Err(exit) = ctx.load_const(218, Reg(24), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(219, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 221 }; }
    match ctx.guard_builtin(221) {
        Ok(222) => {}
        Ok(226) => { break 'b226; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(32), 1i64) { return CompiledExit::Destructors { ip: 223 }; }
    if ctx.load_int(Reg(33), 10i64) { return CompiledExit::Destructors { ip: 224 }; }
    if let Err(exit) = ctx.call_native_direct(224, SymbolId(26), (Reg(32), 2), Reg(24), CallResult::Used) { return exit; }
    }
    break 'b232;
    }
    match ctx.init_call(226, SymbolId(25)) {
        Ok(227) => {}
        Ok(228) => { break 'b228; }
        Ok(232) => { break 'b232; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(25), 1i64) { return CompiledExit::Destructors { ip: 228 }; }
    }
    if let Err(exit) = ctx.send_value(228, Reg(25)) { return exit; }
    if ctx.load_int(Reg(25), 10i64) { return CompiledExit::Destructors { ip: 230 }; }
    if let Err(exit) = ctx.send_value(230, Reg(25)) { return exit; }
    if let Err(exit) = ctx.call_prepared(231, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(232, Reg(31), Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 234 }; }
    if let Err(exit) = ctx.call_direct_compiled(234, FunctionId(14), (Reg(31), 1), (false, Reg(24)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(235, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 237 }; }
    if let Err(exit) = ctx.load_const(237, Reg(24), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(238, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 240 }; }
    if let Err(exit) = ctx.load_const(240, Reg(24), ConstId(52)) { return exit; }
    if let Err(exit) = ctx.load_const(241, Reg(36), ConstId(53)) { return exit; }
    match ctx.call_method_known(242, MethodSiteId(8), Reg(24), phera_aot_u0_f8::<G>) {
        Ok(243) => {}
        Ok(247) => { break 'b247; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(243, Reg(0), NameId(39)) {
        Ok(244) => {}
        Ok(245) => { break 'b245; }
        Ok(247) => { break 'b247; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(244, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(245, Reg(36)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(246, Reg(24), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(247, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 249 }; }
    if let Err(exit) = ctx.load_const(249, Reg(24), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(250, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 252 }; }
    if let Err(exit) = ctx.load_const(252, Reg(24), ConstId(54)) { return exit; }
    if let Err(exit) = ctx.load_const(253, Reg(37), ConstId(55)) { return exit; }
    match ctx.call_method_known(254, MethodSiteId(9), Reg(24), phera_aot_u0_f8::<G>) {
        Ok(255) => {}
        Ok(259) => { break 'b259; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(255, Reg(0), NameId(39)) {
        Ok(256) => {}
        Ok(257) => { break 'b257; }
        Ok(259) => { break 'b259; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(256, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(257, Reg(37)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(258, Reg(24), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(259, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 261 }; }
    if let Err(exit) = ctx.load_const(261, Reg(24), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(262, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 264 }; }
    if let Err(exit) = ctx.load_const(264, Reg(31), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(265, FunctionId(14), (Reg(31), 1), (false, Reg(25)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 267 }; }
    if let Err(exit) = ctx.load_const(267, Reg(25), ConstId(57)) { return exit; }
    if let Err(exit) = ctx.echo(268, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 270 }; }
    break 'b295;
    }
    match ctx.instance_of_branch(271, (Reg(24), SymbolId(27)), Target(273), true) {
        Ok(272) => {}
        Ok(273) => { break 'b273; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b294;
    }
    if let Err(exit) = ctx.assign_take(273, Reg(4), Reg(24)) { return exit; }
    match ctx.guard_builtin(274) {
        Ok(275) => {}
        Ok(277) => { break 'b277; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(275, BuiltinUnary::GetClass, Reg(25), Reg(4)) { return exit; }
    break 'b280;
    }
    match ctx.init_call(277, SymbolId(20)) {
        Ok(278) => {}
        Ok(279) => { break 'b279; }
        Ok(280) => { break 'b280; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(278, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(279, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.echo(280, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 282 }; }
    if let Err(exit) = ctx.load_const(282, Reg(25), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(283, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 285 }; }
    match ctx.call_method_at(285, MethodSiteId(10), Reg(25)) {
        Ok(286) => {}
        Ok(288) => { break 'b288; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(286, Reg(4), NameId(9)) {
        Ok(287) => {}
        Ok(288) => { break 'b288; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(287, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.echo(288, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 290 }; }
    if let Err(exit) = ctx.load_const(290, Reg(25), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(291, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 293 }; }
    break 'b295;
    }
    return ctx.interpret_at(294);
    }
    if let Err(exit) = ctx.load_const(295, Reg(31), ConstId(58)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(296, FunctionId(14), (Reg(31), 1), (false, Reg(26)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(297, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 299 }; }
    if let Err(exit) = ctx.load_const(299, Reg(26), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(300, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 302 }; }
    break 'b319;
    }
    match ctx.instance_of_branch(303, (Reg(25), SymbolId(28)), Target(305), true) {
        Ok(304) => {}
        Ok(305) => { break 'b305; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b318;
    }
    if let Err(exit) = ctx.assign_take(305, Reg(4), Reg(25)) { return exit; }
    if let Err(exit) = ctx.load_const(306, Reg(26), ConstId(59)) { return exit; }
    if let Err(exit) = ctx.echo(307, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 309 }; }
    match ctx.call_method_at(309, MethodSiteId(11), Reg(26)) {
        Ok(310) => {}
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(310, Reg(4), NameId(9)) {
        Ok(311) => {}
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(311, Reg(26)) { return exit; }
    }
    if let Err(exit) = ctx.echo(312, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 314 }; }
    if let Err(exit) = ctx.load_const(314, Reg(26), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(315, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 317 }; }
    break 'b319;
    }
    return ctx.interpret_at(318);
    }
    match ctx.new_object(319, SymbolId(29)) {
        Ok(320) => {}
        Ok(321) => { break 'b321; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(320, Reg(26)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(321, Reg(7), Reg(26)) { return exit; }
    if let Err(exit) = ctx.load_const(322, Reg(27), ConstId(60)) { return exit; }
    if let Err(exit) = ctx.load_const(323, Reg(38), ConstId(61)) { return exit; }
    match ctx.call_method_known(324, MethodSiteId(12), Reg(27), phera_aot_u0_f17::<G>) {
        Ok(325) => {}
        Ok(329) => { break 'b329; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(325, Reg(7), NameId(40)) {
        Ok(326) => {}
        Ok(327) => { break 'b327; }
        Ok(329) => { break 'b329; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(326, Reg(27)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(327, Reg(38)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(328, Reg(27), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(329, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 331 }; }
    if let Err(exit) = ctx.load_const(331, Reg(27), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(332, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 334 }; }
    if let Err(exit) = ctx.load_const(334, Reg(27), ConstId(62)) { return exit; }
    match ctx.call_method_known(335, MethodSiteId(13), Reg(27), phera_aot_u0_f19::<G>) {
        Ok(336) => {}
        Ok(339) => { break 'b339; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(336, Reg(7), NameId(41)) {
        Ok(337) => {}
        Ok(338) => { break 'b338; }
        Ok(339) => { break 'b339; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(337, Reg(27)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(338, Reg(27), phera_aot_u0_f19::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(339, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 341 }; }
    if let Err(exit) = ctx.load_const(341, Reg(27), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(342, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 344 }; }
    if let Err(exit) = ctx.load_const(344, Reg(28), ConstId(63)) { return exit; }
    if let Err(exit) = ctx.load_const(345, Reg(39), ConstId(51)) { return exit; }
    match ctx.call_method_known(346, MethodSiteId(14), Reg(28), phera_aot_u0_f8::<G>) {
        Ok(347) => {}
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(347, Reg(0), NameId(39)) {
        Ok(348) => {}
        Ok(349) => { break 'b349; }
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(348, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(349, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(350, Reg(28), phera_aot_u0_f8::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 352 }; }
    break 'b377;
    }
    match ctx.instance_of_branch(353, (Reg(27), SymbolId(27)), Target(355), true) {
        Ok(354) => {}
        Ok(355) => { break 'b355; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b376;
    }
    if let Err(exit) = ctx.assign_take(355, Reg(4), Reg(27)) { return exit; }
    match ctx.guard_builtin(356) {
        Ok(357) => {}
        Ok(359) => { break 'b359; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(357, BuiltinUnary::GetClass, Reg(28), Reg(4)) { return exit; }
    break 'b362;
    }
    match ctx.init_call(359, SymbolId(20)) {
        Ok(360) => {}
        Ok(361) => { break 'b361; }
        Ok(362) => { break 'b362; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(360, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(361, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.echo(362, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 364 }; }
    if let Err(exit) = ctx.load_const(364, Reg(28), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(365, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 367 }; }
    match ctx.call_method_at(367, MethodSiteId(15), Reg(28)) {
        Ok(368) => {}
        Ok(370) => { break 'b370; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(368, Reg(4), NameId(9)) {
        Ok(369) => {}
        Ok(370) => { break 'b370; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(369, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.echo(370, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 372 }; }
    if let Err(exit) = ctx.load_const(372, Reg(28), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(373, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 375 }; }
    break 'b377;
    }
    return ctx.interpret_at(376);
    }
    if let Err(exit) = ctx.assign_const(377, Reg(8), ConstId(64)) { return exit; }
    if let Err(exit) = ctx.load_const(378, Reg(29), ConstId(54)) { return exit; }
    match ctx.call_method_known(379, MethodSiteId(16), Reg(29), phera_aot_u0_f8::<G>) {
        Ok(380) => {}
        Ok(384) => { break 'b384; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(380, Reg(0), NameId(39)) {
        Ok(381) => {}
        Ok(382) => { break 'b382; }
        Ok(384) => { break 'b384; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(381, Reg(29)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(382, Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(383, Reg(29), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(384, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 386 }; }
    if let Err(exit) = ctx.load_const(386, Reg(29), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(387, Reg(29)) { return exit; }
    }
    return ctx.return_at(388, None);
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
    (9, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>)),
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
