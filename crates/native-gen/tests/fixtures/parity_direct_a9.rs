//! Generated native AOT unit `parity_direct_a9.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, NativeSiteId, PathId, Reg, StaticId, SymbolId, Target};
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
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(1)) { return exit; }
    match ctx.compare_branch(0, BinaryOp::Identical, Reg(0), Reg(1)) {
        Ok(false) => { break 'b3; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(2)) { return exit; }
    return ctx.return_at(2, Some(Reg(2)));
    }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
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
    'b3: {
    if !direct::holds(BinaryOp::Identical, r0?, &ctx.direct_const(f, ConstId(1))?)? { break 'b3; }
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
        if let Some(value) = value { return ctx.direct_entered(101, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b101: {    'b100: {    'b99: {    'b92: {    'b91: {    'b89: {    'b88: {    'b87: {    'b85: {    'b84: {    'b83: {    'b79: {    'b78: {    'b77: {    'b74: {    'b71: {    'b70: {    'b69: {    'b68: {    'b67: {    'b66: {    'b64: {    'b62: {    'b60: {    'b59: {    'b57: {    'b54: {    'b53: {    'b52: {    'b49: {    'b47: {    'b46: {    'b45: {    'b44: {    'b43: {    'b40: {    'b38: {    'b37: {    'b34: {    'b23: {    'b21: {    'b20: {    'b19: {    'b18: {    'b16: {    'b14: {    'b13: {    'b6: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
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
        34 => break 'b34,
        37 => break 'b37,
        38 => break 'b38,
        40 => break 'b40,
        43 => break 'b43,
        44 => break 'b44,
        45 => break 'b45,
        46 => break 'b46,
        47 => break 'b47,
        49 => break 'b49,
        52 => break 'b52,
        53 => break 'b53,
        54 => break 'b54,
        57 => break 'b57,
        59 => break 'b59,
        60 => break 'b60,
        62 => break 'b62,
        64 => break 'b64,
        66 => break 'b66,
        67 => break 'b67,
        68 => break 'b68,
        69 => break 'b69,
        70 => break 'b70,
        71 => break 'b71,
        74 => break 'b74,
        77 => break 'b77,
        78 => break 'b78,
        79 => break 'b79,
        83 => break 'b83,
        84 => break 'b84,
        85 => break 'b85,
        87 => break 'b87,
        88 => break 'b88,
        89 => break 'b89,
        91 => break 'b91,
        92 => break 'b92,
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
    if let Err(exit) = ctx.move_reg(24, Reg(10), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(25, Reg(11), (Reg(2), Reg(10)), PathId(2), FetchMode::Isset) { return exit; }
    match ctx.is_null(26, Reg(11)) {
        Ok(false) => { break 'b34; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(27, Reg(11), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.identical(28, Reg(10), (Reg(0), Reg(11)), false) { return exit; }
    match ctx.compare_branch(29, BinaryOp::Equal, Reg(9), Reg(10)) {
        Ok(true) => { break 'b54; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(30, Reg(11), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.identical(31, Reg(10), (Reg(0), Reg(11)), false) { return exit; }
    match ctx.compare_branch(32, BinaryOp::Equal, Reg(9), Reg(10)) {
        Ok(true) => { break 'b64; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b89;
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 35 }; }
    if let Err(exit) = ctx.fetch_this(35, Reg(10)) { return exit; }
    match ctx.init_method_call(36, Reg(10), NameId(8)) {
        Ok(37) => {}
        Ok(38) => { break 'b38; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(37, Reg(11), Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_path(38, PathId(3)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(39, Reg(11), phera_aot_u0_f4::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 41 }; }
    if let Err(exit) = ctx.assign_take(41, Reg(3), Reg(11)) { return exit; }
    match ctx.guarded_native_site(42, NativeSiteId(0), Reg(12)) {
        Ok(43) => {}
        Ok(47) => { break 'b47; }
        Ok(44) => { break 'b44; }
        Ok(53) => { break 'b53; }
        Ok(49) => { break 'b49; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b47;
    }
    match ctx.init_call(44, SymbolId(3)) {
        Ok(45) => {}
        Ok(46) => { break 'b46; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(45, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(46, Reg(12)) { return exit; }
    }
    match ctx.is_truthy(47, Reg(12)) {
        Ok(false) => { break 'b52; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 49 }; }
    }
    if let Err(exit) = ctx.move_reg(49, Reg(13), Reg(3)) { return exit; }
    if let Err(exit) = ctx.cast(50, CastKind::Int, Reg(14), Reg(13)) { return exit; }
    return ctx.return_at(51, Some(Reg(14)));
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 53 }; }
    }
    return ctx.return_at(53, Some(Reg(3)));
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 55 }; }
    if let Err(exit) = ctx.load_const(55, Reg(16), ConstId(10)) { return exit; }
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_this() else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f4::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(16)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f4::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(56, Reg(16), value) { return exit; }
            break 'b62;
        }
    }
    match ctx.call_method_known(56, MethodSiteId(0), Reg(16), phera_aot_u0_f4::<G>) {
        Ok(57) => {}
        Ok(62) => { break 'b62; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(57, Reg(15)) { return exit; }
    match ctx.init_method_call(58, Reg(15), NameId(8)) {
        Ok(59) => {}
        Ok(60) => { break 'b60; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(59, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 61 }; }
    if let Err(exit) = ctx.call_prepared_known(61, Reg(16), phera_aot_u0_f4::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(62, BinaryOp::GreaterEqual, Reg(16), Reg(16), 12i32) { return exit; }
    return ctx.return_at(63, Some(Reg(16)));
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 65 }; }
    match ctx.new_object(65, SymbolId(5)) {
        Ok(66) => {}
        Ok(67) => { break 'b67; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(66, ConstId(11)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(67, Reg(18)) { return exit; }
    }
    return ctx.interpret_at(68);
    }
    if let Err(exit) = ctx.clear_set(69, phera_bytecode::RegisterSet { first: Reg(18), others: 1 }) { return exit; }
    }
    break 'b89;
    }
    if let Err(exit) = ctx.instance_of(71, Reg(18), Reg(17), SymbolId(5)) { return exit; }
    match ctx.is_truthy(72, Reg(18)) {
        Ok(true) => { break 'b74; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b88;
    }
    if let Err(exit) = ctx.assign_take(74, Reg(4), Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(75, Reg(20), ConstId(12)) { return exit; }
    match ctx.call_method_at(76, MethodSiteId(1), Reg(21)) {
        Ok(77) => {}
        Ok(79) => { break 'b79; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(77, Reg(4), NameId(9)) {
        Ok(78) => {}
        Ok(79) => { break 'b79; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(78, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.concat(79, Reg(20), Reg(20), Reg(21)) { return exit; }
    if let Err(exit) = ctx.load_const(80, Reg(21), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.concat(81, Reg(20), Reg(20), Reg(21)) { return exit; }
    match ctx.call_method_at(82, MethodSiteId(2), Reg(21)) {
        Ok(83) => {}
        Ok(85) => { break 'b85; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(83, Reg(4), NameId(10)) {
        Ok(84) => {}
        Ok(85) => { break 'b85; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(84, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.concat(85, Reg(20), Reg(20), Reg(21)) { return exit; }
    return ctx.return_at(86, Some(Reg(20)));
    }
    break 'b89;
    }
    return ctx.interpret_at(88);
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 90 }; }
    match ctx.new_object(90, SymbolId(6)) {
        Ok(91) => {}
        Ok(92) => { break 'b92; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(91, Reg(21), ConstId(14)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(92, Reg(22), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.concat(93, Reg(21), Reg(21), Reg(22)) { return exit; }
    if let Err(exit) = ctx.concat(94, Reg(21), Reg(21), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(95, Reg(22), ConstId(16)) { return exit; }
    if let Err(exit) = ctx.concat(96, Reg(21), Reg(21), Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_value(97, Reg(21)) { return exit; }
    if let Err(exit) = ctx.call_prepared(98, Reg(21)) { return exit; }
    }
    return ctx.interpret_at(99);
    }
    if let Err(exit) = ctx.clear_set(100, phera_bytecode::RegisterSet { first: Reg(21), others: 1 }) { return exit; }
    }
    return ctx.return_at(101, None);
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
    let mut r16: Option<Value> = None;
    let mut s3_0: Option<Value> = None;
    let mut s36_0: Option<Value> = None;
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
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r10, value); }
    { let value = direct::index(r2.as_ref()?, r10.as_ref()?, FetchMode::Isset)?; direct::set(&mut r11, value); }
    'b54: {
    'b34: {
    if !direct::is_null(r11.as_ref()?) { break 'b34; }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r11, value); }
    { let value = Value::Bool(direct::holds(BinaryOp::Identical, r0.as_ref()?, r11.as_ref()?)?); direct::set(&mut r10, value); }
    if direct::holds(BinaryOp::Equal, r9.as_ref()?, r10.as_ref()?)? { break 'b54; }
    return None;
    }
    direct::clear(&mut r11);
    { let value = direct::copy(this?); direct::set(&mut r10, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r11, value); }
    s36_0 = Some(direct::index(r2.as_ref()?, r11.as_ref()?, FetchMode::Read)?);
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r10.as_ref()?; let g = ctx.direct_method_named(f, NameId(8), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(s36_0.as_ref()?))?; direct::clear(&mut s36_0); direct::set(&mut r11, value); }
    direct::clear(&mut r10);
    { let value = direct::take(&mut r11)?; direct::set(&mut r3, value); }
    if !ctx.direct_builtin(f, 42) { return None; }
    { let value = ctx.direct_native(f, SymbolId(4), &[Some(direct::copy(r3.as_ref()?))])?; direct::set(&mut r12, value); }
    'b47: {
    break 'b47;
    }
    'b52: {
    if !(direct::truthy(r12.as_ref()?)) { break 'b52; }
    direct::clear(&mut r12);
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r13, value); }
    { let value = direct::cast(CastKind::Int, r13.as_ref()?)?; direct::set(&mut r14, value); }
    { let mut value = direct::take(&mut r14)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r12);
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r11);
    { let value = ctx.direct_const(f, ConstId(10))?; direct::set(&mut r16, value); }
    'b62: {
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = this?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r16.as_ref()?))?; direct::set(&mut r16, value); }
    break 'b62;
    }
    { let value = Value::Bool(direct::holds(BinaryOp::GreaterEqual, r16.as_ref()?, &Value::Int(12i64))?); direct::set(&mut r16, value); }
    { let mut value = direct::take(&mut r16)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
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
            let Some(receiver) = ctx.direct_this() else { break 'direct None };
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
    let mut r2: Option<Value> = None;
    'b6: {
    if RESTARTS_U0_F5.off() { return None; }
    { let receiver = this?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f5::<false>)?; let value = fast_u0_f5::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(direct::copy(r0?)))?; direct::set(&mut r2, value); }
    break 'b6;
    }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A9\Stamp::isoFormat
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b16: {    'b14: {    'b12: {    'b11: {    'b10: {    'b9: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        12 => break 'b12,
        14 => break 'b14,
        16 => break 'b16,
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
    match ctx.guarded_native_site(8, NativeSiteId(0), Reg(3)) {
        Ok(9) => {}
        Ok(14) => { break 'b14; }
        Ok(10) => { break 'b10; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b14;
    }
    match ctx.init_call(10, SymbolId(7)) {
        Ok(11) => {}
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(11, ConstId(19)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(12, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(13, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.concat(14, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(15, Some(Reg(2)));
    }
    return ctx.return_at(16, None);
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
    'b36: {    'b35: {    'b34: {    'b26: {    'b24: {    'b23: {    'b21: {    'b20: {    'b19: {    'b18: {    'b17: {    'b9: {    'b7: {    'b6: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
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
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_this() else { break 'direct None };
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
    if let Err(exit) = ctx.cast(9, CastKind::String, Reg(5), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(10, Reg(6), Reg(5)) { return exit; }
    if let Err(exit) = ctx.move_reg(11, Reg(7), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(12, Reg(3), ConstId(20)) { return exit; }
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
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_this() else { break 'direct None };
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
    if let Err(exit) = ctx.cast(26, CastKind::String, Reg(5), Reg(4)) { return exit; }
    if let Err(exit) = ctx.send_value(27, Reg(5)) { return exit; }
    if let Err(exit) = ctx.send_local(28, Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(29, Reg(3), ConstId(20)) { return exit; }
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
    'b10: {    'b8: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        8 => break 'b8,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guarded_native_site(0, NativeSiteId(0), Reg(1)) {
        Ok(1) => {}
        Ok(8) => { break 'b8; }
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b8;
    }
    match ctx.init_call(2, SymbolId(13)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(3, ConstId(25)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(26)) { return exit; }
    if let Err(exit) = ctx.send_value(5, Reg(2)) { return exit; }
    if let Err(exit) = ctx.send_local(6, Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_prepared(7, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(8, Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(9, Some(Reg(0)));
    }
    return ctx.return_at(10, None);
}

// PHP: A9\spread_sum
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guarded_native_site(0, NativeSiteId(0), Reg(1)) {
        Ok(1) => {}
        Ok(5) => { break 'b5; }
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b5;
    }
    match ctx.init_call(2, SymbolId(15)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(3, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(4, Reg(1)) { return exit; }
    }
    return ctx.return_at(5, Some(Reg(1)));
    }
    return ctx.return_at(6, None);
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
        if let Some(value) = value { return ctx.direct_entered(12, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b12: {    'b8: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        12 => break 'b12,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.concat(1, Reg(2), Reg(0), Reg(3)) { return exit; }
    match ctx.guarded_native_site(2, NativeSiteId(0), Reg(3)) {
        Ok(3) => {}
        Ok(8) => { break 'b8; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b8;
    }
    match ctx.init_call(4, SymbolId(7)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(5, ConstId(19)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(6, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(7, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(9, Reg(3), ConstId(18)) { return exit; }
    if let Err(exit) = ctx.concat(10, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(11, Some(Reg(2)));
    }
    return ctx.return_at(12, None);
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
    { let value = ctx.direct_const(f, ConstId(27))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r0?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    if !ctx.direct_builtin(f, 2) { return None; }
    { let value = ctx.direct_native(f, SymbolId(8), &[Some(ctx.direct_const(f, ConstId(19))?), Some(direct::copy(r1?))])?; direct::set(&mut r3, value); }
    'b8: {
    break 'b8;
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
    'b390: {    'b387: {    'b386: {    'b384: {    'b383: {    'b382: {    'b379: {    'b378: {    'b376: {    'b373: {    'b372: {    'b371: {    'b370: {    'b368: {    'b365: {    'b364: {    'b363: {    'b362: {    'b361: {    'b357: {    'b354: {    'b352: {    'b350: {    'b349: {    'b348: {    'b344: {    'b341: {    'b340: {    'b339: {    'b338: {    'b337: {    'b334: {    'b331: {    'b330: {    'b328: {    'b327: {    'b326: {    'b322: {    'b321: {    'b320: {    'b319: {    'b317: {    'b314: {    'b313: {    'b312: {    'b311: {    'b309: {    'b306: {    'b303: {    'b301: {    'b298: {    'b297: {    'b295: {    'b294: {    'b292: {    'b289: {    'b288: {    'b287: {    'b286: {    'b284: {    'b281: {    'b280: {    'b279: {    'b278: {    'b277: {    'b273: {    'b270: {    'b268: {    'b265: {    'b262: {    'b259: {    'b258: {    'b256: {    'b255: {    'b254: {    'b250: {    'b247: {    'b246: {    'b244: {    'b243: {    'b242: {    'b238: {    'b235: {    'b234: {    'b232: {    'b228: {    'b227: {    'b226: {    'b225: {    'b223: {    'b220: {    'b219: {    'b216: {    'b213: {    'b212: {    'b209: {    'b207: {    'b204: {    'b203: {    'b200: {    'b197: {    'b196: {    'b194: {    'b190: {    'b187: {    'b186: {    'b183: {    'b180: {    'b179: {    'b176: {    'b173: {    'b170: {    'b169: {    'b165: {    'b162: {    'b160: {    'b158: {    'b151: {    'b148: {    'b147: {    'b145: {    'b144: {    'b142: {    'b141: {    'b139: {    'b136: {    'b135: {    'b134: {    'b133: {    'b130: {    'b128: {    'b126: {    'b125: {    'b124: {    'b118: {    'b116: {    'b115: {    'b111: {    'b108: {    'b107: {    'b106: {    'b105: {    'b103: {    'b100: {    'b99: {    'b98: {    'b97: {    'b95: {    'b92: {    'b91: {    'b90: {    'b89: {    'b87: {    'b84: {    'b83: {    'b82: {    'b81: {    'b80: {    'b76: {    'b73: {    'b71: {    'b70: {    'b69: {    'b68: {    'b65: {    'b62: {    'b61: {    'b59: {    'b58: {    'b57: {    'b53: {    'b50: {    'b49: {    'b47: {    'b46: {    'b45: {    'b41: {    'b38: {    'b35: {    'b34: {    'b30: {    'b29: {    'b28: {    'b27: {    'b24: {    'b23: {    'b22: {    'b15: {    'b13: {    'b11: {    'b10: {    'b9: {    'b8: {    'b7: {    'b5: {    'b2: {    'b1: {    'b0: {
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
        225 => break 'b225,
        226 => break 'b226,
        227 => break 'b227,
        228 => break 'b228,
        232 => break 'b232,
        234 => break 'b234,
        235 => break 'b235,
        238 => break 'b238,
        242 => break 'b242,
        243 => break 'b243,
        244 => break 'b244,
        246 => break 'b246,
        247 => break 'b247,
        250 => break 'b250,
        254 => break 'b254,
        255 => break 'b255,
        256 => break 'b256,
        258 => break 'b258,
        259 => break 'b259,
        262 => break 'b262,
        265 => break 'b265,
        268 => break 'b268,
        270 => break 'b270,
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
        306 => break 'b306,
        309 => break 'b309,
        311 => break 'b311,
        312 => break 'b312,
        313 => break 'b313,
        314 => break 'b314,
        317 => break 'b317,
        319 => break 'b319,
        320 => break 'b320,
        321 => break 'b321,
        322 => break 'b322,
        326 => break 'b326,
        327 => break 'b327,
        328 => break 'b328,
        330 => break 'b330,
        331 => break 'b331,
        334 => break 'b334,
        337 => break 'b337,
        338 => break 'b338,
        339 => break 'b339,
        340 => break 'b340,
        341 => break 'b341,
        344 => break 'b344,
        348 => break 'b348,
        349 => break 'b349,
        350 => break 'b350,
        352 => break 'b352,
        354 => break 'b354,
        357 => break 'b357,
        361 => break 'b361,
        362 => break 'b362,
        363 => break 'b363,
        364 => break 'b364,
        365 => break 'b365,
        368 => break 'b368,
        370 => break 'b370,
        371 => break 'b371,
        372 => break 'b372,
        373 => break 'b373,
        376 => break 'b376,
        378 => break 'b378,
        379 => break 'b379,
        382 => break 'b382,
        383 => break 'b383,
        384 => break 'b384,
        386 => break 'b386,
        387 => break 'b387,
        390 => break 'b390,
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
    if let Err(exit) = ctx.load_const(3, Reg(10), ConstId(31)) { return exit; }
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
    if let Err(exit) = ctx.load_const(25, Reg(15), ConstId(32)) { return exit; }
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
    if let Err(exit) = ctx.load_const(39, Reg(17), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(40, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 42 }; }
    if let Err(exit) = ctx.load_const(42, Reg(17), ConstId(34)) { return exit; }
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
    if let Err(exit) = ctx.load_const(51, Reg(17), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(52, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 54 }; }
    if let Err(exit) = ctx.load_const(54, Reg(17), ConstId(36)) { return exit; }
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
    if let Err(exit) = ctx.load_const(63, Reg(17), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(64, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 66 }; }
    if let Err(exit) = ctx.load_const(66, Reg(18), ConstId(37)) { return exit; }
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
    if let Err(exit) = ctx.load_const(85, Reg(19), ConstId(38)) { return exit; }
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
    if let Err(exit) = ctx.load_const(93, Reg(19), ConstId(39)) { return exit; }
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
    if let Err(exit) = ctx.load_const(101, Reg(19), ConstId(33)) { return exit; }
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
    if let Err(exit) = ctx.load_const(109, Reg(21), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.echo(110, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 112 }; }
    if let Err(exit) = ctx.load_const(112, Reg(21), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(113, Reg(22), (Reg(5), Reg(21)), PathId(2), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(114, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(115, phera_bytecode::RegisterSet { first: Reg(21), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(116, Reg(21), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(117, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 119 }; }
    if let Err(exit) = ctx.load_const(119, Reg(21), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(120, Reg(22), (Reg(5), Reg(21)), PathId(3), FetchMode::Quiet) { return exit; }
    match ctx.is_null(121, Reg(22)) {
        Ok(false) => { break 'b124; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(122, Reg(23), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.move_reg(123, Reg(22), Reg(23)) { return exit; }
    }
    if let Err(exit) = ctx.echo(124, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(125, phera_bytecode::RegisterSet { first: Reg(21), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(126, Reg(21), ConstId(33)) { return exit; }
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
    if let Err(exit) = ctx.load_const(137, Reg(21), ConstId(33)) { return exit; }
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
    if let Err(exit) = ctx.load_const(149, Reg(21), ConstId(33)) { return exit; }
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
    if let Err(exit) = ctx.load_const(158, Reg(41), ConstId(45)) { return exit; }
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
    if let Err(exit) = ctx.load_const(160, Reg(41), ConstId(46)) { return exit; }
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
    if let Err(exit) = ctx.load_const(163, Reg(41), ConstId(47)) { return exit; }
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
    if let Err(exit) = ctx.load_const(174, Reg(28), ConstId(33)) { return exit; }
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
    if let Err(exit) = ctx.load_const(181, Reg(28), ConstId(35)) { return exit; }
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
    if let Err(exit) = ctx.load_const(188, Reg(28), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(189, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 191 }; }
    if ctx.load_int(Reg(28), 0i64) { return CompiledExit::Destructors { ip: 192 }; }
    if let Err(exit) = ctx.assign_reg(192, Reg(3), Reg(28)) { return exit; }
    break 'b209;
    }
    if let Err(exit) = ctx.load_const(194, Reg(41), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(195, FunctionId(12), (Reg(41), 1), (false, Reg(29)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(196, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 198 }; }
    if let Err(exit) = ctx.load_const(198, Reg(29), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(199, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 201 }; }
    if let Err(exit) = ctx.load_const(201, Reg(41), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(202, FunctionId(12), (Reg(41), 1), (false, Reg(29)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(203, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 205 }; }
    if let Err(exit) = ctx.load_const(205, Reg(29), ConstId(33)) { return exit; }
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
    if let Err(exit) = ctx.load_const(210, Reg(41), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(211, FunctionId(14), (Reg(41), 1), (false, Reg(31)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(212, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 214 }; }
    if let Err(exit) = ctx.load_const(214, Reg(31), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(215, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 217 }; }
    if let Err(exit) = ctx.load_const(217, Reg(41), ConstId(51)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(218, FunctionId(14), (Reg(41), 1), (false, Reg(31)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(219, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 221 }; }
    if let Err(exit) = ctx.load_const(221, Reg(31), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(222, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 224 }; }
    match ctx.guarded_native_site(224, NativeSiteId(0), Reg(31)) {
        Ok(225) => {}
        Ok(232) => { break 'b232; }
        Ok(226) => { break 'b226; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b232;
    }
    match ctx.init_call(226, SymbolId(25)) {
        Ok(227) => {}
        Ok(228) => { break 'b228; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(32), 1i64) { return CompiledExit::Destructors { ip: 228 }; }
    }
    if let Err(exit) = ctx.send_value(228, Reg(32)) { return exit; }
    if ctx.load_int(Reg(32), 10i64) { return CompiledExit::Destructors { ip: 230 }; }
    if let Err(exit) = ctx.send_value(230, Reg(32)) { return exit; }
    if let Err(exit) = ctx.call_prepared(231, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(232, Reg(41), Reg(31)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(233, FunctionId(14), (Reg(41), 1), (false, Reg(31)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(234, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 236 }; }
    if let Err(exit) = ctx.load_const(236, Reg(31), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(237, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 239 }; }
    if let Err(exit) = ctx.load_const(239, Reg(31), ConstId(52)) { return exit; }
    if let Err(exit) = ctx.load_const(240, Reg(46), ConstId(53)) { return exit; }
    match ctx.call_method_known(241, MethodSiteId(8), Reg(31), phera_aot_u0_f8::<G>) {
        Ok(242) => {}
        Ok(246) => { break 'b246; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(242, Reg(0), NameId(39)) {
        Ok(243) => {}
        Ok(244) => { break 'b244; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(243, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(244, Reg(46)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(245, Reg(31), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(246, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 248 }; }
    if let Err(exit) = ctx.load_const(248, Reg(31), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(249, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 251 }; }
    if let Err(exit) = ctx.load_const(251, Reg(31), ConstId(54)) { return exit; }
    if let Err(exit) = ctx.load_const(252, Reg(47), ConstId(55)) { return exit; }
    match ctx.call_method_known(253, MethodSiteId(9), Reg(31), phera_aot_u0_f8::<G>) {
        Ok(254) => {}
        Ok(258) => { break 'b258; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(254, Reg(0), NameId(39)) {
        Ok(255) => {}
        Ok(256) => { break 'b256; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(255, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(256, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(257, Reg(31), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(258, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 260 }; }
    if let Err(exit) = ctx.load_const(260, Reg(31), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(261, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 263 }; }
    if let Err(exit) = ctx.load_const(263, Reg(41), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(264, FunctionId(14), (Reg(41), 1), (false, Reg(32)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 266 }; }
    if let Err(exit) = ctx.load_const(266, Reg(32), ConstId(57)) { return exit; }
    if let Err(exit) = ctx.echo(267, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 269 }; }
    break 'b295;
    }
    if let Err(exit) = ctx.instance_of(270, Reg(32), Reg(31), SymbolId(27)) { return exit; }
    match ctx.is_truthy(271, Reg(32)) {
        Ok(true) => { break 'b273; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b294;
    }
    if let Err(exit) = ctx.assign_take(273, Reg(4), Reg(31)) { return exit; }
    match ctx.guard_builtin(274) {
        Ok(275) => {}
        Ok(277) => { break 'b277; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(275, BuiltinUnary::GetClass, Reg(33), Reg(4)) { return exit; }
    break 'b280;
    }
    match ctx.init_call(277, SymbolId(20)) {
        Ok(278) => {}
        Ok(279) => { break 'b279; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(278, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(279, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(280, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 282 }; }
    if let Err(exit) = ctx.load_const(282, Reg(33), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(283, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 285 }; }
    match ctx.call_method_at(285, MethodSiteId(10), Reg(33)) {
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
    if let Err(exit) = ctx.call_prepared(287, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(288, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 290 }; }
    if let Err(exit) = ctx.load_const(290, Reg(33), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(291, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 293 }; }
    break 'b295;
    }
    return ctx.interpret_at(294);
    }
    if let Err(exit) = ctx.load_const(295, Reg(41), ConstId(58)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(296, FunctionId(14), (Reg(41), 1), (false, Reg(34)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(297, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 299 }; }
    if let Err(exit) = ctx.load_const(299, Reg(34), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(300, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 302 }; }
    break 'b320;
    }
    if let Err(exit) = ctx.instance_of(303, Reg(34), Reg(33), SymbolId(28)) { return exit; }
    match ctx.is_truthy(304, Reg(34)) {
        Ok(true) => { break 'b306; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b319;
    }
    if let Err(exit) = ctx.assign_take(306, Reg(4), Reg(33)) { return exit; }
    if let Err(exit) = ctx.load_const(307, Reg(35), ConstId(59)) { return exit; }
    if let Err(exit) = ctx.echo(308, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 310 }; }
    match ctx.call_method_at(310, MethodSiteId(11), Reg(35)) {
        Ok(311) => {}
        Ok(313) => { break 'b313; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(311, Reg(4), NameId(9)) {
        Ok(312) => {}
        Ok(313) => { break 'b313; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(312, Reg(35)) { return exit; }
    }
    if let Err(exit) = ctx.echo(313, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 315 }; }
    if let Err(exit) = ctx.load_const(315, Reg(35), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(316, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 318 }; }
    break 'b320;
    }
    return ctx.interpret_at(319);
    }
    match ctx.new_object(320, SymbolId(29)) {
        Ok(321) => {}
        Ok(322) => { break 'b322; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(321, Reg(35)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(322, Reg(7), Reg(35)) { return exit; }
    if let Err(exit) = ctx.load_const(323, Reg(36), ConstId(60)) { return exit; }
    if let Err(exit) = ctx.load_const(324, Reg(48), ConstId(61)) { return exit; }
    match ctx.call_method_known(325, MethodSiteId(12), Reg(36), phera_aot_u0_f17::<G>) {
        Ok(326) => {}
        Ok(330) => { break 'b330; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(326, Reg(7), NameId(40)) {
        Ok(327) => {}
        Ok(328) => { break 'b328; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(327, Reg(36)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(328, Reg(48)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(329, Reg(36), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(330, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 332 }; }
    if let Err(exit) = ctx.load_const(332, Reg(36), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(333, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 335 }; }
    if let Err(exit) = ctx.load_const(335, Reg(36), ConstId(62)) { return exit; }
    match ctx.call_method_known(336, MethodSiteId(13), Reg(36), phera_aot_u0_f19::<G>) {
        Ok(337) => {}
        Ok(340) => { break 'b340; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(337, Reg(7), NameId(41)) {
        Ok(338) => {}
        Ok(339) => { break 'b339; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(338, Reg(36)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(339, Reg(36), phera_aot_u0_f19::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(340, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 342 }; }
    if let Err(exit) = ctx.load_const(342, Reg(36), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(343, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 345 }; }
    if let Err(exit) = ctx.load_const(345, Reg(37), ConstId(63)) { return exit; }
    if let Err(exit) = ctx.load_const(346, Reg(49), ConstId(51)) { return exit; }
    match ctx.call_method_known(347, MethodSiteId(14), Reg(37), phera_aot_u0_f8::<G>) {
        Ok(348) => {}
        Ok(352) => { break 'b352; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(348, Reg(0), NameId(39)) {
        Ok(349) => {}
        Ok(350) => { break 'b350; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(349, Reg(37)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(350, Reg(49)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(351, Reg(37), phera_aot_u0_f8::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(37)) { return CompiledExit::Destructors { ip: 353 }; }
    break 'b379;
    }
    if let Err(exit) = ctx.instance_of(354, Reg(37), Reg(36), SymbolId(27)) { return exit; }
    match ctx.is_truthy(355, Reg(37)) {
        Ok(true) => { break 'b357; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b378;
    }
    if let Err(exit) = ctx.assign_take(357, Reg(4), Reg(36)) { return exit; }
    match ctx.guard_builtin(358) {
        Ok(359) => {}
        Ok(361) => { break 'b361; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(359, BuiltinUnary::GetClass, Reg(38), Reg(4)) { return exit; }
    break 'b364;
    }
    match ctx.init_call(361, SymbolId(20)) {
        Ok(362) => {}
        Ok(363) => { break 'b363; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(362, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(363, Reg(38)) { return exit; }
    }
    if let Err(exit) = ctx.echo(364, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 366 }; }
    if let Err(exit) = ctx.load_const(366, Reg(38), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(367, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 369 }; }
    match ctx.call_method_at(369, MethodSiteId(15), Reg(38)) {
        Ok(370) => {}
        Ok(372) => { break 'b372; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(370, Reg(4), NameId(9)) {
        Ok(371) => {}
        Ok(372) => { break 'b372; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(371, Reg(38)) { return exit; }
    }
    if let Err(exit) = ctx.echo(372, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 374 }; }
    if let Err(exit) = ctx.load_const(374, Reg(38), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(375, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 377 }; }
    break 'b379;
    }
    return ctx.interpret_at(378);
    }
    if let Err(exit) = ctx.assign_const(379, Reg(8), ConstId(64)) { return exit; }
    if let Err(exit) = ctx.load_const(380, Reg(39), ConstId(54)) { return exit; }
    match ctx.call_method_known(381, MethodSiteId(16), Reg(39), phera_aot_u0_f8::<G>) {
        Ok(382) => {}
        Ok(386) => { break 'b386; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(382, Reg(0), NameId(39)) {
        Ok(383) => {}
        Ok(384) => { break 'b384; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(383, Reg(39)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(384, Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(385, Reg(39), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(386, Reg(39)) { return exit; }
    }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 388 }; }
    if let Err(exit) = ctx.load_const(388, Reg(39), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(389, Reg(39)) { return exit; }
    }
    return ctx.return_at(390, None);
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
