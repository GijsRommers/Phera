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
        if let Some(value) = value { return ctx.direct_entered(103, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b103: {    'b102: {    'b101: {    'b95: {    'b94: {    'b93: {    'b91: {    'b90: {    'b89: {    'b87: {    'b86: {    'b85: {    'b81: {    'b80: {    'b79: {    'b76: {    'b73: {    'b72: {    'b71: {    'b70: {    'b69: {    'b68: {    'b66: {    'b64: {    'b62: {    'b61: {    'b59: {    'b56: {    'b54: {    'b49: {    'b48: {    'b47: {    'b46: {    'b45: {    'b40: {    'b38: {    'b37: {    'b34: {    'b23: {    'b21: {    'b20: {    'b19: {    'b18: {    'b16: {    'b14: {    'b13: {    'b6: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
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
        45 => break 'b45,
        46 => break 'b46,
        47 => break 'b47,
        48 => break 'b48,
        49 => break 'b49,
        54 => break 'b54,
        56 => break 'b56,
        59 => break 'b59,
        61 => break 'b61,
        62 => break 'b62,
        64 => break 'b64,
        66 => break 'b66,
        68 => break 'b68,
        69 => break 'b69,
        70 => break 'b70,
        71 => break 'b71,
        72 => break 'b72,
        73 => break 'b73,
        76 => break 'b76,
        79 => break 'b79,
        80 => break 'b80,
        81 => break 'b81,
        85 => break 'b85,
        86 => break 'b86,
        87 => break 'b87,
        89 => break 'b89,
        90 => break 'b90,
        91 => break 'b91,
        93 => break 'b93,
        94 => break 'b94,
        95 => break 'b95,
        101 => break 'b101,
        102 => break 'b102,
        103 => break 'b103,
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
        Ok(16) => { break 'b16; }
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
    if let Err(exit) = ctx.load_const(21, Reg(7), ConstId(6)) { return exit; }
    return ctx.interpret_at(22);
    }
    if ctx.load_bool(Reg(8), true) { return CompiledExit::Destructors { ip: 24 }; }
    if let Err(exit) = ctx.move_reg(24, Reg(9), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(25, Reg(10), (Reg(2), Reg(9)), PathId(2), FetchMode::Isset) { return exit; }
    match ctx.is_null(26, Reg(10)) {
        Ok(false) => { break 'b34; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(27, Reg(10), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.identical(28, Reg(9), (Reg(0), Reg(10)), false) { return exit; }
    match ctx.compare_branch(29, BinaryOp::Equal, Reg(8), Reg(9)) {
        Ok(true) => { break 'b56; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(30, Reg(10), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.identical(31, Reg(9), (Reg(0), Reg(10)), false) { return exit; }
    match ctx.compare_branch(32, BinaryOp::Equal, Reg(8), Reg(9)) {
        Ok(true) => { break 'b66; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b91;
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 35 }; }
    if let Err(exit) = ctx.fetch_this(35, Reg(9)) { return exit; }
    match ctx.init_method_call(36, Reg(9), NameId(8)) {
        Ok(37) => {}
        Ok(38) => { break 'b38; }
        Ok(40) => { break 'b40; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(37, Reg(10), Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_path(38, PathId(3)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(39, Reg(10), phera_aot_u0_f4::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 41 }; }
    if let Err(exit) = ctx.assign_take(41, Reg(3), Reg(10)) { return exit; }
    match ctx.guard_builtin(42) {
        Ok(43) => {}
        Ok(46) => { break 'b46; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(43, Reg(19), Reg(3)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(44, SymbolId(4), (Reg(19), 1), Reg(9), CallResult::Used) { return exit; }
    }
    break 'b49;
    }
    match ctx.init_call(46, SymbolId(3)) {
        Ok(47) => {}
        Ok(48) => { break 'b48; }
        Ok(49) => { break 'b49; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(47, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(48, Reg(9)) { return exit; }
    }
    match ctx.is_truthy(49, Reg(9)) {
        Ok(false) => { break 'b54; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Err(exit) = ctx.move_reg(51, Reg(9), Reg(3)) { return exit; }
    if let Err(exit) = ctx.cast(52, CastKind::Int, Reg(10), Reg(9)) { return exit; }
    return ctx.return_at(53, Some(Reg(10)));
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 55 }; }
    return ctx.return_at(55, Some(Reg(3)));
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 57 }; }
    if let Err(exit) = ctx.load_const(57, Reg(11), ConstId(10)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(58, Reg(11), value) { return exit; }
            break 'b64;
        }
    }
    match ctx.call_method_known(58, MethodSiteId(0), Reg(11), phera_aot_u0_f4::<G>) {
        Ok(59) => {}
        Ok(64) => { break 'b64; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(59, Reg(10)) { return exit; }
    match ctx.init_method_call(60, Reg(10), NameId(8)) {
        Ok(61) => {}
        Ok(62) => { break 'b62; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(61, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.call_prepared_known(63, Reg(11), phera_aot_u0_f4::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(64, BinaryOp::GreaterEqual, Reg(11), Reg(11), 12i32) { return exit; }
    return ctx.return_at(65, Some(Reg(11)));
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 67 }; }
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
    break 'b91;
    }
    if let Err(exit) = ctx.instance_of(73, Reg(13), Reg(12), SymbolId(5)) { return exit; }
    match ctx.is_truthy(74, Reg(13)) {
        Ok(true) => { break 'b76; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b90;
    }
    if let Err(exit) = ctx.assign_take(76, Reg(4), Reg(12)) { return exit; }
    if let Err(exit) = ctx.load_const(77, Reg(15), ConstId(12)) { return exit; }
    match ctx.call_method_at(78, MethodSiteId(1), Reg(16)) {
        Ok(79) => {}
        Ok(81) => { break 'b81; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(79, Reg(4), NameId(9)) {
        Ok(80) => {}
        Ok(81) => { break 'b81; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(80, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.concat(81, Reg(15), Reg(15), Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(82, Reg(16), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.concat(83, Reg(15), Reg(15), Reg(16)) { return exit; }
    match ctx.call_method_at(84, MethodSiteId(2), Reg(16)) {
        Ok(85) => {}
        Ok(87) => { break 'b87; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(85, Reg(4), NameId(10)) {
        Ok(86) => {}
        Ok(87) => { break 'b87; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(86, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.concat(87, Reg(15), Reg(15), Reg(16)) { return exit; }
    return ctx.return_at(88, Some(Reg(15)));
    }
    break 'b91;
    }
    return ctx.interpret_at(90);
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 92 }; }
    match ctx.new_object(92, SymbolId(6)) {
        Ok(93) => {}
        Ok(94) => { break 'b94; }
        Ok(95) => { break 'b95; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(93, Reg(16), ConstId(14)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(94, Reg(17), ConstId(15)) { return exit; }
    }
    if let Err(exit) = ctx.concat(95, Reg(16), Reg(16), Reg(17)) { return exit; }
    if let Err(exit) = ctx.concat(96, Reg(16), Reg(16), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(97, Reg(17), ConstId(16)) { return exit; }
    if let Err(exit) = ctx.concat(98, Reg(16), Reg(16), Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_value(99, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(100, Reg(16)) { return exit; }
    }
    return ctx.interpret_at(101);
    }
    if let Err(exit) = ctx.clear_set(102, phera_bytecode::RegisterSet { first: Reg(16), others: 1 }) { return exit; }
    }
    return ctx.interpret_at(103);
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
    { let value = Value::Bool(true); direct::set(&mut r8, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r9, value); }
    { let value = direct::index(r2.as_ref()?, r9.as_ref()?, FetchMode::Isset)?; direct::set(&mut r10, value); }
    'b56: {
    'b34: {
    if !direct::is_null(r10.as_ref()?) { break 'b34; }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r10, value); }
    { let value = Value::Bool(direct::holds(BinaryOp::Identical, r0.as_ref()?, r10.as_ref()?)?); direct::set(&mut r9, value); }
    if direct::holds(BinaryOp::Equal, r8.as_ref()?, r9.as_ref()?)? { break 'b56; }
    return None;
    }
    direct::clear(&mut r10);
    { let value = direct::copy(this?); direct::set(&mut r9, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r10, value); }
    s36_0 = Some(direct::index(r2.as_ref()?, r10.as_ref()?, FetchMode::Read)?);
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r9.as_ref()?; let g = ctx.direct_method_named(f, NameId(8), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(s36_0.as_ref()?))?; direct::clear(&mut s36_0); direct::set(&mut r10, value); }
    direct::clear(&mut r9);
    { let value = direct::take(&mut r10)?; direct::set(&mut r3, value); }
    if !ctx.direct_builtin(f, 42) { return None; }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r19, value); }
    { let value = ctx.direct_native(f, SymbolId(4), &[r19.take()])?; direct::set(&mut r9, value); }
    'b49: {
    break 'b49;
    }
    'b54: {
    if !(direct::condition(r9.as_ref()?)?) { break 'b54; }
    direct::clear(&mut r9);
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r9, value); }
    { let value = direct::cast(CastKind::Int, r9.as_ref()?)?; direct::set(&mut r10, value); }
    { let mut value = direct::take(&mut r10)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r9);
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r10);
    { let value = ctx.direct_const(f, ConstId(10))?; direct::set(&mut r11, value); }
    'b64: {
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r10.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r11.as_ref()?))?; direct::set(&mut r11, value); }
    break 'b64;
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
    'b391: {    'b388: {    'b387: {    'b385: {    'b384: {    'b383: {    'b380: {    'b379: {    'b377: {    'b374: {    'b373: {    'b372: {    'b371: {    'b369: {    'b366: {    'b365: {    'b364: {    'b363: {    'b362: {    'b358: {    'b355: {    'b353: {    'b351: {    'b350: {    'b349: {    'b345: {    'b342: {    'b341: {    'b340: {    'b339: {    'b338: {    'b335: {    'b332: {    'b331: {    'b329: {    'b328: {    'b327: {    'b323: {    'b322: {    'b321: {    'b320: {    'b318: {    'b315: {    'b314: {    'b313: {    'b312: {    'b310: {    'b307: {    'b304: {    'b302: {    'b299: {    'b298: {    'b296: {    'b295: {    'b293: {    'b290: {    'b289: {    'b288: {    'b287: {    'b285: {    'b282: {    'b281: {    'b280: {    'b279: {    'b278: {    'b274: {    'b271: {    'b269: {    'b266: {    'b263: {    'b260: {    'b259: {    'b257: {    'b256: {    'b255: {    'b251: {    'b248: {    'b247: {    'b245: {    'b244: {    'b243: {    'b239: {    'b236: {    'b235: {    'b233: {    'b229: {    'b228: {    'b227: {    'b226: {    'b221: {    'b218: {    'b217: {    'b214: {    'b211: {    'b210: {    'b207: {    'b205: {    'b202: {    'b201: {    'b198: {    'b195: {    'b194: {    'b192: {    'b188: {    'b185: {    'b184: {    'b181: {    'b178: {    'b177: {    'b174: {    'b171: {    'b168: {    'b164: {    'b161: {    'b159: {    'b157: {    'b150: {    'b147: {    'b146: {    'b144: {    'b143: {    'b141: {    'b140: {    'b138: {    'b135: {    'b134: {    'b133: {    'b132: {    'b129: {    'b127: {    'b125: {    'b124: {    'b123: {    'b117: {    'b115: {    'b114: {    'b110: {    'b107: {    'b106: {    'b105: {    'b104: {    'b102: {    'b99: {    'b98: {    'b97: {    'b96: {    'b94: {    'b91: {    'b90: {    'b89: {    'b88: {    'b86: {    'b83: {    'b82: {    'b81: {    'b80: {    'b79: {    'b75: {    'b72: {    'b70: {    'b69: {    'b68: {    'b67: {    'b64: {    'b61: {    'b60: {    'b58: {    'b57: {    'b56: {    'b52: {    'b49: {    'b48: {    'b46: {    'b45: {    'b44: {    'b40: {    'b37: {    'b34: {    'b30: {    'b29: {    'b28: {    'b27: {    'b24: {    'b23: {    'b22: {    'b15: {    'b13: {    'b11: {    'b10: {    'b9: {    'b8: {    'b7: {    'b5: {    'b2: {    'b1: {    'b0: {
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
        75 => break 'b75,
        79 => break 'b79,
        80 => break 'b80,
        81 => break 'b81,
        82 => break 'b82,
        83 => break 'b83,
        86 => break 'b86,
        88 => break 'b88,
        89 => break 'b89,
        90 => break 'b90,
        91 => break 'b91,
        94 => break 'b94,
        96 => break 'b96,
        97 => break 'b97,
        98 => break 'b98,
        99 => break 'b99,
        102 => break 'b102,
        104 => break 'b104,
        105 => break 'b105,
        106 => break 'b106,
        107 => break 'b107,
        110 => break 'b110,
        114 => break 'b114,
        115 => break 'b115,
        117 => break 'b117,
        123 => break 'b123,
        124 => break 'b124,
        125 => break 'b125,
        127 => break 'b127,
        129 => break 'b129,
        132 => break 'b132,
        133 => break 'b133,
        134 => break 'b134,
        135 => break 'b135,
        138 => break 'b138,
        140 => break 'b140,
        141 => break 'b141,
        143 => break 'b143,
        144 => break 'b144,
        146 => break 'b146,
        147 => break 'b147,
        150 => break 'b150,
        157 => break 'b157,
        159 => break 'b159,
        161 => break 'b161,
        164 => break 'b164,
        168 => break 'b168,
        171 => break 'b171,
        174 => break 'b174,
        177 => break 'b177,
        178 => break 'b178,
        181 => break 'b181,
        184 => break 'b184,
        185 => break 'b185,
        188 => break 'b188,
        192 => break 'b192,
        194 => break 'b194,
        195 => break 'b195,
        198 => break 'b198,
        201 => break 'b201,
        202 => break 'b202,
        205 => break 'b205,
        207 => break 'b207,
        210 => break 'b210,
        211 => break 'b211,
        214 => break 'b214,
        217 => break 'b217,
        218 => break 'b218,
        221 => break 'b221,
        226 => break 'b226,
        227 => break 'b227,
        228 => break 'b228,
        229 => break 'b229,
        233 => break 'b233,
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
        274 => break 'b274,
        278 => break 'b278,
        279 => break 'b279,
        280 => break 'b280,
        281 => break 'b281,
        282 => break 'b282,
        285 => break 'b285,
        287 => break 'b287,
        288 => break 'b288,
        289 => break 'b289,
        290 => break 'b290,
        293 => break 'b293,
        295 => break 'b295,
        296 => break 'b296,
        298 => break 'b298,
        299 => break 'b299,
        302 => break 'b302,
        304 => break 'b304,
        307 => break 'b307,
        310 => break 'b310,
        312 => break 'b312,
        313 => break 'b313,
        314 => break 'b314,
        315 => break 'b315,
        318 => break 'b318,
        320 => break 'b320,
        321 => break 'b321,
        322 => break 'b322,
        323 => break 'b323,
        327 => break 'b327,
        328 => break 'b328,
        329 => break 'b329,
        331 => break 'b331,
        332 => break 'b332,
        335 => break 'b335,
        338 => break 'b338,
        339 => break 'b339,
        340 => break 'b340,
        341 => break 'b341,
        342 => break 'b342,
        345 => break 'b345,
        349 => break 'b349,
        350 => break 'b350,
        351 => break 'b351,
        353 => break 'b353,
        355 => break 'b355,
        358 => break 'b358,
        362 => break 'b362,
        363 => break 'b363,
        364 => break 'b364,
        365 => break 'b365,
        366 => break 'b366,
        369 => break 'b369,
        371 => break 'b371,
        372 => break 'b372,
        373 => break 'b373,
        374 => break 'b374,
        377 => break 'b377,
        379 => break 'b379,
        380 => break 'b380,
        383 => break 'b383,
        384 => break 'b384,
        385 => break 'b385,
        387 => break 'b387,
        388 => break 'b388,
        391 => break 'b391,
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
    if let Err(exit) = ctx.send_value(11, Reg(11)) { return exit; }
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
    if ctx.load_int(Reg(37), 4i64) { return CompiledExit::Destructors { ip: 43 }; }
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
    if let Err(exit) = ctx.send_value(46, Reg(37)) { return exit; }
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
    if ctx.load_int(Reg(38), 5i64) { return CompiledExit::Destructors { ip: 55 }; }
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
    if let Err(exit) = ctx.send_value(58, Reg(38)) { return exit; }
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
    break 'b133;
    }
    if let Err(exit) = ctx.instance_of(72, Reg(13), Reg(12), SymbolId(6)) { return exit; }
    match ctx.is_truthy(73, Reg(13)) {
        Ok(true) => { break 'b75; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b132;
    }
    if let Err(exit) = ctx.assign_take(75, Reg(4), Reg(12)) { return exit; }
    match ctx.guard_builtin(76) {
        Ok(77) => {}
        Ok(79) => { break 'b79; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(77, BuiltinUnary::GetClass, Reg(14), Reg(4)) { return exit; }
    break 'b82;
    }
    match ctx.init_call(79, SymbolId(20)) {
        Ok(80) => {}
        Ok(81) => { break 'b81; }
        Ok(82) => { break 'b82; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(80, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(81, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(82, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 84 }; }
    if let Err(exit) = ctx.load_const(84, Reg(14), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(85, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 87 }; }
    match ctx.call_method_at(87, MethodSiteId(5), Reg(14)) {
        Ok(88) => {}
        Ok(90) => { break 'b90; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(88, Reg(4), NameId(9)) {
        Ok(89) => {}
        Ok(90) => { break 'b90; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(89, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(90, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 92 }; }
    if let Err(exit) = ctx.load_const(92, Reg(14), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.echo(93, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 95 }; }
    match ctx.call_method_at(95, MethodSiteId(6), Reg(14)) {
        Ok(96) => {}
        Ok(98) => { break 'b98; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(96, Reg(4), NameId(10)) {
        Ok(97) => {}
        Ok(98) => { break 'b98; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(97, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(98, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 100 }; }
    if let Err(exit) = ctx.load_const(100, Reg(14), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(101, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 103 }; }
    match ctx.call_method_at(103, MethodSiteId(7), Reg(14)) {
        Ok(104) => {}
        Ok(106) => { break 'b106; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(104, Reg(4), NameId(38)) {
        Ok(105) => {}
        Ok(106) => { break 'b106; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(105, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(106, IterId(15), Reg(14)) { return exit; }
    }
    match ctx.iter_next(107, IterId(15), Reg(5), Target(129)) {
        Ok(108) => {}
        Ok(129) => { break 'b129; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(108, Reg(16), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.echo(109, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 111 }; }
    if let Err(exit) = ctx.load_const(111, Reg(16), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(112, Reg(17), (Reg(5), Reg(16)), PathId(2), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(113, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(114, phera_bytecode::RegisterSet { first: Reg(16), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(115, Reg(16), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(116, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 118 }; }
    if let Err(exit) = ctx.load_const(118, Reg(16), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(119, Reg(17), (Reg(5), Reg(16)), PathId(3), FetchMode::Quiet) { return exit; }
    match ctx.is_null(120, Reg(17)) {
        Ok(false) => { break 'b123; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(121, Reg(18), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.move_reg(122, Reg(17), Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(123, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(124, phera_bytecode::RegisterSet { first: Reg(16), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(125, Reg(16), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(126, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 128 }; }
    if let Some(exit) = ctx.check_yield(107) { return exit; } state = 107; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(129, IterId(15)) { return exit; }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 131 }; }
    break 'b133;
    }
    return ctx.interpret_at(132);
    }
    if let Err(exit) = ctx.fetch_prop_at(133, (Reg(16), Reg(0)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(134, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 136 }; }
    if let Err(exit) = ctx.load_const(136, Reg(16), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(137, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 139 }; }
    if let Err(exit) = ctx.call_direct_compiled(139, FunctionId(9), (Reg(34), 0), (false, Reg(16)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(140, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 142 }; }
    if let Err(exit) = ctx.call_direct_compiled(142, FunctionId(9), (Reg(34), 0), (false, Reg(16)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(143, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 145 }; }
    if let Err(exit) = ctx.call_direct_compiled(145, FunctionId(9), (Reg(34), 0), (false, Reg(16)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(146, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 148 }; }
    if let Err(exit) = ctx.load_const(148, Reg(16), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(149, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 151 }; }
    if ctx.load_int(Reg(16), 0i64) { return CompiledExit::Destructors { ip: 152 }; }
    if let Err(exit) = ctx.assign_reg(152, Reg(6), Reg(16)) { return exit; }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 154 }; }
    if ctx.load_int(Reg(19), 0i64) { return CompiledExit::Destructors { ip: 155 }; }
    if let Err(exit) = ctx.assign_reg(155, Reg(3), Reg(19)) { return exit; }
    break 'b168;
    }
    if let Err(exit) = ctx.load_const(157, Reg(34), ConstId(45)) { return exit; }
    'c158: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(158, Reg(19), value) { return exit; }
            break 'c158;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(158, FunctionId(10), (Reg(34), 1), (false, Reg(19)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.load_const(159, Reg(34), ConstId(46)) { return exit; }
    'c160: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(160, Reg(20), value) { return exit; }
            break 'c160;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(160, FunctionId(10), (Reg(34), 1), (false, Reg(20)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(161, BinaryOp::Add, Reg(19), Reg(19), Reg(20)) { return exit; }
    if let Err(exit) = ctx.load_const(162, Reg(34), ConstId(47)) { return exit; }
    'c163: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(163, Reg(20), value) { return exit; }
            break 'c163;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(163, FunctionId(10), (Reg(34), 1), (false, Reg(20)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(164, BinaryOp::Add, Reg(19), Reg(19), Reg(20)) { return exit; }
    if let Err(exit) = ctx.assign_op(165, BinaryOp::Add, (Reg(6), Reg(19)), true) { return exit; }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 167 }; }
    if let Err(exit) = ctx.inc_dec_local(167, IncDec::PostIncrement, Reg(21), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(168, BinaryOp::Less, Reg(3), 200i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(157) { return exit; } state = 157; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(169, Reg(22), Reg(6)) { return exit; }
    if let Err(exit) = ctx.echo(170, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 172 }; }
    if let Err(exit) = ctx.load_const(172, Reg(22), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(173, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 175 }; }
    if ctx.load_int(Reg(34), 3i64) { return CompiledExit::Destructors { ip: 176 }; }
    'c176: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(176, Reg(22), value) { return exit; }
            break 'c176;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(176, FunctionId(11), (Reg(34), 1), (false, Reg(22)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(177, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 179 }; }
    if let Err(exit) = ctx.load_const(179, Reg(22), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(180, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 182 }; }
    if ctx.load_int(Reg(34), 1i64) { return CompiledExit::Destructors { ip: 183 }; }
    'c183: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(183, Reg(22), value) { return exit; }
            break 'c183;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(183, FunctionId(11), (Reg(34), 1), (false, Reg(22)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(184, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 186 }; }
    if let Err(exit) = ctx.load_const(186, Reg(22), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(187, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 189 }; }
    if ctx.load_int(Reg(22), 0i64) { return CompiledExit::Destructors { ip: 190 }; }
    if let Err(exit) = ctx.assign_reg(190, Reg(3), Reg(22)) { return exit; }
    break 'b207;
    }
    if let Err(exit) = ctx.load_const(192, Reg(34), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(193, FunctionId(12), (Reg(34), 1), (false, Reg(22)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(194, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 196 }; }
    if let Err(exit) = ctx.load_const(196, Reg(22), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(197, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 199 }; }
    if let Err(exit) = ctx.load_const(199, Reg(34), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(200, FunctionId(12), (Reg(34), 1), (false, Reg(22)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(201, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 203 }; }
    if let Err(exit) = ctx.load_const(203, Reg(22), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(204, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 206 }; }
    if let Err(exit) = ctx.inc_dec_local(206, IncDec::PostIncrement, Reg(23), Reg(3)) { return exit; }
    }
    match ctx.compare_int_branch(207, BinaryOp::Less, Reg(3), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(192) { return exit; } state = 192; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(208, Reg(34), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(209, FunctionId(14), (Reg(34), 1), (false, Reg(24)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(210, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 212 }; }
    if let Err(exit) = ctx.load_const(212, Reg(24), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(213, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 215 }; }
    if let Err(exit) = ctx.load_const(215, Reg(34), ConstId(51)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(216, FunctionId(14), (Reg(34), 1), (false, Reg(24)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(217, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 219 }; }
    if let Err(exit) = ctx.load_const(219, Reg(24), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(220, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 222 }; }
    match ctx.guard_builtin(222) {
        Ok(223) => {}
        Ok(227) => { break 'b227; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(35), 1i64) { return CompiledExit::Destructors { ip: 224 }; }
    if ctx.load_int(Reg(36), 10i64) { return CompiledExit::Destructors { ip: 225 }; }
    if let Err(exit) = ctx.call_native_direct(225, SymbolId(26), (Reg(35), 2), Reg(24), CallResult::Used) { return exit; }
    }
    break 'b233;
    }
    match ctx.init_call(227, SymbolId(25)) {
        Ok(228) => {}
        Ok(229) => { break 'b229; }
        Ok(233) => { break 'b233; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(25), 1i64) { return CompiledExit::Destructors { ip: 229 }; }
    }
    if let Err(exit) = ctx.send_value(229, Reg(25)) { return exit; }
    if ctx.load_int(Reg(25), 10i64) { return CompiledExit::Destructors { ip: 231 }; }
    if let Err(exit) = ctx.send_value(231, Reg(25)) { return exit; }
    if let Err(exit) = ctx.call_prepared(232, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(233, Reg(34), Reg(24)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(234, FunctionId(14), (Reg(34), 1), (false, Reg(24)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(235, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 237 }; }
    if let Err(exit) = ctx.load_const(237, Reg(24), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(238, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 240 }; }
    if let Err(exit) = ctx.load_const(240, Reg(24), ConstId(52)) { return exit; }
    if let Err(exit) = ctx.load_const(241, Reg(39), ConstId(53)) { return exit; }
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
    if let Err(exit) = ctx.send_value(245, Reg(39)) { return exit; }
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
    if let Err(exit) = ctx.load_const(253, Reg(40), ConstId(55)) { return exit; }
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
    if let Err(exit) = ctx.send_value(257, Reg(40)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(258, Reg(24), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(259, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 261 }; }
    if let Err(exit) = ctx.load_const(261, Reg(24), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(262, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 264 }; }
    if let Err(exit) = ctx.load_const(264, Reg(34), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(265, FunctionId(14), (Reg(34), 1), (false, Reg(25)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 267 }; }
    if let Err(exit) = ctx.load_const(267, Reg(25), ConstId(57)) { return exit; }
    if let Err(exit) = ctx.echo(268, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 270 }; }
    break 'b296;
    }
    if let Err(exit) = ctx.instance_of(271, Reg(25), Reg(24), SymbolId(27)) { return exit; }
    match ctx.is_truthy(272, Reg(25)) {
        Ok(true) => { break 'b274; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b295;
    }
    if let Err(exit) = ctx.assign_take(274, Reg(4), Reg(24)) { return exit; }
    match ctx.guard_builtin(275) {
        Ok(276) => {}
        Ok(278) => { break 'b278; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(276, BuiltinUnary::GetClass, Reg(26), Reg(4)) { return exit; }
    break 'b281;
    }
    match ctx.init_call(278, SymbolId(20)) {
        Ok(279) => {}
        Ok(280) => { break 'b280; }
        Ok(281) => { break 'b281; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(279, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(280, Reg(26)) { return exit; }
    }
    if let Err(exit) = ctx.echo(281, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 283 }; }
    if let Err(exit) = ctx.load_const(283, Reg(26), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(284, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 286 }; }
    match ctx.call_method_at(286, MethodSiteId(10), Reg(26)) {
        Ok(287) => {}
        Ok(289) => { break 'b289; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(287, Reg(4), NameId(9)) {
        Ok(288) => {}
        Ok(289) => { break 'b289; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(288, Reg(26)) { return exit; }
    }
    if let Err(exit) = ctx.echo(289, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 291 }; }
    if let Err(exit) = ctx.load_const(291, Reg(26), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(292, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 294 }; }
    break 'b296;
    }
    return ctx.interpret_at(295);
    }
    if let Err(exit) = ctx.load_const(296, Reg(34), ConstId(58)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(297, FunctionId(14), (Reg(34), 1), (false, Reg(27)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(298, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 300 }; }
    if let Err(exit) = ctx.load_const(300, Reg(27), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(301, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 303 }; }
    break 'b321;
    }
    if let Err(exit) = ctx.instance_of(304, Reg(27), Reg(26), SymbolId(28)) { return exit; }
    match ctx.is_truthy(305, Reg(27)) {
        Ok(true) => { break 'b307; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b320;
    }
    if let Err(exit) = ctx.assign_take(307, Reg(4), Reg(26)) { return exit; }
    if let Err(exit) = ctx.load_const(308, Reg(28), ConstId(59)) { return exit; }
    if let Err(exit) = ctx.echo(309, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 311 }; }
    match ctx.call_method_at(311, MethodSiteId(11), Reg(28)) {
        Ok(312) => {}
        Ok(314) => { break 'b314; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(312, Reg(4), NameId(9)) {
        Ok(313) => {}
        Ok(314) => { break 'b314; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(313, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.echo(314, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 316 }; }
    if let Err(exit) = ctx.load_const(316, Reg(28), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(317, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 319 }; }
    break 'b321;
    }
    return ctx.interpret_at(320);
    }
    match ctx.new_object(321, SymbolId(29)) {
        Ok(322) => {}
        Ok(323) => { break 'b323; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(322, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(323, Reg(7), Reg(28)) { return exit; }
    if let Err(exit) = ctx.load_const(324, Reg(29), ConstId(60)) { return exit; }
    if let Err(exit) = ctx.load_const(325, Reg(41), ConstId(61)) { return exit; }
    match ctx.call_method_known(326, MethodSiteId(12), Reg(29), phera_aot_u0_f17::<G>) {
        Ok(327) => {}
        Ok(331) => { break 'b331; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(327, Reg(7), NameId(40)) {
        Ok(328) => {}
        Ok(329) => { break 'b329; }
        Ok(331) => { break 'b331; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(328, Reg(29)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(329, Reg(41)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(330, Reg(29), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(331, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 333 }; }
    if let Err(exit) = ctx.load_const(333, Reg(29), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(334, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 336 }; }
    if let Err(exit) = ctx.load_const(336, Reg(29), ConstId(62)) { return exit; }
    match ctx.call_method_known(337, MethodSiteId(13), Reg(29), phera_aot_u0_f19::<G>) {
        Ok(338) => {}
        Ok(341) => { break 'b341; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(338, Reg(7), NameId(41)) {
        Ok(339) => {}
        Ok(340) => { break 'b340; }
        Ok(341) => { break 'b341; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(339, Reg(29)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(340, Reg(29), phera_aot_u0_f19::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(341, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 343 }; }
    if let Err(exit) = ctx.load_const(343, Reg(29), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(344, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 346 }; }
    if let Err(exit) = ctx.load_const(346, Reg(30), ConstId(63)) { return exit; }
    if let Err(exit) = ctx.load_const(347, Reg(42), ConstId(51)) { return exit; }
    match ctx.call_method_known(348, MethodSiteId(14), Reg(30), phera_aot_u0_f8::<G>) {
        Ok(349) => {}
        Ok(353) => { break 'b353; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(349, Reg(0), NameId(39)) {
        Ok(350) => {}
        Ok(351) => { break 'b351; }
        Ok(353) => { break 'b353; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(350, Reg(30)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(351, Reg(42)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(352, Reg(30), phera_aot_u0_f8::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(30)) { return CompiledExit::Destructors { ip: 354 }; }
    break 'b380;
    }
    if let Err(exit) = ctx.instance_of(355, Reg(30), Reg(29), SymbolId(27)) { return exit; }
    match ctx.is_truthy(356, Reg(30)) {
        Ok(true) => { break 'b358; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b379;
    }
    if let Err(exit) = ctx.assign_take(358, Reg(4), Reg(29)) { return exit; }
    match ctx.guard_builtin(359) {
        Ok(360) => {}
        Ok(362) => { break 'b362; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(360, BuiltinUnary::GetClass, Reg(31), Reg(4)) { return exit; }
    break 'b365;
    }
    match ctx.init_call(362, SymbolId(20)) {
        Ok(363) => {}
        Ok(364) => { break 'b364; }
        Ok(365) => { break 'b365; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(363, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(364, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.echo(365, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 367 }; }
    if let Err(exit) = ctx.load_const(367, Reg(31), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(368, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 370 }; }
    match ctx.call_method_at(370, MethodSiteId(15), Reg(31)) {
        Ok(371) => {}
        Ok(373) => { break 'b373; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(371, Reg(4), NameId(9)) {
        Ok(372) => {}
        Ok(373) => { break 'b373; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(372, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.echo(373, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 375 }; }
    if let Err(exit) = ctx.load_const(375, Reg(31), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(376, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 378 }; }
    break 'b380;
    }
    return ctx.interpret_at(379);
    }
    if let Err(exit) = ctx.assign_const(380, Reg(8), ConstId(64)) { return exit; }
    if let Err(exit) = ctx.load_const(381, Reg(32), ConstId(54)) { return exit; }
    match ctx.call_method_known(382, MethodSiteId(16), Reg(32), phera_aot_u0_f8::<G>) {
        Ok(383) => {}
        Ok(387) => { break 'b387; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(383, Reg(0), NameId(39)) {
        Ok(384) => {}
        Ok(385) => { break 'b385; }
        Ok(387) => { break 'b387; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(384, Reg(32)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(385, Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(386, Reg(32), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(387, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 389 }; }
    if let Err(exit) = ctx.load_const(389, Reg(32), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(390, Reg(32)) { return exit; }
    }
    return ctx.return_at(391, None);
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
