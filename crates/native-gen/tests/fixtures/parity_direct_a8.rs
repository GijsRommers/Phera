//! Generated native AOT unit `parity_direct_a8.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, TypeMask};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Iter, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_int(Reg(0), 3i64) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.interpret_at(1);
    }
    return ctx.interpret_at(2);
    }
    return ctx.interpret_at(3);
    }
    return ctx.interpret_at(4);
    }
    return ctx.interpret_at(5);
    }
    return ctx.interpret_at(6);
    }
    return ctx.interpret_at(7);
    }
    if let Err(exit) = ctx.call_direct_compiled(8, FunctionId(55), (Reg(3), 0), (false, Reg(1)), phera_aot_u0_f56::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 10 }; }
    if ctx.load_int(Reg(1), 1i64) { return CompiledExit::Destructors { ip: 11 }; }
    return ctx.return_at(11, Some(Reg(1)));
}

// PHP: Shadow\strlen
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f1::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_int(Reg(1), -1i64) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: Shadow\strlen (direct form)
pub fn fast_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F1.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F1.give_up(); return None; }
    let value = fast_u0_f1_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F1.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f1_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    return Some(Value::Int(-1i64));
    return None;
}

// PHP: Shadow\size
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f2::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    'b7: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::Strlen, Reg(1), Reg(0)) { return exit; }
    break 'b5;
    }
    'c3: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(2), value) { return exit; }
            break 'c3;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(3, FunctionId(0), (Reg(0), 1), (true, Reg(2)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.move_reg(4, Reg(1), Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 6 }; }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
}

static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: Shadow\size (direct form)
pub fn fast_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F2.give_up(); return None; }
    let value = fast_u0_f2_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::builtin(BuiltinUnary::Strlen, r0.as_ref()?)?; direct::set(&mut r1, value); }
    'b5: {
    break 'b5;
    }
    direct::clear(&mut r2);
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\size
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f3::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    'b9: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::Strlen, Reg(1), Reg(0)) { return exit; }
    break 'b7;
    }
    match ctx.init_call(3, SymbolId(2)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(5, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(6, Reg(1), Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 8 }; }
    return ctx.return_at(8, Some(Reg(1)));
    }
    return ctx.return_at(9, None);
}

static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: App\size (direct form)
pub fn fast_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F3.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F3.give_up(); return None; }
    let value = fast_u0_f3_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F3.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f3_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::builtin(BuiltinUnary::Strlen, r0.as_ref()?)?; direct::set(&mut r1, value); }
    'b7: {
    break 'b7;
    }
    direct::clear(&mut r2);
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\kind
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f4::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(102, value); }
    }
    'b102: {    'b99: {    'b98: {    'b97: {    'b96: {    'b95: {    'b91: {    'b90: {    'b89: {    'b84: {    'b83: {    'b82: {    'b81: {    'b80: {    'b77: {    'b76: {    'b75: {    'b72: {    'b71: {    'b70: {    'b69: {    'b68: {    'b65: {    'b64: {    'b63: {    'b58: {    'b57: {    'b56: {    'b55: {    'b54: {    'b51: {    'b50: {    'b49: {    'b46: {    'b45: {    'b44: {    'b43: {    'b42: {    'b35: {    'b34: {    'b33: {    'b32: {    'b31: {    'b28: {    'b27: {    'b26: {    'b21: {    'b20: {    'b19: {    'b18: {    'b17: {    'b14: {    'b13: {    'b12: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        26 => break 'b26,
        27 => break 'b27,
        28 => break 'b28,
        31 => break 'b31,
        32 => break 'b32,
        33 => break 'b33,
        34 => break 'b34,
        35 => break 'b35,
        42 => break 'b42,
        43 => break 'b43,
        44 => break 'b44,
        45 => break 'b45,
        46 => break 'b46,
        49 => break 'b49,
        50 => break 'b50,
        51 => break 'b51,
        54 => break 'b54,
        55 => break 'b55,
        56 => break 'b56,
        57 => break 'b57,
        58 => break 'b58,
        63 => break 'b63,
        64 => break 'b64,
        65 => break 'b65,
        68 => break 'b68,
        69 => break 'b69,
        70 => break 'b70,
        71 => break 'b71,
        72 => break 'b72,
        75 => break 'b75,
        76 => break 'b76,
        77 => break 'b77,
        80 => break 'b80,
        81 => break 'b81,
        82 => break 'b82,
        83 => break 'b83,
        84 => break 'b84,
        89 => break 'b89,
        90 => break 'b90,
        91 => break 'b91,
        95 => break 'b95,
        96 => break 'b96,
        97 => break 'b97,
        98 => break 'b98,
        99 => break 'b99,
        102 => break 'b102,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::TypeCheck(TypeMask(8)), Reg(1), Reg(0)) { return exit; }
    break 'b7;
    }
    match ctx.init_call(3, SymbolId(3)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(5, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(6, Reg(1), Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 8 }; }
    match ctx.is_truthy(8, Reg(1)) {
        Ok(false) => { break 'b13; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.load_const(10, Reg(1), ConstId(0)) { return exit; }
    return ctx.return_at(11, Some(Reg(1)));
    }
    break 'b14;
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 14 }; }
    }
    match ctx.guard_builtin(14) {
        Ok(15) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(15, BuiltinUnary::TypeCheck(TypeMask(32)), Reg(2), Reg(0)) { return exit; }
    break 'b21;
    }
    match ctx.init_call(17, SymbolId(4)) {
        Ok(18) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(18, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(19, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(20, Reg(2), Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 22 }; }
    match ctx.is_truthy(22, Reg(2)) {
        Ok(false) => { break 'b27; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 24 }; }
    if let Err(exit) = ctx.load_const(24, Reg(2), ConstId(1)) { return exit; }
    return ctx.return_at(25, Some(Reg(2)));
    }
    break 'b28;
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 28 }; }
    }
    match ctx.guard_builtin(28) {
        Ok(29) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(29, BuiltinUnary::TypeCheck(TypeMask(64)), Reg(3), Reg(0)) { return exit; }
    break 'b35;
    }
    match ctx.init_call(31, SymbolId(5)) {
        Ok(32) => {}
        Ok(33) => { break 'b33; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(32, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(33, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(34, Reg(3), Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 36 }; }
    match ctx.is_truthy(36, Reg(3)) {
        Ok(false) => { break 'b50; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 38 }; }
    if let Err(exit) = ctx.load_const(38, Reg(3), ConstId(2)) { return exit; }
    match ctx.guard_builtin(39) {
        Ok(40) => {}
        Ok(42) => { break 'b42; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(40, BuiltinUnary::Count, Reg(4), Reg(0)) { return exit; }
    break 'b46;
    }
    match ctx.init_call(42, SymbolId(6)) {
        Ok(43) => {}
        Ok(44) => { break 'b44; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(43, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(44, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(45, Reg(4), Reg(5)) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 47 }; }
    if let Err(exit) = ctx.concat(47, Reg(3), Reg(3), Reg(4)) { return exit; }
    return ctx.return_at(48, Some(Reg(3)));
    }
    break 'b51;
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 51 }; }
    }
    match ctx.guard_builtin(51) {
        Ok(52) => {}
        Ok(54) => { break 'b54; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(52, BuiltinUnary::TypeCheck(TypeMask(6)), Reg(4), Reg(0)) { return exit; }
    break 'b58;
    }
    match ctx.init_call(54, SymbolId(7)) {
        Ok(55) => {}
        Ok(56) => { break 'b56; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(55, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(56, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(57, Reg(4), Reg(5)) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 59 }; }
    match ctx.is_truthy(59, Reg(4)) {
        Ok(false) => { break 'b64; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 61 }; }
    if let Err(exit) = ctx.load_const(61, Reg(4), ConstId(3)) { return exit; }
    return ctx.return_at(62, Some(Reg(4)));
    }
    break 'b65;
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 65 }; }
    }
    match ctx.guard_builtin(65) {
        Ok(66) => {}
        Ok(68) => { break 'b68; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    match ctx.is_null(66, Reg(0)) {
        Ok(false) => { break 'b76; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    break 'b72;
    }
    match ctx.init_call(68, SymbolId(8)) {
        Ok(69) => {}
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(69, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(70, Reg(5)) { return exit; }
    }
    match ctx.is_truthy(71, Reg(5)) {
        Ok(false) => { break 'b76; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 73 }; }
    if let Err(exit) = ctx.load_const(73, Reg(5), ConstId(4)) { return exit; }
    return ctx.return_at(74, Some(Reg(5)));
    }
    break 'b77;
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 77 }; }
    }
    match ctx.guard_builtin(77) {
        Ok(78) => {}
        Ok(80) => { break 'b80; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(78, BuiltinUnary::TypeCheck(TypeMask(16)), Reg(6), Reg(0)) { return exit; }
    break 'b84;
    }
    match ctx.init_call(80, SymbolId(9)) {
        Ok(81) => {}
        Ok(82) => { break 'b82; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(81, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(82, Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(83, Reg(6), Reg(7)) { return exit; }
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 85 }; }
    match ctx.is_truthy(85, Reg(6)) {
        Ok(false) => { break 'b90; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 87 }; }
    if let Err(exit) = ctx.load_const(87, Reg(6), ConstId(5)) { return exit; }
    return ctx.return_at(88, Some(Reg(6)));
    }
    break 'b91;
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 91 }; }
    }
    if let Err(exit) = ctx.load_const(91, Reg(7), ConstId(6)) { return exit; }
    match ctx.guard_builtin(92) {
        Ok(93) => {}
        Ok(95) => { break 'b95; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(93, BuiltinUnary::GetClass, Reg(8), Reg(0)) { return exit; }
    break 'b99;
    }
    match ctx.init_call(95, SymbolId(10)) {
        Ok(96) => {}
        Ok(97) => { break 'b97; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(96, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(97, Reg(9)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(98, Reg(8), Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 100 }; }
    if let Err(exit) = ctx.concat(100, Reg(7), Reg(7), Reg(8)) { return exit; }
    return ctx.return_at(101, Some(Reg(7)));
    }
    return ctx.return_at(102, None);
}

static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: App\kind (direct form)
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut r9: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(8), r0.as_ref()?)?); direct::set(&mut r1, value); }
    'b7: {
    break 'b7;
    }
    direct::clear(&mut r2);
    'b13: {
    if !(direct::truthy(r1.as_ref()?)) { break 'b13; }
    direct::clear(&mut r1);
    return Some(ctx.direct_const(f, ConstId(0))?);
    }
    direct::clear(&mut r1);
    if !ctx.direct_builtin(f, 14) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(32), r0.as_ref()?)?); direct::set(&mut r2, value); }
    'b21: {
    break 'b21;
    }
    direct::clear(&mut r3);
    'b27: {
    if !(direct::truthy(r2.as_ref()?)) { break 'b27; }
    direct::clear(&mut r2);
    return Some(ctx.direct_const(f, ConstId(1))?);
    }
    direct::clear(&mut r2);
    if !ctx.direct_builtin(f, 28) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(64), r0.as_ref()?)?); direct::set(&mut r3, value); }
    'b35: {
    break 'b35;
    }
    direct::clear(&mut r4);
    'b50: {
    if !(direct::truthy(r3.as_ref()?)) { break 'b50; }
    direct::clear(&mut r3);
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set(&mut r3, value); }
    if !ctx.direct_builtin(f, 39) { return None; }
    { let value = direct::builtin(BuiltinUnary::Count, r0.as_ref()?)?; direct::set(&mut r4, value); }
    'b46: {
    break 'b46;
    }
    direct::clear(&mut r5);
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    }
    direct::clear(&mut r3);
    if !ctx.direct_builtin(f, 51) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(6), r0.as_ref()?)?); direct::set(&mut r4, value); }
    'b58: {
    break 'b58;
    }
    direct::clear(&mut r5);
    'b64: {
    if !(direct::truthy(r4.as_ref()?)) { break 'b64; }
    direct::clear(&mut r4);
    return Some(ctx.direct_const(f, ConstId(3))?);
    }
    direct::clear(&mut r4);
    if !ctx.direct_builtin(f, 65) { return None; }
    'b76: {
    if !direct::is_null(r0.as_ref()?) { break 'b76; }
    'b72: {
    break 'b72;
    }
    direct::clear(&mut r5);
    return Some(ctx.direct_const(f, ConstId(4))?);
    }
    direct::clear(&mut r5);
    if !ctx.direct_builtin(f, 77) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(16), r0.as_ref()?)?); direct::set(&mut r6, value); }
    'b84: {
    break 'b84;
    }
    direct::clear(&mut r7);
    'b90: {
    if !(direct::truthy(r6.as_ref()?)) { break 'b90; }
    direct::clear(&mut r6);
    return Some(ctx.direct_const(f, ConstId(5))?);
    }
    direct::clear(&mut r6);
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set(&mut r7, value); }
    if !ctx.direct_builtin(f, 92) { return None; }
    { let value = direct::builtin(BuiltinUnary::GetClass, r0.as_ref()?)?; direct::set(&mut r8, value); }
    'b99: {
    break 'b99;
    }
    direct::clear(&mut r9);
    { let value = direct::binary(BinaryOp::Concat, r7.as_ref()?, r8.as_ref()?)?; direct::set(&mut r7, value); }
    return Some(direct::take(&mut r7)?);
    return None;
}

// PHP: App\text
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f5::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(99, value); }
    }
    'b99: {    'b98: {    'b97: {    'b96: {    'b95: {    'b92: {    'b91: {    'b89: {    'b88: {    'b87: {    'b85: {    'b79: {    'b78: {    'b74: {    'b73: {    'b71: {    'b70: {    'b69: {    'b67: {    'b63: {    'b62: {    'b61: {    'b59: {    'b58: {    'b57: {    'b56: {    'b55: {    'b49: {    'b48: {    'b46: {    'b45: {    'b44: {    'b42: {    'b38: {    'b37: {    'b36: {    'b34: {    'b33: {    'b32: {    'b31: {    'b30: {    'b28: {    'b22: {    'b21: {    'b19: {    'b18: {    'b17: {    'b15: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        15 => break 'b15,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        21 => break 'b21,
        22 => break 'b22,
        28 => break 'b28,
        30 => break 'b30,
        31 => break 'b31,
        32 => break 'b32,
        33 => break 'b33,
        34 => break 'b34,
        36 => break 'b36,
        37 => break 'b37,
        38 => break 'b38,
        42 => break 'b42,
        44 => break 'b44,
        45 => break 'b45,
        46 => break 'b46,
        48 => break 'b48,
        49 => break 'b49,
        55 => break 'b55,
        56 => break 'b56,
        57 => break 'b57,
        58 => break 'b58,
        59 => break 'b59,
        61 => break 'b61,
        62 => break 'b62,
        63 => break 'b63,
        67 => break 'b67,
        69 => break 'b69,
        70 => break 'b70,
        71 => break 'b71,
        73 => break 'b73,
        74 => break 'b74,
        78 => break 'b78,
        79 => break 'b79,
        85 => break 'b85,
        87 => break 'b87,
        88 => break 'b88,
        89 => break 'b89,
        91 => break 'b91,
        92 => break 'b92,
        95 => break 'b95,
        96 => break 'b96,
        97 => break 'b97,
        98 => break 'b98,
        99 => break 'b99,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(1, Reg(10), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(12), (Reg(10), 1), Reg(3), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(3, Reg(2), Reg(3)) { return exit; }
    break 'b9;
    }
    match ctx.init_call(5, SymbolId(11)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(6, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(7, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(8, Reg(2), Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.assign_take(10, Reg(1), Reg(2)) { return exit; }
    match ctx.guard_builtin(11) {
        Ok(12) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(12, Reg(10), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(13, Reg(11), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(14, SymbolId(14), (Reg(10), 2), Reg(5), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(15, Reg(4), Reg(5)) { return exit; }
    break 'b22;
    }
    match ctx.init_call(17, SymbolId(13)) {
        Ok(18) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(18, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(19, ConstId(7)) { return exit; }
    if let Err(exit) = ctx.call_prepared(20, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(21, Reg(4), Reg(5)) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 23 }; }
    match ctx.is_truthy(23, Reg(4)) {
        Ok(false) => { break 'b37; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 25 }; }
    match ctx.guard_builtin(25) {
        Ok(26) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(26, Reg(10), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(27, SymbolId(16), (Reg(10), 1), Reg(5), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(28, Reg(4), Reg(5)) { return exit; }
    break 'b34;
    }
    match ctx.init_call(30, SymbolId(15)) {
        Ok(31) => {}
        Ok(32) => { break 'b32; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(31, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(32, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(33, Reg(4), Reg(5)) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 35 }; }
    return ctx.return_at(35, Some(Reg(4)));
    }
    break 'b38;
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 38 }; }
    }
    match ctx.guard_builtin(38) {
        Ok(39) => {}
        Ok(44) => { break 'b44; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(39, Reg(10), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(40, Reg(11), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(41, SymbolId(18), (Reg(10), 2), Reg(6), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(42, Reg(5), Reg(6)) { return exit; }
    break 'b49;
    }
    match ctx.init_call(44, SymbolId(17)) {
        Ok(45) => {}
        Ok(46) => { break 'b46; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(45, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(46, ConstId(8)) { return exit; }
    if let Err(exit) = ctx.call_prepared(47, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(48, Reg(5), Reg(6)) { return exit; }
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 50 }; }
    match ctx.is_truthy(50, Reg(5)) {
        Ok(false) => { break 'b62; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 52 }; }
    match ctx.guard_builtin(52) {
        Ok(53) => {}
        Ok(55) => { break 'b55; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(53, BuiltinUnary::StrToLower, Reg(5), Reg(1)) { return exit; }
    break 'b59;
    }
    match ctx.init_call(55, SymbolId(19)) {
        Ok(56) => {}
        Ok(57) => { break 'b57; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(56, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(57, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(58, Reg(5), Reg(6)) { return exit; }
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 60 }; }
    return ctx.return_at(60, Some(Reg(5)));
    }
    break 'b63;
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 63 }; }
    }
    match ctx.guard_builtin(63) {
        Ok(64) => {}
        Ok(69) => { break 'b69; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(64, Reg(10), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(65, Reg(11), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(66, SymbolId(21), (Reg(10), 2), Reg(8), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(67, Reg(7), Reg(8)) { return exit; }
    break 'b74;
    }
    match ctx.init_call(69, SymbolId(20)) {
        Ok(70) => {}
        Ok(71) => { break 'b71; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(70, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(71, ConstId(9)) { return exit; }
    if let Err(exit) = ctx.call_prepared(72, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(73, Reg(7), Reg(8)) { return exit; }
    }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 75 }; }
    match ctx.is_truthy(75, Reg(7)) {
        Ok(false) => { break 'b97; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 77 }; }
    match ctx.init_call(77, SymbolId(22)) {
        Ok(78) => {}
        Ok(79) => { break 'b79; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(78, Reg(1)) { return exit; }
    }
    if ctx.load_int(Reg(7), 0i64) { return CompiledExit::Destructors { ip: 80 }; }
    if let Err(exit) = ctx.send_value(80, Reg(7)) { return exit; }
    match ctx.guard_builtin(81) {
        Ok(82) => {}
        Ok(87) => { break 'b87; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(82, Reg(10), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(83, Reg(11), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(84, SymbolId(24), (Reg(10), 2), Reg(8), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(85, Reg(7), Reg(8)) { return exit; }
    break 'b92;
    }
    match ctx.init_call(87, SymbolId(23)) {
        Ok(88) => {}
        Ok(89) => { break 'b89; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(88, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(89, ConstId(9)) { return exit; }
    if let Err(exit) = ctx.call_prepared(90, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(91, Reg(7), Reg(8)) { return exit; }
    }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 93 }; }
    if let Err(exit) = ctx.send_value(93, Reg(7)) { return exit; }
    if let Err(exit) = ctx.call_prepared(94, Reg(7)) { return exit; }
    }
    return ctx.return_at(95, Some(Reg(7)));
    }
    break 'b98;
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 98 }; }
    }
    return ctx.return_at(98, Some(Reg(1)));
    }
    return ctx.return_at(99, None);
}

static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: App\text (direct form)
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
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut r10: Option<Value> = None;
    let mut r11: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r10, value); }
    { let value = ctx.direct_native(f, SymbolId(12), &[r10.take()])?; direct::set(&mut r3, value); }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r2, value); }
    'b9: {
    break 'b9;
    }
    direct::clear(&mut r3);
    { let value = direct::take(&mut r2)?; direct::set(&mut r1, value); }
    if !ctx.direct_builtin(f, 11) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r10, value); }
    { let value = ctx.direct_const(f, ConstId(7))?; direct::set(&mut r11, value); }
    { let value = ctx.direct_native(f, SymbolId(14), &[r10.take(), r11.take()])?; direct::set(&mut r5, value); }
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r4, value); }
    'b22: {
    break 'b22;
    }
    direct::clear(&mut r5);
    'b37: {
    if !(direct::truthy(r4.as_ref()?)) { break 'b37; }
    direct::clear(&mut r4);
    if !ctx.direct_builtin(f, 25) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r10, value); }
    { let value = ctx.direct_native(f, SymbolId(16), &[r10.take()])?; direct::set(&mut r5, value); }
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r4, value); }
    'b34: {
    break 'b34;
    }
    direct::clear(&mut r5);
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r4);
    if !ctx.direct_builtin(f, 38) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r10, value); }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r11, value); }
    { let value = ctx.direct_native(f, SymbolId(18), &[r10.take(), r11.take()])?; direct::set(&mut r6, value); }
    { let value = direct::copy(r6.as_ref()?); direct::set(&mut r5, value); }
    'b49: {
    break 'b49;
    }
    direct::clear(&mut r6);
    'b62: {
    if !(direct::truthy(r5.as_ref()?)) { break 'b62; }
    direct::clear(&mut r5);
    if !ctx.direct_builtin(f, 52) { return None; }
    { let value = direct::builtin(BuiltinUnary::StrToLower, r1.as_ref()?)?; direct::set(&mut r5, value); }
    'b59: {
    break 'b59;
    }
    direct::clear(&mut r6);
    { let mut value = direct::take(&mut r5)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r5);
    if !ctx.direct_builtin(f, 63) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r10, value); }
    { let value = ctx.direct_const(f, ConstId(9))?; direct::set(&mut r11, value); }
    { let value = ctx.direct_native(f, SymbolId(21), &[r10.take(), r11.take()])?; direct::set(&mut r8, value); }
    { let value = direct::copy(r8.as_ref()?); direct::set(&mut r7, value); }
    'b74: {
    break 'b74;
    }
    direct::clear(&mut r8);
    'b97: {
    if !(direct::truthy(r7.as_ref()?)) { break 'b97; }
    direct::clear(&mut r7);
    return None;
    }
    direct::clear(&mut r7);
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: App\pick
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f6::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(54, value); }
    }
    'b54: {    'b53: {    'b51: {    'b46: {    'b40: {    'b39: {    'b38: {    'b32: {    'b31: {    'b23: {    'b22: {    'b21: {    'b17: {    'b16: {    'b15: {    'b9: {    'b8: {    'b6: {    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        9 => break 'b9,
        15 => break 'b15,
        16 => break 'b16,
        17 => break 'b17,
        21 => break 'b21,
        22 => break 'b22,
        23 => break 'b23,
        31 => break 'b31,
        32 => break 'b32,
        38 => break 'b38,
        39 => break 'b39,
        40 => break 'b40,
        46 => break 'b46,
        51 => break 'b51,
        53 => break 'b53,
        54 => break 'b54,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.array_key_exists(1, Reg(3), Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.move_reg(2, Reg(2), Reg(3)) { return exit; }
    break 'b9;
    }
    match ctx.init_call(4, SymbolId(25)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(5, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(6, Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_prepared(7, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(8, Reg(2), Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 10 }; }
    match ctx.is_truthy(10, Reg(2)) {
        Ok(false) => { break 'b16; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.move_reg(12, Reg(2), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(13, Reg(3), (Reg(0), Reg(2)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(14, Some(Reg(3)));
    }
    break 'b17;
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 17 }; }
    }
    match ctx.guard_builtin(17) {
        Ok(18) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.in_literal_array(18, Reg(5), Reg(1), ConstId(10), true) { return exit; }
    if let Err(exit) = ctx.move_reg(19, Reg(4), Reg(5)) { return exit; }
    break 'b32;
    }
    match ctx.init_call(21, SymbolId(26)) {
        Ok(22) => {}
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(22, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.new_array(23, Reg(5), 2) { return exit; }
    if let Err(exit) = ctx.load_const(24, Reg(6), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.array_push(25, Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.load_const(26, Reg(6), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.array_push(27, Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.send_value(28, Reg(5)) { return exit; }
    if let Err(exit) = ctx.send_const(29, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(30, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(31, Reg(4), Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(32, &[Reg(5), Reg(6)]) { return exit; }
    match ctx.is_truthy(34, Reg(4)) {
        Ok(false) => { break 'b39; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 36 }; }
    if let Err(exit) = ctx.load_const(36, Reg(4), ConstId(14)) { return exit; }
    return ctx.return_at(37, Some(Reg(4)));
    }
    break 'b40;
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 40 }; }
    }
    if let Err(exit) = ctx.load_const(40, Reg(5), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(41, Reg(6), (Reg(0), Reg(5)), PathId(1), FetchMode::Isset) { return exit; }
    match ctx.is_null(42, Reg(6)) {
        Ok(true) => { break 'b46; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 44 }; }
    if let Err(exit) = ctx.load_const(44, Reg(5), ConstId(15)) { return exit; }
    return ctx.return_at(45, Some(Reg(5)));
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 47 }; }
    if let Err(exit) = ctx.load_const(47, Reg(6), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(48, Reg(7), (Reg(0), Reg(6)), PathId(2), FetchMode::Quiet) { return exit; }
    match ctx.is_null(49, Reg(7)) {
        Ok(true) => { break 'b51; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b53;
    }
    if let Err(exit) = ctx.load_const(51, Reg(8), ConstId(16)) { return exit; }
    if let Err(exit) = ctx.move_reg(52, Reg(7), Reg(8)) { return exit; }
    }
    return ctx.return_at(53, Some(Reg(7)));
    }
    return ctx.return_at(54, None);
}

static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: App\pick (direct form)
pub fn fast_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F6.give_up(); return None; }
    let value = fast_u0_f6_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r8: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = Value::Bool(direct::key_exists(r1.as_ref()?, r0.as_ref()?)?); direct::set(&mut r3, value); }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r2, value); }
    'b9: {
    break 'b9;
    }
    direct::clear(&mut r3);
    'b16: {
    if !(direct::truthy(r2.as_ref()?)) { break 'b16; }
    direct::clear(&mut r2);
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r2, value); }
    { let value = direct::index(r0.as_ref()?, r2.as_ref()?, FetchMode::Read)?; direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    }
    direct::clear(&mut r2);
    if !ctx.direct_builtin(f, 17) { return None; }
    { let value = Value::Bool(ctx.direct_in_literal(f, ConstId(10), r1.as_ref()?, true)?); direct::set(&mut r5, value); }
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r4, value); }
    'b32: {
    break 'b32;
    }
    direct::clear(&mut r5);
    direct::clear(&mut r6);
    'b39: {
    if !(direct::truthy(r4.as_ref()?)) { break 'b39; }
    direct::clear(&mut r4);
    return Some(ctx.direct_const(f, ConstId(14))?);
    }
    direct::clear(&mut r4);
    { let value = ctx.direct_const(f, ConstId(15))?; direct::set(&mut r5, value); }
    { let value = direct::index(r0.as_ref()?, r5.as_ref()?, FetchMode::Isset)?; direct::set(&mut r6, value); }
    'b46: {
    if direct::is_null(r6.as_ref()?) { break 'b46; }
    direct::clear(&mut r6);
    return Some(ctx.direct_const(f, ConstId(15))?);
    }
    direct::clear(&mut r6);
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r6, value); }
    { let value = direct::index(r0.as_ref()?, r6.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r7, value); }
    'b53: {
    'b51: {
    if direct::is_null(r7.as_ref()?) { break 'b51; }
    break 'b53;
    }
    { let value = ctx.direct_const(f, ConstId(16))?; direct::set(&mut r8, value); }
    { let value = direct::copy(r8.as_ref()?); direct::set(&mut r7, value); }
    }
    return Some(direct::take(&mut r7)?);
    return None;
}

// PHP: App\element
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f7::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(2), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(1, Reg(3), (Reg(0), Reg(2)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(2, Some(Reg(3)));
    }
    return ctx.return_at(3, None);
}

static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: App\element (direct form)
pub fn fast_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F7.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F7.give_up(); return None; }
    let value = fast_u0_f7_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F7.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f7_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r2, value); }
    { let value = direct::index(r0.as_ref()?, r2.as_ref()?, FetchMode::Read)?; direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: App\limit
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f8::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_constant(0, Reg(0), SymbolId(27)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F8: Restarts = Restarts::new();

// PHP: App\limit (direct form)
pub fn fast_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F8.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F8.give_up(); return None; }
    let value = fast_u0_f8_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F8.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f8_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    { let value = ctx.direct_constant(f, SymbolId(27))?; direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: App\later
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f9::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_constant(0, Reg(0), SymbolId(28)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F9: Restarts = Restarts::new();

// PHP: App\later (direct form)
pub fn fast_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F9.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F9.give_up(); return None; }
    let value = fast_u0_f9_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F9.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f9_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    { let value = ctx.direct_constant(f, SymbolId(28))?; direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: App\total
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f10::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    let mut state = resume;
    'dispatch: loop {
    'b10: {    'b7: {    'b4: {    'b0: {
    match state {
        0 => break 'b0,
        4 => break 'b4,
        7 => break 'b7,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_reg(1, Reg(1), Reg(3)) { return exit; }
    if let Err(exit) = ctx.move_reg(2, Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.iter_start(3, IterId(5), Reg(4)) { return exit; }
    }
    match ctx.iter_next(4, IterId(5), Reg(2), Target(7)) {
        Ok(5) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.assign_op(5, BinaryOp::Add, (Reg(1), Reg(2)), false) { return exit; }
    if let Some(exit) = ctx.check_yield(4) { return exit; } state = 4; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(7, IterId(5)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    return ctx.return_at(9, Some(Reg(1)));
    }
    return ctx.return_at(10, None);
    }
}

static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: App\total (direct form)
pub fn fast_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F10.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F10.give_up(); return None; }
    let value = fast_u0_f10_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F10.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f10_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut it5 = Iter::new();
    { let value = Value::Int(0i64); direct::set(&mut r3, value); }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r1, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r4, value); }
    direct::iter_start(&mut it5, r4.as_ref()?)?;
    'b7: {
    'l4: loop {
    if !direct::iter_next(&mut it5, &mut r2)? { break 'b7; }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    continue 'l4;
    break 'l4; }
    }
    direct::iter_end(&mut it5);
    direct::clear(&mut r4);
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\find
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f11::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(11, value); }
    }
    let mut state = resume;
    'dispatch: loop {
    'b11: {    'b7: {    'b6: {    'b5: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.iter_start(1, IterId(5), Reg(4)) { return exit; }
    }
    match ctx.iter_next_keyed(2, IterId(5), (Reg(3), Reg(2)), Target(7)) {
        Ok(3) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    match ctx.compare_branch(3, BinaryOp::Identical, Reg(2), Reg(1)) {
        Ok(false) => { break 'b6; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(4, Some(Reg(3)));
    }
    break 'b6;
    }
    if let Some(exit) = ctx.check_yield(2) { return exit; } state = 2; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(7, IterId(5)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    if ctx.load_null(Reg(6)) { return CompiledExit::Destructors { ip: 10 }; }
    return ctx.return_at(10, Some(Reg(6)));
    }
    return ctx.return_at(11, None);
    }
}

static RESTARTS_U0_F11: Restarts = Restarts::new();

// PHP: App\find (direct form)
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut it5 = Iter::new();
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r4, value); }
    direct::iter_start(&mut it5, r4.as_ref()?)?;
    'b7: {
    'l2: loop {
    if !direct::iter_next_keyed(&mut it5, &mut r3, &mut r2)? { break 'b7; }
    'b6: {
    if !direct::holds(BinaryOp::Identical, r2.as_ref()?, r1.as_ref()?)? { break 'b6; }
    return Some(direct::take(&mut r3)?);
    }
    continue 'l2;
    break 'l2; }
    }
    direct::iter_end(&mut it5);
    direct::clear(&mut r4);
    return Some(Value::Null);
    return None;
}

// PHP: App\head
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f12::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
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
    match ctx.init_call(0, SymbolId(29)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f16::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F12: Restarts = Restarts::new();

// PHP: App\head (direct form)
pub fn fast_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F12.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F12.give_up(); return None; }
    let value = fast_u0_f12_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F12.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f12_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0.as_ref()?));
    { let g = ctx.direct_named(f, (SymbolId(29), 0), (1, phera_aot_u0_f16::<false>))?; let value = fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(s0_0.take()?))?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\headOf
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f13::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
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
    match ctx.init_call(0, SymbolId(29)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(1, PathId(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f16::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F13: Restarts = Restarts::new();

// PHP: App\headOf (direct form)
pub fn fast_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F13.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F13.give_up(); return None; }
    let value = fast_u0_f13_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F13.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f13_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(ctx.direct_prop(f, PathId(0), r0.as_ref()?)?);
    { let g = ctx.direct_named(f, (SymbolId(29), 0), (1, phera_aot_u0_f16::<false>))?; let value = fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(s0_0.take()?))?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\within
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f14::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)), ctx.direct_copy(Reg(2)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    'b10: {    'b8: {    'b7: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        7 => break 'b7,
        8 => break 'b8,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.compare_branch(0, BinaryOp::Less, Reg(0), Reg(1)) {
        Ok(false) => { break 'b4; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(3), false) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.return_at(2, Some(Reg(3)));
    }
    break 'b4;
    }
    match ctx.compare_branch(4, BinaryOp::Greater, Reg(0), Reg(2)) {
        Ok(false) => { break 'b8; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(4), false) { return CompiledExit::Destructors { ip: 6 }; }
    return ctx.return_at(6, Some(Reg(4)));
    }
    break 'b8;
    }
    if ctx.load_bool(Reg(5), true) { return CompiledExit::Destructors { ip: 9 }; }
    return ctx.return_at(9, Some(Reg(5)));
    }
    return ctx.return_at(10, None);
}

static RESTARTS_U0_F14: Restarts = Restarts::new();

// PHP: App\within (direct form)
pub fn fast_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F14.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F14.give_up(); return None; }
    let value = fast_u0_f14_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F14.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f14_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = a2;
    if let Some(value) = r2.as_mut() { if !ctx.direct_param(f, 2, value) { return None; } }
    'b4: {
    if !direct::holds(BinaryOp::Less, r0.as_ref()?, r1.as_ref()?)? { break 'b4; }
    { let mut value = Value::Bool(false); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    'b8: {
    if !direct::holds(BinaryOp::Greater, r0.as_ref()?, r2.as_ref()?)? { break 'b8; }
    { let mut value = Value::Bool(false); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Bool(true); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shaped::area
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f15::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(0, value); }
    }
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.return_at(0, None);
}

static RESTARTS_U0_F15: Restarts = Restarts::new();

// PHP: Shaped::area (direct form)
pub fn fast_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F15.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F15.give_up(); return None; }
    let value = fast_u0_f15_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F15.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f15_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    { let mut value = Value::Null; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: first_a8
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f16::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    'b10: {    'b9: {    'b8: {    'b6: {    'b0: {
    match resume {
        0 => break 'b0,
        6 => break 'b6,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.builtin_unary(0, BuiltinUnary::TypeCheck(TypeMask(64)), Reg(1), Reg(0)) { return exit; }
    match ctx.is_truthy(1, Reg(1)) {
        Ok(false) => { break 'b9; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.fetch_index_at(3, Reg(3), (Reg(0), Reg(2)), PathId(0), FetchMode::Quiet) { return exit; }
    match ctx.is_null(4, Reg(3)) {
        Ok(true) => { break 'b6; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b8;
    }
    if ctx.load_null(Reg(4)) { return CompiledExit::Destructors { ip: 7 }; }
    if let Err(exit) = ctx.move_reg(7, Reg(3), Reg(4)) { return exit; }
    }
    return ctx.return_at(8, Some(Reg(3)));
    }
    return ctx.return_at(9, Some(Reg(0)));
    }
    return ctx.return_at(10, None);
}

static RESTARTS_U0_F16: Restarts = Restarts::new();

// PHP: first_a8 (direct form)
pub fn fast_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F16.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F16.give_up(); return None; }
    let value = fast_u0_f16_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F16.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f16_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    'b9: {
    if !(direct::type_check(TypeMask(64), r0.as_ref()?)?) { break 'b9; }
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    { let value = direct::index(r0.as_ref()?, r2.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r3, value); }
    'b8: {
    'b6: {
    if direct::is_null(r3.as_ref()?) { break 'b6; }
    break 'b8;
    }
    { let value = Value::Null; direct::set(&mut r4, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(19)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.new_array(0, Reg(0), 0) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(20)) { return exit; }
    if ctx.load_int(Reg(2), 1i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.array_set(3, Reg(0), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(1), ConstId(21)) { return exit; }
    if ctx.load_int(Reg(2), 2i64) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.array_set(6, Reg(0), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(7, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_null(Reg(0)) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.new_array(0, Reg(0), 0) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(2), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.array_set(3, Reg(0), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(1), ConstId(24)) { return exit; }
    if ctx.load_null(Reg(2)) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.array_set(6, Reg(0), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(7, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_int(Reg(0), 2i64) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Base::area
pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f22::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    'b4: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(3), Reg(0)), PathId(1), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(2, BinaryOp::Multiply, Reg(1), Reg(1), Reg(3)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F22: Restarts = Restarts::new();

// PHP: Base::area (direct form)
pub fn fast_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F22.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F22.give_up(); return None; }
    let value = fast_u0_f22_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F22.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f22_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let value = ctx.direct_prop(f, PathId(1), this?)?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Multiply, r1.as_ref()?, r3.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::firstOf
pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f23::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    'c1: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(1, Reg(0), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(11), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

static RESTARTS_U0_F23: Restarts = Restarts::new();

// PHP: Base::firstOf (direct form)
pub fn fast_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F23.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F23.give_up(); return None; }
    let value = fast_u0_f23_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F23.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f23_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    { let g = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>)?; let value = fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r2)?))?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::format
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f24::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    'b6: {    'b0: {
    match resume {
        0 => break 'b0,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_class_name(0, Reg(1), SymbolId(31)) { return exit; }
    if let Err(exit) = ctx.fetch_class_constant(1, Reg(2), Reg(1), NameId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(25)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(2), Reg(2), Reg(0)) { return exit; }
    return ctx.return_at(5, Some(Reg(2)));
    }
    return ctx.return_at(6, None);
}

static RESTARTS_U0_F24: Restarts = Restarts::new();

// PHP: Base::format (direct form)
pub fn fast_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F24.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F24.give_up(); return None; }
    let value = fast_u0_f24_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F24.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f24_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_class_name(f, SymbolId(31), (this, called))?; direct::set(&mut r1, value); }
    { let value = ctx.direct_class_constant_of(f, r1.as_ref()?, NameId(19), (this, called))?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(25))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r0.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::make
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f25::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(26)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(1, Reg(1), SymbolId(31)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F25: Restarts = Restarts::new();

// PHP: Base::make (direct form)
pub fn fast_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F25.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F25.give_up(); return None; }
    let value = fast_u0_f25_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F25.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f25_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(26))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(31), (this, called))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::create
pub fn phera_aot_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f26::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_late_static(f, 0, (0, phera_aot_u0_f25::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f25::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(0), value) { return exit; }
            break 'b2;
        }
    }
    match ctx.init_static_call(0, (SymbolId(31), SymbolId(32)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(1, Reg(0), phera_aot_u0_f25::<G>) { return exit; }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

static RESTARTS_U0_F26: Restarts = Restarts::new();

// PHP: Base::create (direct form)
pub fn fast_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F26.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F26.give_up(); return None; }
    let value = fast_u0_f26_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F26.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f26_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    { let (g, how, gc) = ctx.direct_late_static(f, 0, (0, phera_aot_u0_f25::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f25::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::registered
pub fn phera_aot_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f27::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    'b7: {    'b6: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(1, Reg(3), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(2, Reg(3)) {
        Ok(true) => { break 'b4; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b6;
    }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.move_reg(5, Reg(3), Reg(4)) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(3)));
    }
    return ctx.return_at(7, None);
}

static RESTARTS_U0_F27: Restarts = Restarts::new();

// PHP: Base::registered (direct form)
pub fn fast_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F27.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F27.give_up(); return None; }
    let value = fast_u0_f27_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F27.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f27_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r2, value); }
    { let value = ctx.direct_static_prop(f, PathId(0), (this, called), &[r2.as_ref()?], true)?; direct::set(&mut r3, value); }
    'b6: {
    'b4: {
    if direct::is_null(r3.as_ref()?) { break 'b4; }
    break 'b6;
    }
    { let value = Value::Int(0i64); direct::set(&mut r4, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: Base::known
pub fn phera_aot_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f28::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    'b7: {    'b6: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_bool(Reg(1), false) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(2, Reg(4), PathId(0), FetchMode::Isset) { return exit; }
    }
    match ctx.is_null(3, Reg(4)) {
        Ok(true) => { break 'b6; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(2), true) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.move_reg(5, Reg(1), Reg(2)) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
}

static RESTARTS_U0_F28: Restarts = Restarts::new();

// PHP: Base::known (direct form)
pub fn fast_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F28.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F28.give_up(); return None; }
    let value = fast_u0_f28_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F28.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f28_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = Value::Bool(false); direct::set(&mut r1, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r3, value); }
    { let value = ctx.direct_static_prop(f, PathId(0), (this, called), &[r3.as_ref()?], true)?; direct::set(&mut r4, value); }
    'b6: {
    if direct::is_null(r4.as_ref()?) { break 'b6; }
    { let value = Value::Bool(true); direct::set(&mut r2, value); }
    { let value = direct::copy(r2.as_ref()?); direct::set(&mut r1, value); }
    }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::strict
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f29::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(1, Reg(3), PathId(0), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(2, &[Reg(1), Reg(2)]) { return exit; }
    return ctx.return_at(4, Some(Reg(3)));
    }
    return ctx.return_at(5, None);
}

static RESTARTS_U0_F29: Restarts = Restarts::new();

// PHP: Base::strict (direct form)
pub fn fast_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F29.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F29.give_up(); return None; }
    let value = fast_u0_f29_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F29.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f29_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r2, value); }
    { let value = ctx.direct_static_prop(f, PathId(0), (this, called), &[r2.as_ref()?], false)?; direct::set(&mut r3, value); }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: Base::instance
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f30::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_path(0, Reg(1), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(1, Reg(1)) {
        Ok(true) => { break 'b3; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b7;
    }
    match ctx.new_object(3, SymbolId(34)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(4, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.assign_path(5, PathId(1), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(6, Reg(1), Reg(2)) { return exit; }
    }
    return ctx.return_at(7, Some(Reg(1)));
    }
    return ctx.return_at(8, None);
}

static RESTARTS_U0_F30: Restarts = Restarts::new();

// PHP: Base::instance (direct form)
pub fn fast_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F30.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F30.give_up(); return None; }
    let value = fast_u0_f30_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F30.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f30_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_static_prop(f, PathId(0), (this, called), &[], true)?; direct::set(&mut r1, value); }
    'b7: {
    'b3: {
    if direct::is_null(r1.as_ref()?) { break 'b3; }
    break 'b7;
    }
    return None;
    }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::name
pub fn phera_aot_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f31::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(11, value); }
    }
    'b11: {    'b0: {
    match resume {
        0 => break 'b0,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_named_class_constant(0, Reg(0), SymbolId(34), NameId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(3, Reg(1), SymbolId(31)) { return exit; }
    if let Err(exit) = ctx.fetch_class_constant(4, Reg(2), Reg(1), NameId(19)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(0), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(1), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(8, Reg(1), SymbolId(33)) { return exit; }
    if let Err(exit) = ctx.concat(9, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(10, Some(Reg(0)));
    }
    return ctx.return_at(11, None);
}

static RESTARTS_U0_F31: Restarts = Restarts::new();

// PHP: Base::name (direct form)
pub fn fast_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F31.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F31.give_up(); return None; }
    let value = fast_u0_f31_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F31.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f31_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_class_constant(f, (SymbolId(34), NameId(19)), (this, called))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(27))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(31), (this, called))?; direct::set(&mut r1, value); }
    { let value = ctx.direct_class_constant_of(f, r1.as_ref()?, NameId(19), (this, called))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(27))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(33), (this, called))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::has
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f32::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    'b7: {    'b6: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_bool(Reg(1), false) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(2, Reg(4), PathId(0), FetchMode::Isset) { return exit; }
    }
    match ctx.is_null(3, Reg(4)) {
        Ok(true) => { break 'b6; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(2), true) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.move_reg(5, Reg(1), Reg(2)) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
}

static RESTARTS_U0_F32: Restarts = Restarts::new();

// PHP: Base::has (direct form)
pub fn fast_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F32.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F32.give_up(); return None; }
    let value = fast_u0_f32_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F32.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f32_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = Value::Bool(false); direct::set(&mut r1, value); }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r3, value); }
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r3.as_ref()?], true)?; direct::set(&mut r4, value); }
    'b6: {
    if direct::is_null(r4.as_ref()?) { break 'b6; }
    { let value = Value::Bool(true); direct::set(&mut r2, value); }
    { let value = direct::copy(r2.as_ref()?); direct::set(&mut r1, value); }
    }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::read
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f33::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    'b7: {    'b6: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(1, Reg(3), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(2, Reg(3)) {
        Ok(true) => { break 'b4; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b6;
    }
    if let Err(exit) = ctx.load_const(4, Reg(4), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.move_reg(5, Reg(3), Reg(4)) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(3)));
    }
    return ctx.return_at(7, None);
}

static RESTARTS_U0_F33: Restarts = Restarts::new();

// PHP: Base::read (direct form)
pub fn fast_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F33.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F33.give_up(); return None; }
    let value = fast_u0_f33_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F33.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f33_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r2, value); }
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r2.as_ref()?], true)?; direct::set(&mut r3, value); }
    'b6: {
    'b4: {
    if direct::is_null(r3.as_ref()?) { break 'b4; }
    break 'b6;
    }
    { let value = ctx.direct_const(f, ConstId(28))?; direct::set(&mut r4, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: Base::whoami
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f34::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_path(0, Reg(1), PathId(0), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::GetClass, Reg(2), Reg(1)) { return exit; }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 3 }; }
    return ctx.return_at(3, Some(Reg(2)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F34: Restarts = Restarts::new();

// PHP: Base::whoami (direct form)
pub fn fast_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F34.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F34.give_up(); return None; }
    let value = fast_u0_f34_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F34.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f34_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    { let value = direct::builtin(BuiltinUnary::GetClass, r1.as_ref()?)?; direct::set(&mut r2, value); }
    direct::clear(&mut r1);
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::same
pub fn phera_aot_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f35::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.instance_of(1, Reg(2), Reg(1), SymbolId(33)) { return exit; }
    return ctx.return_at(2, Some(Reg(2)));
    }
    return ctx.return_at(3, None);
}

static RESTARTS_U0_F35: Restarts = Restarts::new();

// PHP: Base::same (direct form)
pub fn fast_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F35.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F35.give_up(); return None; }
    let value = fast_u0_f35_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F35.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f35_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r1, value); }
    { let value = Value::Bool(ctx.direct_instance_of(f, SymbolId(33), (this, called), r1.as_ref()?)?); direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::shaped
pub fn phera_aot_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f36::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    'b5: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.instance_of_branch(0, (Reg(0), SymbolId(35)), Target(3), false) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(29)) { return exit; }
    return ctx.return_at(2, Some(Reg(1)));
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(30)) { return exit; }
    return ctx.return_at(4, Some(Reg(2)));
    }
    return ctx.return_at(5, None);
}

static RESTARTS_U0_F36: Restarts = Restarts::new();

// PHP: Base::shaped (direct form)
pub fn fast_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F36.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F36.give_up(); return None; }
    let value = fast_u0_f36_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F36.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f36_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    'b3: {
    if !ctx.direct_instance_of(f, SymbolId(35), (this, called), r0.as_ref()?)? { break 'b3; }
    { let mut value = ctx.direct_const(f, ConstId(29))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(30))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f37<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(31)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Child::rawFormat
pub fn phera_aot_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f38::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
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
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 0, (1, phera_aot_u0_f24::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, this.as_ref(), gc, depth, Some(a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(1), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.init_static_call(0, (SymbolId(36), SymbolId(37)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f24::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F38: Restarts = Restarts::new();

// PHP: Child::rawFormat (direct form)
pub fn fast_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F38.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F38.give_up(); return None; }
    let value = fast_u0_f38_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F38.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f38_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0.as_ref()?));
    { let (g, how, gc) = ctx.direct_static(f, 0, (1, phera_aot_u0_f24::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f24::<G>(ctx, g, this, gc, depth + 1, Some(s0_0.take()?))?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Child::parentName
pub fn phera_aot_u0_f39<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f39::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_named_class_constant(0, Reg(0), SymbolId(34), NameId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(32)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(3, Reg(1), SymbolId(31)) { return exit; }
    if let Err(exit) = ctx.fetch_class_constant(4, Reg(2), Reg(1), NameId(19)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(6, Some(Reg(0)));
    }
    return ctx.return_at(7, None);
}

static RESTARTS_U0_F39: Restarts = Restarts::new();

// PHP: Child::parentName (direct form)
pub fn fast_u0_f39<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F39.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F39.give_up(); return None; }
    let value = fast_u0_f39_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F39.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f39_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_class_constant(f, (SymbolId(34), NameId(19)), (this, called))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(32))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(31), (this, called))?; direct::set(&mut r1, value); }
    { let value = ctx.direct_class_constant_of(f, r1.as_ref()?, NameId(19), (this, called))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Child::kind
pub fn phera_aot_u0_f40<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f40::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_path(0, Reg(2), PathId(0), FetchMode::Read) { return exit; }
    }
    'c1: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(1, Reg(0), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(3), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

static RESTARTS_U0_F40: Restarts = Restarts::new();

// PHP: Child::kind (direct form)
pub fn fast_u0_f40<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F40.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F40.give_up(); return None; }
    let value = fast_u0_f40_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F40.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f40_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(this?); direct::set(&mut r2, value); }
    { let g = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r2)?))?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Stamp::rawFormat
pub fn phera_aot_u0_f41<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f41::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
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
    match ctx.init_static_call(0, (SymbolId(36), SymbolId(37)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(2, Reg(1)) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F41: Restarts = Restarts::new();

// PHP: Stamp::rawFormat (direct form)
pub fn fast_u0_f41<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F41.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F41.give_up(); return None; }
    let value = fast_u0_f41_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F41.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f41_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0.as_ref()?));
    { let value = ctx.direct_parent_native(f, (SymbolId(36), SymbolId(37)), this, &[s0_0.take()])?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Stamp::format
pub fn phera_aot_u0_f42<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f42::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    'b9: {    'b7: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.fetch_this(1, Reg(2)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f41::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f41::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(2, Reg(3), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(2, MethodSiteId(0), Reg(3), phera_aot_u0_f41::<G>) {
        Ok(3) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(3, Reg(2), NameId(24)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(3), phera_aot_u0_f41::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(7, Reg(1), Reg(1), Reg(3)) { return exit; }
    return ctx.return_at(8, Some(Reg(1)));
    }
    return ctx.return_at(9, None);
}

static RESTARTS_U0_F42: Restarts = Restarts::new();

// PHP: Stamp::format (direct form)
pub fn fast_u0_f42<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F42.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F42.give_up(); return None; }
    let value = fast_u0_f42_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F42.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f42_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(33))?; direct::set(&mut r1, value); }
    { let value = direct::copy(this?); direct::set(&mut r2, value); }
    'b7: {
    { let receiver = r2.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f41::<false>)?; let value = fast_u0_f41::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(direct::copy(r0.as_ref()?)))?; direct::set(&mut r3, value); }
    break 'b7;
    }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r3.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Stamp::zoneName
pub fn phera_aot_u0_f43<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_static_call(0, (SymbolId(36), SymbolId(39)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(1, Reg(0)) { return exit; }
    }
    match ctx.call_method_at(2, MethodSiteId(0), Reg(1)) {
        Ok(3) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(3, Reg(0), NameId(25)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 5 }; }
    }
    if let Err(exit) = ctx.call_prepared(5, Reg(1)) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
}

// PHP: {initializer}
pub fn phera_aot_u0_f44<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.new_array(0, Reg(0), 0) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(2), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.array_set(3, Reg(0), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(4, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f45<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(30)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Magic::__get
pub fn phera_aot_u0_f46<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b16: {    'b15: {    'b13: {    'b11: {    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        11 => break 'b11,
        13 => break 'b13,
        15 => break 'b15,
        16 => break 'b16,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(1), Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(7, &[Reg(1), Reg(2)]) { return exit; }
    if let Err(exit) = ctx.move_reg(9, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(10, Reg(3), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(11, Reg(3)) {
        Ok(true) => { break 'b13; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b15;
    }
    if ctx.load_null(Reg(4)) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.move_reg(14, Reg(3), Reg(4)) { return exit; }
    }
    return ctx.return_at(15, Some(Reg(3)));
    }
    return ctx.return_at(16, None);
}

// PHP: Magic::__isset
pub fn phera_aot_u0_f47<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b16: {    'b15: {    'b12: {    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        12 => break 'b12,
        15 => break 'b15,
        16 => break 'b16,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(1), Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(7, &[Reg(1), Reg(2)]) { return exit; }
    if ctx.load_bool(Reg(1), false) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.move_reg(10, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(11, Reg(4), PathId(0), FetchMode::Isset) { return exit; }
    }
    match ctx.is_null(12, Reg(4)) {
        Ok(true) => { break 'b15; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(2), true) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.move_reg(14, Reg(1), Reg(2)) { return exit; }
    }
    return ctx.return_at(15, Some(Reg(1)));
    }
    return ctx.return_at(16, None);
}

// PHP: Magic::x
pub fn phera_aot_u0_f48<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f48::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F48: Restarts = Restarts::new();

// PHP: Magic::x (direct form)
pub fn fast_u0_f48<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F48.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F48.give_up(); return None; }
    let value = fast_u0_f48_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F48.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f48_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: Magic::hasX
pub fn phera_aot_u0_f49<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f49::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    'b6: {    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_bool(Reg(0), false) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(2), Reg(0)), PathId(0), FetchMode::Isset, true) { return exit; }
    }
    match ctx.is_null(2, Reg(2)) {
        Ok(true) => { break 'b5; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(1), true) { return CompiledExit::Destructors { ip: 4 }; }
    if let Err(exit) = ctx.move_reg(4, Reg(0), Reg(1)) { return exit; }
    }
    return ctx.return_at(5, Some(Reg(0)));
    }
    return ctx.return_at(6, None);
}

static RESTARTS_U0_F49: Restarts = Restarts::new();

// PHP: Magic::hasX (direct form)
pub fn fast_u0_f49<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F49.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F49.give_up(); return None; }
    let value = fast_u0_f49_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F49.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f49_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = Value::Bool(false); direct::set(&mut r0, value); }
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    'b5: {
    if direct::is_null(r2.as_ref()?) { break 'b5; }
    { let value = Value::Bool(true); direct::set(&mut r1, value); }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r0, value); }
    }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Magic::plain
pub fn phera_aot_u0_f50<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f50::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F50: Restarts = Restarts::new();

// PHP: Magic::plain (direct form)
pub fn fast_u0_f50<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F50.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F50.give_up(); return None; }
    let value = fast_u0_f50_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F50.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f50_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f51<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(39)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Hooked::$full::get
pub fn phera_aot_u0_f52<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f52::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.interpret_at(4);
}

static RESTARTS_U0_F52: Restarts = Restarts::new();

// PHP: Hooked::$full::get (direct form)
pub fn fast_u0_f52<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F52.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F52.give_up(); return None; }
    let value = fast_u0_f52_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F52.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f52_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let value = ctx.direct_const(f, ConstId(40))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Hooked::full
pub fn phera_aot_u0_f53<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f53::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F53: Restarts = Restarts::new();

// PHP: Hooked::full (direct form)
pub fn fast_u0_f53<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F53.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F53.give_up(); return None; }
    let value = fast_u0_f53_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F53.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f53_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: late_value
pub fn phera_aot_u0_f54<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f54::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_named_class_constant(0, Reg(0), SymbolId(40), NameId(30)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F54: Restarts = Restarts::new();

// PHP: late_value (direct form)
pub fn fast_u0_f54<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F54.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F54.give_up(); return None; }
    let value = fast_u0_f54_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F54.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f54_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    { let value = ctx.direct_class_constant(f, (SymbolId(40), NameId(30)), (this, called))?; direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: report
pub fn phera_aot_u0_f55<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b17: {    'b13: {    'b0: {
    match resume {
        0 => break 'b0,
        13 => break 'b13,
        17 => break 'b17,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(4), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(5), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(4), Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(5), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(4), Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(7, Reg(5), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.concat(8, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.concat(9, Reg(4), Reg(4), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(10, Reg(5), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.concat(11, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.echo(12, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(13, &[Reg(4), Reg(5)]) { return exit; }
    if ctx.load_bool(Reg(4), true) { return CompiledExit::Destructors { ip: 16 }; }
    return ctx.return_at(16, Some(Reg(4)));
    }
    return ctx.return_at(17, None);
}

// PHP: run
pub fn phera_aot_u0_f56<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b793: {    'b791: {    'b790: {    'b788: {    'b785: {    'b784: {    'b783: {    'b782: {    'b780: {    'b777: {    'b774: {    'b771: {    'b769: {    'b766: {    'b764: {    'b756: {    'b753: {    'b750: {    'b741: {    'b738: {    'b737: {    'b733: {    'b730: {    'b729: {    'b723: {    'b722: {    'b711: {    'b708: {    'b707: {    'b705: {    'b702: {    'b701: {    'b699: {    'b696: {    'b695: {    'b693: {    'b690: {    'b689: {    'b687: {    'b685: {    'b684: {    'b683: {    'b682: {    'b680: {    'b677: {    'b676: {    'b675: {    'b674: {    'b672: {    'b669: {    'b666: {    'b663: {    'b661: {    'b658: {    'b657: {    'b655: {    'b652: {    'b651: {    'b648: {    'b647: {    'b646: {    'b645: {    'b643: {    'b640: {    'b639: {    'b635: {    'b629: {    'b628: {    'b626: {    'b624: {    'b621: {    'b620: {    'b619: {    'b618: {    'b617: {    'b616: {    'b615: {    'b613: {    'b610: {    'b609: {    'b608: {    'b607: {    'b605: {    'b602: {    'b601: {    'b598: {    'b597: {    'b596: {    'b595: {    'b593: {    'b590: {    'b589: {    'b588: {    'b587: {    'b585: {    'b584: {    'b582: {    'b579: {    'b578: {    'b577: {    'b576: {    'b574: {    'b571: {    'b570: {    'b569: {    'b568: {    'b567: {    'b564: {    'b561: {    'b560: {    'b559: {    'b558: {    'b557: {    'b554: {    'b552: {    'b551: {    'b550: {    'b549: {    'b548: {    'b546: {    'b543: {    'b542: {    'b540: {    'b537: {    'b536: {    'b533: {    'b532: {    'b531: {    'b530: {    'b528: {    'b525: {    'b524: {    'b521: {    'b518: {    'b516: {    'b508: {    'b505: {    'b504: {    'b503: {    'b502: {    'b500: {    'b497: {    'b496: {    'b494: {    'b493: {    'b492: {    'b490: {    'b487: {    'b486: {    'b485: {    'b484: {    'b483: {    'b481: {    'b478: {    'b477: {    'b474: {    'b473: {    'b472: {    'b471: {    'b470: {    'b469: {    'b467: {    'b466: {    'b463: {    'b462: {    'b461: {    'b460: {    'b459: {    'b457: {    'b456: {    'b453: {    'b452: {    'b451: {    'b450: {    'b449: {    'b447: {    'b444: {    'b443: {    'b442: {    'b441: {    'b439: {    'b436: {    'b435: {    'b434: {    'b433: {    'b431: {    'b428: {    'b427: {    'b426: {    'b425: {    'b423: {    'b420: {    'b419: {    'b418: {    'b417: {    'b416: {    'b413: {    'b410: {    'b409: {    'b408: {    'b407: {    'b406: {    'b403: {    'b400: {    'b399: {    'b398: {    'b397: {    'b396: {    'b393: {    'b390: {    'b389: {    'b386: {    'b385: {    'b384: {    'b383: {    'b382: {    'b381: {    'b379: {    'b378: {    'b375: {    'b374: {    'b373: {    'b372: {    'b371: {    'b370: {    'b368: {    'b365: {    'b364: {    'b363: {    'b362: {    'b360: {    'b357: {    'b356: {    'b355: {    'b354: {    'b352: {    'b349: {    'b347: {    'b344: {    'b343: {    'b342: {    'b341: {    'b340: {    'b339: {    'b337: {    'b334: {    'b332: {    'b331: {    'b330: {    'b328: {    'b325: {    'b324: {    'b321: {    'b320: {    'b319: {    'b318: {    'b316: {    'b315: {    'b312: {    'b311: {    'b310: {    'b309: {    'b307: {    'b304: {    'b303: {    'b302: {    'b301: {    'b299: {    'b298: {    'b297: {    'b296: {    'b294: {    'b291: {    'b290: {    'b289: {    'b287: {    'b284: {    'b283: {    'b282: {    'b280: {    'b277: {    'b276: {    'b275: {    'b273: {    'b270: {    'b269: {    'b268: {    'b266: {    'b263: {    'b262: {    'b261: {    'b260: {    'b258: {    'b255: {    'b254: {    'b253: {    'b252: {    'b251: {    'b248: {    'b245: {    'b244: {    'b243: {    'b242: {    'b241: {    'b238: {    'b237: {    'b235: {    'b234: {    'b232: {    'b229: {    'b228: {    'b225: {    'b222: {    'b221: {    'b219: {    'b218: {    'b215: {    'b212: {    'b211: {    'b209: {    'b208: {    'b205: {    'b202: {    'b201: {    'b199: {    'b196: {    'b195: {    'b192: {    'b187: {    'b186: {    'b184: {    'b181: {    'b179: {    'b168: {    'b165: {    'b164: {    'b161: {    'b158: {    'b157: {    'b147: {    'b144: {    'b143: {    'b141: {    'b138: {    'b137: {    'b133: {    'b130: {    'b129: {    'b125: {    'b122: {    'b121: {    'b117: {    'b114: {    'b113: {    'b110: {    'b108: {    'b107: {    'b105: {    'b102: {    'b101: {    'b88: {    'b85: {    'b84: {    'b81: {    'b78: {    'b77: {    'b74: {    'b71: {    'b70: {    'b67: {    'b64: {    'b63: {    'b60: {    'b55: {    'b53: {    'b50: {    'b49: {    'b47: {    'b45: {    'b44: {    'b25: {    'b22: {    'b21: {    'b18: {    'b15: {    'b14: {    'b12: {    'b8: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match state {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        12 => break 'b12,
        14 => break 'b14,
        15 => break 'b15,
        18 => break 'b18,
        21 => break 'b21,
        22 => break 'b22,
        25 => break 'b25,
        44 => break 'b44,
        45 => break 'b45,
        47 => break 'b47,
        49 => break 'b49,
        50 => break 'b50,
        53 => break 'b53,
        55 => break 'b55,
        60 => break 'b60,
        63 => break 'b63,
        64 => break 'b64,
        67 => break 'b67,
        70 => break 'b70,
        71 => break 'b71,
        74 => break 'b74,
        77 => break 'b77,
        78 => break 'b78,
        81 => break 'b81,
        84 => break 'b84,
        85 => break 'b85,
        88 => break 'b88,
        101 => break 'b101,
        102 => break 'b102,
        105 => break 'b105,
        107 => break 'b107,
        108 => break 'b108,
        110 => break 'b110,
        113 => break 'b113,
        114 => break 'b114,
        117 => break 'b117,
        121 => break 'b121,
        122 => break 'b122,
        125 => break 'b125,
        129 => break 'b129,
        130 => break 'b130,
        133 => break 'b133,
        137 => break 'b137,
        138 => break 'b138,
        141 => break 'b141,
        143 => break 'b143,
        144 => break 'b144,
        147 => break 'b147,
        157 => break 'b157,
        158 => break 'b158,
        161 => break 'b161,
        164 => break 'b164,
        165 => break 'b165,
        168 => break 'b168,
        179 => break 'b179,
        181 => break 'b181,
        184 => break 'b184,
        186 => break 'b186,
        187 => break 'b187,
        192 => break 'b192,
        195 => break 'b195,
        196 => break 'b196,
        199 => break 'b199,
        201 => break 'b201,
        202 => break 'b202,
        205 => break 'b205,
        208 => break 'b208,
        209 => break 'b209,
        211 => break 'b211,
        212 => break 'b212,
        215 => break 'b215,
        218 => break 'b218,
        219 => break 'b219,
        221 => break 'b221,
        222 => break 'b222,
        225 => break 'b225,
        228 => break 'b228,
        229 => break 'b229,
        232 => break 'b232,
        234 => break 'b234,
        235 => break 'b235,
        237 => break 'b237,
        238 => break 'b238,
        241 => break 'b241,
        242 => break 'b242,
        243 => break 'b243,
        244 => break 'b244,
        245 => break 'b245,
        248 => break 'b248,
        251 => break 'b251,
        252 => break 'b252,
        253 => break 'b253,
        254 => break 'b254,
        255 => break 'b255,
        258 => break 'b258,
        260 => break 'b260,
        261 => break 'b261,
        262 => break 'b262,
        263 => break 'b263,
        266 => break 'b266,
        268 => break 'b268,
        269 => break 'b269,
        270 => break 'b270,
        273 => break 'b273,
        275 => break 'b275,
        276 => break 'b276,
        277 => break 'b277,
        280 => break 'b280,
        282 => break 'b282,
        283 => break 'b283,
        284 => break 'b284,
        287 => break 'b287,
        289 => break 'b289,
        290 => break 'b290,
        291 => break 'b291,
        294 => break 'b294,
        296 => break 'b296,
        297 => break 'b297,
        298 => break 'b298,
        299 => break 'b299,
        301 => break 'b301,
        302 => break 'b302,
        303 => break 'b303,
        304 => break 'b304,
        307 => break 'b307,
        309 => break 'b309,
        310 => break 'b310,
        311 => break 'b311,
        312 => break 'b312,
        315 => break 'b315,
        316 => break 'b316,
        318 => break 'b318,
        319 => break 'b319,
        320 => break 'b320,
        321 => break 'b321,
        324 => break 'b324,
        325 => break 'b325,
        328 => break 'b328,
        330 => break 'b330,
        331 => break 'b331,
        332 => break 'b332,
        334 => break 'b334,
        337 => break 'b337,
        339 => break 'b339,
        340 => break 'b340,
        341 => break 'b341,
        342 => break 'b342,
        343 => break 'b343,
        344 => break 'b344,
        347 => break 'b347,
        349 => break 'b349,
        352 => break 'b352,
        354 => break 'b354,
        355 => break 'b355,
        356 => break 'b356,
        357 => break 'b357,
        360 => break 'b360,
        362 => break 'b362,
        363 => break 'b363,
        364 => break 'b364,
        365 => break 'b365,
        368 => break 'b368,
        370 => break 'b370,
        371 => break 'b371,
        372 => break 'b372,
        373 => break 'b373,
        374 => break 'b374,
        375 => break 'b375,
        378 => break 'b378,
        379 => break 'b379,
        381 => break 'b381,
        382 => break 'b382,
        383 => break 'b383,
        384 => break 'b384,
        385 => break 'b385,
        386 => break 'b386,
        389 => break 'b389,
        390 => break 'b390,
        393 => break 'b393,
        396 => break 'b396,
        397 => break 'b397,
        398 => break 'b398,
        399 => break 'b399,
        400 => break 'b400,
        403 => break 'b403,
        406 => break 'b406,
        407 => break 'b407,
        408 => break 'b408,
        409 => break 'b409,
        410 => break 'b410,
        413 => break 'b413,
        416 => break 'b416,
        417 => break 'b417,
        418 => break 'b418,
        419 => break 'b419,
        420 => break 'b420,
        423 => break 'b423,
        425 => break 'b425,
        426 => break 'b426,
        427 => break 'b427,
        428 => break 'b428,
        431 => break 'b431,
        433 => break 'b433,
        434 => break 'b434,
        435 => break 'b435,
        436 => break 'b436,
        439 => break 'b439,
        441 => break 'b441,
        442 => break 'b442,
        443 => break 'b443,
        444 => break 'b444,
        447 => break 'b447,
        449 => break 'b449,
        450 => break 'b450,
        451 => break 'b451,
        452 => break 'b452,
        453 => break 'b453,
        456 => break 'b456,
        457 => break 'b457,
        459 => break 'b459,
        460 => break 'b460,
        461 => break 'b461,
        462 => break 'b462,
        463 => break 'b463,
        466 => break 'b466,
        467 => break 'b467,
        469 => break 'b469,
        470 => break 'b470,
        471 => break 'b471,
        472 => break 'b472,
        473 => break 'b473,
        474 => break 'b474,
        477 => break 'b477,
        478 => break 'b478,
        481 => break 'b481,
        483 => break 'b483,
        484 => break 'b484,
        485 => break 'b485,
        486 => break 'b486,
        487 => break 'b487,
        490 => break 'b490,
        492 => break 'b492,
        493 => break 'b493,
        494 => break 'b494,
        496 => break 'b496,
        497 => break 'b497,
        500 => break 'b500,
        502 => break 'b502,
        503 => break 'b503,
        504 => break 'b504,
        505 => break 'b505,
        508 => break 'b508,
        516 => break 'b516,
        518 => break 'b518,
        521 => break 'b521,
        524 => break 'b524,
        525 => break 'b525,
        528 => break 'b528,
        530 => break 'b530,
        531 => break 'b531,
        532 => break 'b532,
        533 => break 'b533,
        536 => break 'b536,
        537 => break 'b537,
        540 => break 'b540,
        542 => break 'b542,
        543 => break 'b543,
        546 => break 'b546,
        548 => break 'b548,
        549 => break 'b549,
        550 => break 'b550,
        551 => break 'b551,
        552 => break 'b552,
        554 => break 'b554,
        557 => break 'b557,
        558 => break 'b558,
        559 => break 'b559,
        560 => break 'b560,
        561 => break 'b561,
        564 => break 'b564,
        567 => break 'b567,
        568 => break 'b568,
        569 => break 'b569,
        570 => break 'b570,
        571 => break 'b571,
        574 => break 'b574,
        576 => break 'b576,
        577 => break 'b577,
        578 => break 'b578,
        579 => break 'b579,
        582 => break 'b582,
        584 => break 'b584,
        585 => break 'b585,
        587 => break 'b587,
        588 => break 'b588,
        589 => break 'b589,
        590 => break 'b590,
        593 => break 'b593,
        595 => break 'b595,
        596 => break 'b596,
        597 => break 'b597,
        598 => break 'b598,
        601 => break 'b601,
        602 => break 'b602,
        605 => break 'b605,
        607 => break 'b607,
        608 => break 'b608,
        609 => break 'b609,
        610 => break 'b610,
        613 => break 'b613,
        615 => break 'b615,
        616 => break 'b616,
        617 => break 'b617,
        618 => break 'b618,
        619 => break 'b619,
        620 => break 'b620,
        621 => break 'b621,
        624 => break 'b624,
        626 => break 'b626,
        628 => break 'b628,
        629 => break 'b629,
        635 => break 'b635,
        639 => break 'b639,
        640 => break 'b640,
        643 => break 'b643,
        645 => break 'b645,
        646 => break 'b646,
        647 => break 'b647,
        648 => break 'b648,
        651 => break 'b651,
        652 => break 'b652,
        655 => break 'b655,
        657 => break 'b657,
        658 => break 'b658,
        661 => break 'b661,
        663 => break 'b663,
        666 => break 'b666,
        669 => break 'b669,
        672 => break 'b672,
        674 => break 'b674,
        675 => break 'b675,
        676 => break 'b676,
        677 => break 'b677,
        680 => break 'b680,
        682 => break 'b682,
        683 => break 'b683,
        684 => break 'b684,
        685 => break 'b685,
        687 => break 'b687,
        689 => break 'b689,
        690 => break 'b690,
        693 => break 'b693,
        695 => break 'b695,
        696 => break 'b696,
        699 => break 'b699,
        701 => break 'b701,
        702 => break 'b702,
        705 => break 'b705,
        707 => break 'b707,
        708 => break 'b708,
        711 => break 'b711,
        722 => break 'b722,
        723 => break 'b723,
        729 => break 'b729,
        730 => break 'b730,
        733 => break 'b733,
        737 => break 'b737,
        738 => break 'b738,
        741 => break 'b741,
        750 => break 'b750,
        753 => break 'b753,
        756 => break 'b756,
        764 => break 'b764,
        766 => break 'b766,
        769 => break 'b769,
        771 => break 'b771,
        774 => break 'b774,
        777 => break 'b777,
        780 => break 'b780,
        782 => break 'b782,
        783 => break 'b783,
        784 => break 'b784,
        785 => break 'b785,
        788 => break 'b788,
        790 => break 'b790,
        791 => break 'b791,
        793 => break 'b793,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    match ctx.init_call(0, SymbolId(41)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(45)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(2, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 4 }; }
    match ctx.init_call(4, SymbolId(42)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(5);
    }
    if let Err(exit) = ctx.send_value(6, Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(7, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 9 }; }
    if ctx.load_int(Reg(10), 0i64) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.assign_reg(10, Reg(0), Reg(10)) { return exit; }
    break 'b626;
    }
    if let Err(exit) = ctx.load_const(12, Reg(37), ConstId(46)) { return exit; }
    'c13: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(13, Reg(11), value) { return exit; }
            break 'c13;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(13, FunctionId(2), (Reg(37), 1), (false, Reg(11)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(14, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.load_const(16, Reg(11), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(17, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(37), ConstId(46)) { return exit; }
    'c20: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(20, Reg(11), value) { return exit; }
            break 'c20;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(20, FunctionId(1), (Reg(37), 1), (false, Reg(11)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(21, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 23 }; }
    if let Err(exit) = ctx.load_const(23, Reg(11), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(24, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.new_array(26, Reg(11), 7) { return exit; }
    if ctx.load_int(Reg(12), 1i64) { return CompiledExit::Destructors { ip: 28 }; }
    if let Err(exit) = ctx.array_push(28, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.load_const(29, Reg(12), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.array_push(30, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.new_array(31, Reg(12), 2) { return exit; }
    if ctx.load_int(Reg(13), 1i64) { return CompiledExit::Destructors { ip: 33 }; }
    if let Err(exit) = ctx.array_push(33, Reg(12), Reg(13)) { return exit; }
    if ctx.load_int(Reg(13), 2i64) { return CompiledExit::Destructors { ip: 35 }; }
    if let Err(exit) = ctx.array_push(35, Reg(12), Reg(13)) { return exit; }
    if let Err(exit) = ctx.array_push(36, Reg(11), Reg(12)) { return exit; }
    if ctx.load_bool(Reg(12), true) { return CompiledExit::Destructors { ip: 38 }; }
    if let Err(exit) = ctx.array_push(38, Reg(11), Reg(12)) { return exit; }
    if ctx.load_null(Reg(12)) { return CompiledExit::Destructors { ip: 40 }; }
    if let Err(exit) = ctx.array_push(40, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.load_const(41, Reg(12), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.array_push(42, Reg(11), Reg(12)) { return exit; }
    match ctx.new_object(43, SymbolId(45)) {
        Ok(44) => {}
        Ok(45) => { break 'b45; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(44, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(45, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.iter_start(46, IterId(14), Reg(11)) { return exit; }
    }
    match ctx.iter_next(47, IterId(14), Reg(1), Target(55)) {
        Ok(48) => {}
        Ok(55) => { break 'b55; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c48: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(48, Reg(15), value) { return exit; }
            break 'c48;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(48, FunctionId(3), (Reg(1), 1), (true, Reg(15)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(49, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Err(exit) = ctx.load_const(51, Reg(15), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(52, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 54 }; }
    if let Some(exit) = ctx.check_yield(47) { return exit; } state = 47; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(55, IterId(14)) { return exit; }
    if let Err(exit) = ctx.clear_regs(56, &[Reg(11), Reg(12)]) { return exit; }
    if let Err(exit) = ctx.load_const(58, Reg(15), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(59, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 61 }; }
    if let Err(exit) = ctx.load_const(61, Reg(37), ConstId(49)) { return exit; }
    'c62: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(62, Reg(15), value) { return exit; }
            break 'c62;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(62, FunctionId(4), (Reg(37), 1), (false, Reg(15)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(63, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 65 }; }
    if let Err(exit) = ctx.load_const(65, Reg(15), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(66, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 68 }; }
    if let Err(exit) = ctx.load_const(68, Reg(37), ConstId(50)) { return exit; }
    'c69: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(69, Reg(15), value) { return exit; }
            break 'c69;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(69, FunctionId(4), (Reg(37), 1), (false, Reg(15)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(70, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 72 }; }
    if let Err(exit) = ctx.load_const(72, Reg(15), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(73, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 75 }; }
    if let Err(exit) = ctx.load_const(75, Reg(37), ConstId(51)) { return exit; }
    'c76: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(76, Reg(15), value) { return exit; }
            break 'c76;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(76, FunctionId(4), (Reg(37), 1), (false, Reg(15)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(77, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 79 }; }
    if let Err(exit) = ctx.load_const(79, Reg(15), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(80, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 82 }; }
    if let Err(exit) = ctx.load_const(82, Reg(37), ConstId(30)) { return exit; }
    'c83: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(83, Reg(15), value) { return exit; }
            break 'c83;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(83, FunctionId(4), (Reg(37), 1), (false, Reg(15)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(84, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 86 }; }
    if let Err(exit) = ctx.load_const(86, Reg(15), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(87, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 89 }; }
    if let Err(exit) = ctx.new_array(89, Reg(15), 0) { return exit; }
    if let Err(exit) = ctx.load_const(90, Reg(16), ConstId(20)) { return exit; }
    if ctx.load_int(Reg(17), 1i64) { return CompiledExit::Destructors { ip: 92 }; }
    if let Err(exit) = ctx.array_set(92, Reg(15), Reg(16), Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(93, Reg(16), ConstId(24)) { return exit; }
    if ctx.load_null(Reg(17)) { return CompiledExit::Destructors { ip: 95 }; }
    if let Err(exit) = ctx.array_set(95, Reg(15), Reg(16), Reg(17)) { return exit; }
    if let Err(exit) = ctx.assign_take(96, Reg(2), Reg(15)) { return exit; }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 98 }; }
    if let Err(exit) = ctx.move_reg(98, Reg(37), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(99, Reg(38), ConstId(20)) { return exit; }
    'c100: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(100, Reg(18), value) { return exit; }
            break 'c100;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(100, FunctionId(5), (Reg(37), 2), (false, Reg(18)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(101, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 103 }; }
    if let Err(exit) = ctx.load_const(103, Reg(18), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(104, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 106 }; }
    match ctx.init_call(106, SymbolId(48)) {
        Ok(107) => {}
        Ok(108) => { break 'b108; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(107, Reg(37), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(108, Reg(38), ConstId(24)) { return exit; }
    'c109: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(109, Reg(18), value) { return exit; }
            break 'c109;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(109, FunctionId(5), (Reg(37), 2), (false, Reg(18)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(110, Reg(18)) { return exit; }
    if let Err(exit) = ctx.send_const(111, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(112, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(113, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 115 }; }
    if let Err(exit) = ctx.load_const(115, Reg(18), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(116, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 118 }; }
    if let Err(exit) = ctx.move_reg(118, Reg(37), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(119, Reg(38), ConstId(11)) { return exit; }
    'c120: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(120, Reg(18), value) { return exit; }
            break 'c120;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(120, FunctionId(5), (Reg(37), 2), (false, Reg(18)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(121, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 123 }; }
    if let Err(exit) = ctx.load_const(123, Reg(18), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(124, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 126 }; }
    if let Err(exit) = ctx.move_reg(126, Reg(37), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(127, Reg(38), ConstId(52)) { return exit; }
    'c128: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(128, Reg(18), value) { return exit; }
            break 'c128;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(128, FunctionId(5), (Reg(37), 2), (false, Reg(18)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(129, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 131 }; }
    if let Err(exit) = ctx.load_const(131, Reg(18), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(132, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 134 }; }
    if let Err(exit) = ctx.move_reg(134, Reg(37), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(135, Reg(38), ConstId(20)) { return exit; }
    'c136: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(136, Reg(18), value) { return exit; }
            break 'c136;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(136, FunctionId(6), (Reg(37), 2), (false, Reg(18)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(137, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 139 }; }
    if let Err(exit) = ctx.load_const(139, Reg(18), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(140, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 142 }; }
    'c142: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 0, phera_aot_u0_f8::<false>) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(142, Reg(18), value) { return exit; }
            break 'c142;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(142, FunctionId(7), (Reg(37), 0), (false, Reg(18)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(143, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 145 }; }
    if let Err(exit) = ctx.load_const(145, Reg(18), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(146, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 148 }; }
    if let Err(exit) = ctx.new_array(148, Reg(18), 3) { return exit; }
    if ctx.load_int(Reg(19), 1i64) { return CompiledExit::Destructors { ip: 150 }; }
    if let Err(exit) = ctx.array_push(150, Reg(18), Reg(19)) { return exit; }
    if ctx.load_int(Reg(19), 2i64) { return CompiledExit::Destructors { ip: 152 }; }
    if let Err(exit) = ctx.array_push(152, Reg(18), Reg(19)) { return exit; }
    if ctx.load_int(Reg(19), 3i64) { return CompiledExit::Destructors { ip: 154 }; }
    if let Err(exit) = ctx.array_push(154, Reg(18), Reg(19)) { return exit; }
    if let Err(exit) = ctx.move_reg(155, Reg(37), Reg(18)) { return exit; }
    'c156: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(156, Reg(18), value) { return exit; }
            break 'c156;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(156, FunctionId(9), (Reg(37), 1), (false, Reg(18)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(157, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 159 }; }
    if let Err(exit) = ctx.load_const(159, Reg(18), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(160, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 162 }; }
    if let Err(exit) = ctx.load_const(162, Reg(37), ConstId(53)) { return exit; }
    'c163: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(163, Reg(18), value) { return exit; }
            break 'c163;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(163, FunctionId(9), (Reg(37), 1), (false, Reg(18)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(164, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 166 }; }
    if let Err(exit) = ctx.load_const(166, Reg(18), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(167, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 169 }; }
    if let Err(exit) = ctx.new_array(169, Reg(18), 0) { return exit; }
    if let Err(exit) = ctx.load_const(170, Reg(19), ConstId(7)) { return exit; }
    if ctx.load_int(Reg(20), 1i64) { return CompiledExit::Destructors { ip: 172 }; }
    if let Err(exit) = ctx.array_set(172, Reg(18), Reg(19), Reg(20)) { return exit; }
    if let Err(exit) = ctx.load_const(173, Reg(19), ConstId(8)) { return exit; }
    if ctx.load_int(Reg(20), 2i64) { return CompiledExit::Destructors { ip: 175 }; }
    if let Err(exit) = ctx.array_set(175, Reg(18), Reg(19), Reg(20)) { return exit; }
    if let Err(exit) = ctx.move_reg(176, Reg(37), Reg(18)) { return exit; }
    if ctx.load_int(Reg(38), 2i64) { return CompiledExit::Destructors { ip: 178 }; }
    'c178: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(178, Reg(18), value) { return exit; }
            break 'c178;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(178, FunctionId(10), (Reg(37), 2), (false, Reg(18)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 180 }; }
    if let Err(exit) = ctx.echo(180, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 182 }; }
    if let Err(exit) = ctx.load_const(182, Reg(18), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(183, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 185 }; }
    match ctx.init_call(185, SymbolId(48)) {
        Ok(186) => {}
        Ok(187) => { break 'b187; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.new_array(186, Reg(18), 1) { return exit; }
    }
    if ctx.load_int(Reg(19), 1i64) { return CompiledExit::Destructors { ip: 188 }; }
    if let Err(exit) = ctx.array_push(188, Reg(18), Reg(19)) { return exit; }
    if let Err(exit) = ctx.move_reg(189, Reg(37), Reg(18)) { return exit; }
    if ctx.load_int(Reg(38), 5i64) { return CompiledExit::Destructors { ip: 191 }; }
    'c191: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(191, Reg(18), value) { return exit; }
            break 'c191;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(191, FunctionId(10), (Reg(37), 2), (false, Reg(18)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(192, Reg(18)) { return exit; }
    if let Err(exit) = ctx.send_const(193, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(194, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(195, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 197 }; }
    if let Err(exit) = ctx.load_const(197, Reg(18), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(198, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 200 }; }
    match ctx.init_call(200, SymbolId(48)) {
        Ok(201) => {}
        Ok(202) => { break 'b202; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(37), 5i64) { return CompiledExit::Destructors { ip: 202 }; }
    }
    if ctx.load_int(Reg(38), 1i64) { return CompiledExit::Destructors { ip: 203 }; }
    if ctx.load_int(Reg(39), 9i64) { return CompiledExit::Destructors { ip: 204 }; }
    'c204: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(39)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1), Some(a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            ctx.direct_consume(Reg(39));
            if let Err(exit) = ctx.direct_result(204, Reg(18), value) { return exit; }
            break 'c204;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(204, FunctionId(13), (Reg(37), 3), (false, Reg(18)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(205, Reg(18)) { return exit; }
    if let Err(exit) = ctx.send_const(206, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(207, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(208, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 210 }; }
    match ctx.init_call(210, SymbolId(48)) {
        Ok(211) => {}
        Ok(212) => { break 'b212; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(37), 0i64) { return CompiledExit::Destructors { ip: 212 }; }
    }
    if ctx.load_int(Reg(38), 1i64) { return CompiledExit::Destructors { ip: 213 }; }
    if ctx.load_int(Reg(39), 9i64) { return CompiledExit::Destructors { ip: 214 }; }
    'c214: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(39)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1), Some(a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            ctx.direct_consume(Reg(39));
            if let Err(exit) = ctx.direct_result(214, Reg(18), value) { return exit; }
            break 'c214;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(214, FunctionId(13), (Reg(37), 3), (false, Reg(18)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(215, Reg(18)) { return exit; }
    if let Err(exit) = ctx.send_const(216, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(217, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(218, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 220 }; }
    match ctx.init_call(220, SymbolId(48)) {
        Ok(221) => {}
        Ok(222) => { break 'b222; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(37), 10i64) { return CompiledExit::Destructors { ip: 222 }; }
    }
    if ctx.load_int(Reg(38), 1i64) { return CompiledExit::Destructors { ip: 223 }; }
    if ctx.load_int(Reg(39), 9i64) { return CompiledExit::Destructors { ip: 224 }; }
    'c224: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(39)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1), Some(a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            ctx.direct_consume(Reg(39));
            if let Err(exit) = ctx.direct_result(224, Reg(18), value) { return exit; }
            break 'c224;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(224, FunctionId(13), (Reg(37), 3), (false, Reg(18)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(225, Reg(18)) { return exit; }
    if let Err(exit) = ctx.send_const(226, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(227, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(228, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 230 }; }
    if let Err(exit) = ctx.load_const(230, Reg(18), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(231, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 233 }; }
    match ctx.new_object(233, SymbolId(34)) {
        Ok(234) => {}
        Ok(235) => { break 'b235; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(234, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(235, Reg(3), Reg(18)) { return exit; }
    match ctx.new_object(236, SymbolId(45)) {
        Ok(237) => {}
        Ok(238) => { break 'b238; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(237, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(238, Reg(4), Reg(21)) { return exit; }
    if let Err(exit) = ctx.load_const(239, Reg(22), ConstId(54)) { return exit; }
    match ctx.call_method_at(240, MethodSiteId(0), Reg(22)) {
        Ok(241) => {}
        Ok(244) => { break 'b244; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(241, Reg(3), NameId(42)) {
        Ok(242) => {}
        Ok(243) => { break 'b243; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(242, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(243, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(244, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 246 }; }
    if let Err(exit) = ctx.load_const(246, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(247, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 249 }; }
    if let Err(exit) = ctx.load_const(249, Reg(22), ConstId(52)) { return exit; }
    match ctx.call_method_at(250, MethodSiteId(1), Reg(22)) {
        Ok(251) => {}
        Ok(254) => { break 'b254; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(251, Reg(4), NameId(24)) {
        Ok(252) => {}
        Ok(253) => { break 'b253; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(252, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(253, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(254, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 256 }; }
    if let Err(exit) = ctx.load_const(256, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(257, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 259 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f39::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f39::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(259, Reg(22), value) { return exit; }
            break 'b262;
        }
    }
    match ctx.call_method_known(259, MethodSiteId(2), Reg(22), phera_aot_u0_f39::<G>) {
        Ok(260) => {}
        Ok(262) => { break 'b262; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(260, Reg(4), NameId(43)) {
        Ok(261) => {}
        Ok(262) => { break 'b262; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(261, Reg(22), phera_aot_u0_f39::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(262, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 264 }; }
    if let Err(exit) = ctx.load_const(264, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(265, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 267 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 267, (0, phera_aot_u0_f25::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f25::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(267, Reg(22), value) { return exit; }
            break 'b269;
        }
    }
    match ctx.init_static_call(267, (SymbolId(34), SymbolId(32)), ClassBinding::Explicit) {
        Ok(268) => {}
        Ok(269) => { break 'b269; }
        Ok(270) => { break 'b270; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(268, Reg(22), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(269, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 271 }; }
    if let Err(exit) = ctx.load_const(271, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(272, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 274 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 274, (0, phera_aot_u0_f25::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f25::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(274, Reg(22), value) { return exit; }
            break 'b276;
        }
    }
    match ctx.init_static_call(274, (SymbolId(45), SymbolId(32)), ClassBinding::Explicit) {
        Ok(275) => {}
        Ok(276) => { break 'b276; }
        Ok(277) => { break 'b277; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(275, Reg(22), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(276, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 278 }; }
    if let Err(exit) = ctx.load_const(278, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(279, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 281 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 281, (0, phera_aot_u0_f26::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f26::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(281, Reg(22), value) { return exit; }
            break 'b283;
        }
    }
    match ctx.init_static_call(281, (SymbolId(34), SymbolId(54)), ClassBinding::Explicit) {
        Ok(282) => {}
        Ok(283) => { break 'b283; }
        Ok(284) => { break 'b284; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(282, Reg(22), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(283, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 285 }; }
    if let Err(exit) = ctx.load_const(285, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(286, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 288 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 288, (0, phera_aot_u0_f26::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f26::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(288, Reg(22), value) { return exit; }
            break 'b290;
        }
    }
    match ctx.init_static_call(288, (SymbolId(45), SymbolId(54)), ClassBinding::Explicit) {
        Ok(289) => {}
        Ok(290) => { break 'b290; }
        Ok(291) => { break 'b291; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(289, Reg(22), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(290, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 292 }; }
    if let Err(exit) = ctx.load_const(292, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(293, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 295 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 295, (1, phera_aot_u0_f27::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(20)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f27::<G>(ctx, g, this.as_ref(), gc, depth, Some(a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(295, Reg(22), value) { return exit; }
            break 'b298;
        }
    }
    match ctx.init_static_call(295, (SymbolId(34), SymbolId(55)), ClassBinding::Explicit) {
        Ok(296) => {}
        Ok(297) => { break 'b297; }
        Ok(298) => { break 'b298; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(296, ConstId(20)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(297, Reg(22), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(298, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 300 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 300, (1, phera_aot_u0_f27::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(15)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f27::<G>(ctx, g, this.as_ref(), gc, depth, Some(a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(300, Reg(22), value) { return exit; }
            break 'b303;
        }
    }
    match ctx.init_static_call(300, (SymbolId(34), SymbolId(55)), ClassBinding::Explicit) {
        Ok(301) => {}
        Ok(302) => { break 'b302; }
        Ok(303) => { break 'b303; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(301, ConstId(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(302, Reg(22), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(303, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 305 }; }
    if let Err(exit) = ctx.load_const(305, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(306, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 308 }; }
    match ctx.init_call(308, SymbolId(48)) {
        Ok(309) => {}
        Ok(310) => { break 'b310; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 309, (1, phera_aot_u0_f28::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(21)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f28::<G>(ctx, g, this.as_ref(), gc, depth, Some(a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(309, Reg(22), value) { return exit; }
            break 'b312;
        }
    }
    match ctx.init_static_call(309, (SymbolId(34), SymbolId(56)), ClassBinding::Explicit) {
        Ok(310) => {}
        Ok(311) => { break 'b311; }
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(310, ConstId(21)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(311, Reg(22), phera_aot_u0_f28::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(312, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(313, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(314, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(315, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 317 }; }
    match ctx.init_call(317, SymbolId(48)) {
        Ok(318) => {}
        Ok(319) => { break 'b319; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 318, (1, phera_aot_u0_f28::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(12)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f28::<G>(ctx, g, this.as_ref(), gc, depth, Some(a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(318, Reg(22), value) { return exit; }
            break 'b321;
        }
    }
    match ctx.init_static_call(318, (SymbolId(34), SymbolId(56)), ClassBinding::Explicit) {
        Ok(319) => {}
        Ok(320) => { break 'b320; }
        Ok(321) => { break 'b321; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(319, ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(320, Reg(22), phera_aot_u0_f28::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(321, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(322, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(323, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(324, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 326 }; }
    if let Err(exit) = ctx.load_const(326, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(327, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 329 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 329, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(329, Reg(22), value) { return exit; }
            break 'b331;
        }
    }
    match ctx.init_static_call(329, (SymbolId(34), SymbolId(57)), ClassBinding::Explicit) {
        Ok(330) => {}
        Ok(331) => { break 'b331; }
        Ok(332) => { break 'b332; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(330, Reg(22), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(331, BuiltinUnary::GetClass, Reg(23), Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 333 }; }
    if let Err(exit) = ctx.echo(333, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 335 }; }
    if let Err(exit) = ctx.load_const(335, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(336, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 338 }; }
    match ctx.init_call(338, SymbolId(48)) {
        Ok(339) => {}
        Ok(340) => { break 'b340; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 339, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(339, Reg(22), value) { return exit; }
            break 'b341;
        }
    }
    match ctx.init_static_call(339, (SymbolId(34), SymbolId(57)), ClassBinding::Explicit) {
        Ok(340) => {}
        Ok(341) => { break 'b341; }
        Ok(342) => { break 'b342; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(340, Reg(22), phera_aot_u0_f30::<G>) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 341, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(341, Reg(23), value) { return exit; }
            break 'b343;
        }
    }
    match ctx.init_static_call(341, (SymbolId(34), SymbolId(57)), ClassBinding::Explicit) {
        Ok(342) => {}
        Ok(343) => { break 'b343; }
        Ok(344) => { break 'b344; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(342, Reg(23), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.identical(343, Reg(22), (Reg(22), Reg(23)), false) { return exit; }
    }
    if let Err(exit) = ctx.send_value(344, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(345, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(346, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 348 }; }
    if let Err(exit) = ctx.echo(348, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 350 }; }
    if let Err(exit) = ctx.load_const(350, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(351, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 353 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f31::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f31::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(353, Reg(22), value) { return exit; }
            break 'b356;
        }
    }
    match ctx.call_method_known(353, MethodSiteId(3), Reg(22), phera_aot_u0_f31::<G>) {
        Ok(354) => {}
        Ok(356) => { break 'b356; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(354, Reg(3), NameId(44)) {
        Ok(355) => {}
        Ok(356) => { break 'b356; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(355, Reg(22), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(356, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 358 }; }
    if let Err(exit) = ctx.load_const(358, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(359, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 361 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 0, phera_aot_u0_f31::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f31::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(361, Reg(22), value) { return exit; }
            break 'b364;
        }
    }
    match ctx.call_method_known(361, MethodSiteId(4), Reg(22), phera_aot_u0_f31::<G>) {
        Ok(362) => {}
        Ok(364) => { break 'b364; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(362, Reg(4), NameId(44)) {
        Ok(363) => {}
        Ok(364) => { break 'b364; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(363, Reg(22), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(364, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 366 }; }
    if let Err(exit) = ctx.load_const(366, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(367, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 369 }; }
    match ctx.init_call(369, SymbolId(48)) {
        Ok(370) => {}
        Ok(371) => { break 'b371; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(370, Reg(22), ConstId(22)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 1, phera_aot_u0_f32::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(22)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f32::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(371, Reg(22), value) { return exit; }
            break 'b375;
        }
    }
    match ctx.call_method_known(371, MethodSiteId(5), Reg(22), phera_aot_u0_f32::<G>) {
        Ok(372) => {}
        Ok(375) => { break 'b375; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(372, Reg(3), NameId(45)) {
        Ok(373) => {}
        Ok(374) => { break 'b374; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(373, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(374, Reg(22), phera_aot_u0_f32::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(375, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(376, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(377, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(378, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 380 }; }
    match ctx.init_call(380, SymbolId(48)) {
        Ok(381) => {}
        Ok(382) => { break 'b382; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(381, Reg(22), ConstId(24)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), &receiver, 1, phera_aot_u0_f32::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(22)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f32::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(382, Reg(22), value) { return exit; }
            break 'b386;
        }
    }
    match ctx.call_method_known(382, MethodSiteId(6), Reg(22), phera_aot_u0_f32::<G>) {
        Ok(383) => {}
        Ok(386) => { break 'b386; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(383, Reg(3), NameId(45)) {
        Ok(384) => {}
        Ok(385) => { break 'b385; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(384, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(385, Reg(22), phera_aot_u0_f32::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(386, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(387, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(388, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(389, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 391 }; }
    if let Err(exit) = ctx.load_const(391, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(392, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 394 }; }
    if let Err(exit) = ctx.load_const(394, Reg(22), ConstId(22)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(7), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(22)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(395, Reg(22), value) { return exit; }
            break 'b399;
        }
    }
    match ctx.call_method_known(395, MethodSiteId(7), Reg(22), phera_aot_u0_f33::<G>) {
        Ok(396) => {}
        Ok(399) => { break 'b399; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(396, Reg(3), NameId(46)) {
        Ok(397) => {}
        Ok(398) => { break 'b398; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(397, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(398, Reg(22), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(399, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 401 }; }
    if let Err(exit) = ctx.load_const(401, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(402, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 404 }; }
    if let Err(exit) = ctx.load_const(404, Reg(22), ConstId(24)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(22)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(405, Reg(22), value) { return exit; }
            break 'b409;
        }
    }
    match ctx.call_method_known(405, MethodSiteId(8), Reg(22), phera_aot_u0_f33::<G>) {
        Ok(406) => {}
        Ok(409) => { break 'b409; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(406, Reg(3), NameId(46)) {
        Ok(407) => {}
        Ok(408) => { break 'b408; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(407, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(408, Reg(22), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(409, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 411 }; }
    if let Err(exit) = ctx.load_const(411, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(412, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 414 }; }
    if let Err(exit) = ctx.load_const(414, Reg(22), ConstId(12)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(22)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(415, Reg(22), value) { return exit; }
            break 'b419;
        }
    }
    match ctx.call_method_known(415, MethodSiteId(9), Reg(22), phera_aot_u0_f33::<G>) {
        Ok(416) => {}
        Ok(419) => { break 'b419; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(416, Reg(3), NameId(46)) {
        Ok(417) => {}
        Ok(418) => { break 'b418; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(417, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(418, Reg(22), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(419, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 421 }; }
    if let Err(exit) = ctx.load_const(421, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(422, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 424 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(10), &receiver, 0, phera_aot_u0_f34::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f34::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(424, Reg(22), value) { return exit; }
            break 'b427;
        }
    }
    match ctx.call_method_known(424, MethodSiteId(10), Reg(22), phera_aot_u0_f34::<G>) {
        Ok(425) => {}
        Ok(427) => { break 'b427; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(425, Reg(3), NameId(47)) {
        Ok(426) => {}
        Ok(427) => { break 'b427; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(426, Reg(22), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(427, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 429 }; }
    if let Err(exit) = ctx.load_const(429, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(430, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 432 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(11), &receiver, 0, phera_aot_u0_f34::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f34::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(432, Reg(22), value) { return exit; }
            break 'b435;
        }
    }
    match ctx.call_method_known(432, MethodSiteId(11), Reg(22), phera_aot_u0_f34::<G>) {
        Ok(433) => {}
        Ok(435) => { break 'b435; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(433, Reg(4), NameId(47)) {
        Ok(434) => {}
        Ok(435) => { break 'b435; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(434, Reg(22), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(435, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 437 }; }
    if let Err(exit) = ctx.load_const(437, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(438, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 440 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(12), &receiver, 0, phera_aot_u0_f40::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f40::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(440, Reg(22), value) { return exit; }
            break 'b443;
        }
    }
    match ctx.call_method_known(440, MethodSiteId(12), Reg(22), phera_aot_u0_f40::<G>) {
        Ok(441) => {}
        Ok(443) => { break 'b443; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(441, Reg(4), NameId(48)) {
        Ok(442) => {}
        Ok(443) => { break 'b443; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(442, Reg(22), phera_aot_u0_f40::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(443, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 445 }; }
    if let Err(exit) = ctx.load_const(445, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(446, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 448 }; }
    match ctx.init_call(448, SymbolId(48)) {
        Ok(449) => {}
        Ok(450) => { break 'b450; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(13), &receiver, 1, phera_aot_u0_f35::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f35::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(449, Reg(22), value) { return exit; }
            break 'b453;
        }
    }
    match ctx.call_method_known(449, MethodSiteId(13), Reg(22), phera_aot_u0_f35::<G>) {
        Ok(450) => {}
        Ok(453) => { break 'b453; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(450, Reg(3), NameId(49)) {
        Ok(451) => {}
        Ok(452) => { break 'b452; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(451, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(452, Reg(22), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(453, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(454, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(455, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(456, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 458 }; }
    match ctx.init_call(458, SymbolId(48)) {
        Ok(459) => {}
        Ok(460) => { break 'b460; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(14), &receiver, 1, phera_aot_u0_f35::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f35::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(459, Reg(22), value) { return exit; }
            break 'b463;
        }
    }
    match ctx.call_method_known(459, MethodSiteId(14), Reg(22), phera_aot_u0_f35::<G>) {
        Ok(460) => {}
        Ok(463) => { break 'b463; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(460, Reg(4), NameId(49)) {
        Ok(461) => {}
        Ok(462) => { break 'b462; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(461, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(462, Reg(22), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(463, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(464, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(465, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(466, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 468 }; }
    match ctx.init_call(468, SymbolId(48)) {
        Ok(469) => {}
        Ok(470) => { break 'b470; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(469, Reg(22), ConstId(7)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(15), &receiver, 1, phera_aot_u0_f35::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(22)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f35::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(470, Reg(22), value) { return exit; }
            break 'b474;
        }
    }
    match ctx.call_method_known(470, MethodSiteId(15), Reg(22), phera_aot_u0_f35::<G>) {
        Ok(471) => {}
        Ok(474) => { break 'b474; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(471, Reg(3), NameId(49)) {
        Ok(472) => {}
        Ok(473) => { break 'b473; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(472, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(473, Reg(22), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(474, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(475, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(476, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(477, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 479 }; }
    if let Err(exit) = ctx.load_const(479, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(480, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 482 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(16), &receiver, 1, phera_aot_u0_f36::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f36::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(482, Reg(22), value) { return exit; }
            break 'b486;
        }
    }
    match ctx.call_method_known(482, MethodSiteId(16), Reg(22), phera_aot_u0_f36::<G>) {
        Ok(483) => {}
        Ok(486) => { break 'b486; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(483, Reg(3), NameId(50)) {
        Ok(484) => {}
        Ok(485) => { break 'b485; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(484, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(485, Reg(22), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(486, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 488 }; }
    if let Err(exit) = ctx.load_const(488, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(489, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 491 }; }
    match ctx.init_method_call(491, Reg(3), NameId(50)) {
        Ok(492) => {}
        Ok(493) => { break 'b493; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(492, SymbolId(58)) {
        Ok(493) => {}
        Ok(494) => { break 'b494; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(493, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(494, Reg(22)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(495, Reg(23), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(496, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 498 }; }
    if let Err(exit) = ctx.load_const(498, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(499, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 501 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(17), &receiver, 0, phera_aot_u0_f22::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f22::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(501, Reg(22), value) { return exit; }
            break 'b504;
        }
    }
    match ctx.call_method_known(501, MethodSiteId(17), Reg(22), phera_aot_u0_f22::<G>) {
        Ok(502) => {}
        Ok(504) => { break 'b504; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(502, Reg(3), NameId(51)) {
        Ok(503) => {}
        Ok(504) => { break 'b504; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(503, Reg(22), phera_aot_u0_f22::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(504, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 506 }; }
    if let Err(exit) = ctx.load_const(506, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(507, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 509 }; }
    if let Err(exit) = ctx.new_array(509, Reg(22), 2) { return exit; }
    if ctx.load_int(Reg(23), 7i64) { return CompiledExit::Destructors { ip: 511 }; }
    if let Err(exit) = ctx.array_push(511, Reg(22), Reg(23)) { return exit; }
    if ctx.load_int(Reg(23), 8i64) { return CompiledExit::Destructors { ip: 513 }; }
    if let Err(exit) = ctx.array_push(513, Reg(22), Reg(23)) { return exit; }
    if let Err(exit) = ctx.move_reg(514, Reg(37), Reg(22)) { return exit; }
    'c515: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(515, Reg(22), value) { return exit; }
            break 'c515;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(515, FunctionId(11), (Reg(37), 1), (false, Reg(22)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 517 }; }
    if let Err(exit) = ctx.echo(517, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 519 }; }
    if let Err(exit) = ctx.load_const(519, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(520, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 522 }; }
    if let Err(exit) = ctx.load_const(522, Reg(37), ConstId(55)) { return exit; }
    'c523: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(523, Reg(22), value) { return exit; }
            break 'c523;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(523, FunctionId(11), (Reg(37), 1), (false, Reg(22)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(524, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 526 }; }
    if let Err(exit) = ctx.load_const(526, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(527, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 529 }; }
    match ctx.init_call(529, SymbolId(48)) {
        Ok(530) => {}
        Ok(531) => { break 'b531; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(18), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(530, Reg(22), value) { return exit; }
            break 'b533;
        }
    }
    match ctx.call_method_known(530, MethodSiteId(18), Reg(22), phera_aot_u0_f23::<G>) {
        Ok(531) => {}
        Ok(533) => { break 'b533; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(531, Reg(3), NameId(52)) {
        Ok(532) => {}
        Ok(533) => { break 'b533; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(532, Reg(22), phera_aot_u0_f23::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(533, Reg(22)) { return exit; }
    if let Err(exit) = ctx.send_const(534, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(535, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(536, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 538 }; }
    if let Err(exit) = ctx.load_const(538, Reg(22), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(539, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 541 }; }
    'c541: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 1, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(541, Reg(22), value) { return exit; }
            break 'c541;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(541, FunctionId(12), (Reg(3), 1), (true, Reg(22)), phera_aot_u0_f13::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(542, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 544 }; }
    if let Err(exit) = ctx.load_const(544, Reg(22), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(545, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 547 }; }
    match ctx.new_object(547, SymbolId(60)) {
        Ok(548) => {}
        Ok(549) => { break 'b549; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(548, ConstId(56)) { return exit; }
    }
    match ctx.new_object(549, SymbolId(61)) {
        Ok(550) => {}
        Ok(551) => { break 'b551; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(550, ConstId(57)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(551, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(552, Reg(22)) { return exit; }
    if let Err(exit) = ctx.call_prepared(553, Reg(23)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(554, Reg(5), Reg(23)) { return exit; }
    if let Err(exit) = ctx.load_const(555, Reg(24), ConstId(58)) { return exit; }
    match ctx.call_method_at(556, MethodSiteId(19), Reg(24)) {
        Ok(557) => {}
        Ok(560) => { break 'b560; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(557, Reg(5), NameId(42)) {
        Ok(558) => {}
        Ok(559) => { break 'b559; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(558, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(559, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.echo(560, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 562 }; }
    if let Err(exit) = ctx.load_const(562, Reg(24), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(563, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 565 }; }
    if let Err(exit) = ctx.load_const(565, Reg(24), ConstId(59)) { return exit; }
    match ctx.call_method_at(566, MethodSiteId(20), Reg(24)) {
        Ok(567) => {}
        Ok(570) => { break 'b570; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(567, Reg(5), NameId(24)) {
        Ok(568) => {}
        Ok(569) => { break 'b569; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(568, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(569, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.echo(570, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 572 }; }
    if let Err(exit) = ctx.load_const(572, Reg(24), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(573, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 575 }; }
    match ctx.call_method_known(575, MethodSiteId(21), Reg(24), phera_aot_u0_f43::<G>) {
        Ok(576) => {}
        Ok(578) => { break 'b578; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(576, Reg(5), NameId(53)) {
        Ok(577) => {}
        Ok(578) => { break 'b578; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(577, Reg(24), phera_aot_u0_f43::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(578, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 580 }; }
    if let Err(exit) = ctx.load_const(580, Reg(24), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(581, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 583 }; }
    match ctx.new_object(583, SymbolId(62)) {
        Ok(584) => {}
        Ok(585) => { break 'b585; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(584, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(585, Reg(6), Reg(24)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(22), &receiver, 0, phera_aot_u0_f48::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f48::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(586, Reg(25), value) { return exit; }
            break 'b589;
        }
    }
    match ctx.call_method_known(586, MethodSiteId(22), Reg(25), phera_aot_u0_f48::<G>) {
        Ok(587) => {}
        Ok(589) => { break 'b589; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(587, Reg(6), NameId(8)) {
        Ok(588) => {}
        Ok(589) => { break 'b589; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(588, Reg(25), phera_aot_u0_f48::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(589, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 591 }; }
    if let Err(exit) = ctx.load_const(591, Reg(25), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(592, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 594 }; }
    match ctx.init_call(594, SymbolId(48)) {
        Ok(595) => {}
        Ok(596) => { break 'b596; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(23), &receiver, 0, phera_aot_u0_f49::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f49::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(595, Reg(25), value) { return exit; }
            break 'b598;
        }
    }
    match ctx.call_method_known(595, MethodSiteId(23), Reg(25), phera_aot_u0_f49::<G>) {
        Ok(596) => {}
        Ok(598) => { break 'b598; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(596, Reg(6), NameId(54)) {
        Ok(597) => {}
        Ok(598) => { break 'b598; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(597, Reg(25), phera_aot_u0_f49::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(598, Reg(25)) { return exit; }
    if let Err(exit) = ctx.send_const(599, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(600, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.echo(601, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 603 }; }
    if let Err(exit) = ctx.load_const(603, Reg(25), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(604, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 606 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(24), &receiver, 0, phera_aot_u0_f50::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f50::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(606, Reg(25), value) { return exit; }
            break 'b609;
        }
    }
    match ctx.call_method_known(606, MethodSiteId(24), Reg(25), phera_aot_u0_f50::<G>) {
        Ok(607) => {}
        Ok(609) => { break 'b609; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(607, Reg(6), NameId(27)) {
        Ok(608) => {}
        Ok(609) => { break 'b609; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(608, Reg(25), phera_aot_u0_f50::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(609, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 611 }; }
    if let Err(exit) = ctx.load_const(611, Reg(25), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(612, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 614 }; }
    match ctx.new_object(614, SymbolId(63)) {
        Ok(615) => {}
        Ok(616) => { break 'b616; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(615, Reg(25)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(25)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(25), &receiver, 0, phera_aot_u0_f53::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f53::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(25));
            if let Err(exit) = ctx.direct_result(616, Reg(26), value) { return exit; }
            break 'b620;
        }
    }
    match ctx.call_method_known(616, MethodSiteId(25), Reg(26), phera_aot_u0_f53::<G>) {
        Ok(617) => {}
        Ok(620) => { break 'b620; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(617, Reg(25), NameId(29)) {
        Ok(618) => {}
        Ok(619) => { break 'b619; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 619 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(619, Reg(26), phera_aot_u0_f53::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(620, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 622 }; }
    if let Err(exit) = ctx.load_const(622, Reg(25), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(623, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 625 }; }
    if let Err(exit) = ctx.inc_dec_local(625, IncDec::PostIncrement, Reg(27), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(626, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(12) { return exit; } state = 12; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.init_call(627, SymbolId(48)) {
        Ok(628) => {}
        Ok(629) => { break 'b629; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.new_array(628, Reg(28), 0) { return exit; }
    }
    if let Err(exit) = ctx.load_const(629, Reg(29), ConstId(20)) { return exit; }
    if ctx.load_int(Reg(30), 1i64) { return CompiledExit::Destructors { ip: 631 }; }
    if let Err(exit) = ctx.array_set(631, Reg(28), Reg(29), Reg(30)) { return exit; }
    if let Err(exit) = ctx.move_reg(632, Reg(37), Reg(28)) { return exit; }
    if let Err(exit) = ctx.load_const(633, Reg(38), ConstId(21)) { return exit; }
    'c634: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(634, Reg(28), value) { return exit; }
            break 'c634;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(634, FunctionId(6), (Reg(37), 2), (false, Reg(28)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 636 }; }
    if let Err(exit) = ctx.send_value(636, Reg(28)) { return exit; }
    if let Err(exit) = ctx.send_const(637, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(638, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.echo(639, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 641 }; }
    if let Err(exit) = ctx.load_const(641, Reg(28), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(642, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 644 }; }
    match ctx.init_call(644, SymbolId(48)) {
        Ok(645) => {}
        Ok(646) => { break 'b646; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 645, (1, phera_aot_u0_f29::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(60)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f29::<G>(ctx, g, this.as_ref(), gc, depth, Some(a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(645, Reg(28), value) { return exit; }
            break 'b648;
        }
    }
    match ctx.init_static_call(645, (SymbolId(34), SymbolId(64)), ClassBinding::Explicit) {
        Ok(646) => {}
        Ok(647) => { break 'b647; }
        Ok(648) => { break 'b648; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(646, ConstId(60)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(647, Reg(28), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(648, Reg(28)) { return exit; }
    if let Err(exit) = ctx.send_const(649, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(650, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.echo(651, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 653 }; }
    if let Err(exit) = ctx.load_const(653, Reg(28), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(654, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 656 }; }
    'c656: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(656, Reg(29), value) { return exit; }
            break 'c656;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(656, FunctionId(8), (Reg(37), 0), (false, Reg(29)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(657, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 659 }; }
    if let Err(exit) = ctx.load_const(659, Reg(29), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(660, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 662 }; }
    break 'b683;
    }
    if let Err(exit) = ctx.instance_of(663, Reg(29), Reg(28), SymbolId(66)) { return exit; }
    match ctx.is_truthy(664, Reg(29)) {
        Ok(true) => { break 'b666; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b682;
    }
    if let Err(exit) = ctx.assign_take(666, Reg(7), Reg(28)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(667, BuiltinUnary::GetClass, Reg(31), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(668, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 670 }; }
    if let Err(exit) = ctx.load_const(670, Reg(31), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(671, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 673 }; }
    match ctx.call_method_at(673, MethodSiteId(26), Reg(31)) {
        Ok(674) => {}
        Ok(676) => { break 'b676; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(674, Reg(7), NameId(55)) {
        Ok(675) => {}
        Ok(676) => { break 'b676; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(675, Reg(31)) { return exit; }
    }
    if let Err(exit) = ctx.echo(676, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 678 }; }
    if let Err(exit) = ctx.load_const(678, Reg(31), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(679, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 681 }; }
    break 'b683;
    }
    return ctx.interpret_at(682);
    }
    match ctx.init_call(683, SymbolId(67)) {
        Ok(684) => {}
        Ok(685) => { break 'b685; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(684, ConstId(61)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(685, ConstId(62)) { return exit; }
    if let Err(exit) = ctx.call_prepared(686, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 688 }; }
    'c688: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(688, Reg(31), value) { return exit; }
            break 'c688;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(688, FunctionId(8), (Reg(37), 0), (false, Reg(31)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(689, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 691 }; }
    if let Err(exit) = ctx.load_const(691, Reg(31), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(692, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 694 }; }
    'c694: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(694, Reg(31), value) { return exit; }
            break 'c694;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(694, FunctionId(8), (Reg(37), 0), (false, Reg(31)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(695, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 697 }; }
    if let Err(exit) = ctx.load_const(697, Reg(31), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(698, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 700 }; }
    'c700: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>) else { break 'direct None };
            fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(700, Reg(31), value) { return exit; }
            break 'c700;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(700, FunctionId(53), (Reg(37), 0), (false, Reg(31)), phera_aot_u0_f54::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(701, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 703 }; }
    if let Err(exit) = ctx.load_const(703, Reg(31), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(704, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 706 }; }
    'c706: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>) else { break 'direct None };
            fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(706, Reg(31), value) { return exit; }
            break 'c706;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(706, FunctionId(53), (Reg(37), 0), (false, Reg(31)), phera_aot_u0_f54::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(707, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 709 }; }
    if let Err(exit) = ctx.load_const(709, Reg(31), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(710, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 712 }; }
    if let Err(exit) = ctx.new_array(712, Reg(31), 3) { return exit; }
    if ctx.load_int(Reg(32), 1i64) { return CompiledExit::Destructors { ip: 714 }; }
    if let Err(exit) = ctx.array_push(714, Reg(31), Reg(32)) { return exit; }
    if ctx.load_int(Reg(32), 2i64) { return CompiledExit::Destructors { ip: 716 }; }
    if let Err(exit) = ctx.array_push(716, Reg(31), Reg(32)) { return exit; }
    if ctx.load_int(Reg(32), 3i64) { return CompiledExit::Destructors { ip: 718 }; }
    if let Err(exit) = ctx.array_push(718, Reg(31), Reg(32)) { return exit; }
    if let Err(exit) = ctx.assign_take(719, Reg(8), Reg(31)) { return exit; }
    if ctx.load_int(Reg(33), 1i64) { return CompiledExit::Destructors { ip: 721 }; }
    if let Err(exit) = ctx.make_reference(721, Reg(36), PathId(0)) { return exit; }
    }
    return ctx.interpret_at(722);
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 724 }; }
    if let Err(exit) = ctx.move_reg(724, Reg(34), Reg(9)) { return exit; }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 726 }; }
    if ctx.load_int(Reg(33), 20i64) { return CompiledExit::Destructors { ip: 727 }; }
    if let Err(exit) = ctx.assign_reg(727, Reg(9), Reg(33)) { return exit; }
    'c728: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(728, Reg(33), value) { return exit; }
            break 'c728;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(728, FunctionId(9), (Reg(8), 1), (true, Reg(33)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(729, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 731 }; }
    if let Err(exit) = ctx.load_const(731, Reg(33), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(732, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 734 }; }
    if let Err(exit) = ctx.move_reg(734, Reg(37), Reg(8)) { return exit; }
    if ctx.load_int(Reg(38), 20i64) { return CompiledExit::Destructors { ip: 736 }; }
    'c736: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(38)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            ctx.direct_consume(Reg(38));
            if let Err(exit) = ctx.direct_result(736, Reg(33), value) { return exit; }
            break 'c736;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(736, FunctionId(10), (Reg(37), 2), (false, Reg(33)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(737, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 739 }; }
    if let Err(exit) = ctx.load_const(739, Reg(33), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(740, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 742 }; }
    if let Err(exit) = ctx.new_array(742, Reg(33), 0) { return exit; }
    if ctx.load_int(Reg(34), 1i64) { return CompiledExit::Destructors { ip: 744 }; }
    if let Err(exit) = ctx.array_push(744, Reg(33), Reg(34)) { return exit; }
    if let Err(exit) = ctx.load_const(745, Reg(34), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.load_const(746, Reg(35), ConstId(63)) { return exit; }
    if let Err(exit) = ctx.array_set(747, Reg(33), Reg(34), Reg(35)) { return exit; }
    if let Err(exit) = ctx.move_reg(748, Reg(37), Reg(33)) { return exit; }
    'c749: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(749, Reg(33), value) { return exit; }
            break 'c749;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(749, FunctionId(9), (Reg(37), 1), (false, Reg(33)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.clear_regs(750, &[Reg(34), Reg(35)]) { return exit; }
    if let Err(exit) = ctx.echo(752, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 754 }; }
    if let Err(exit) = ctx.load_const(754, Reg(33), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(755, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 757 }; }
    if let Err(exit) = ctx.new_array(757, Reg(34), 2) { return exit; }
    if ctx.load_int(Reg(35), 1i64) { return CompiledExit::Destructors { ip: 759 }; }
    if let Err(exit) = ctx.array_push(759, Reg(34), Reg(35)) { return exit; }
    if let Err(exit) = ctx.load_const(760, Reg(35), ConstId(53)) { return exit; }
    if let Err(exit) = ctx.array_push(761, Reg(34), Reg(35)) { return exit; }
    if let Err(exit) = ctx.move_reg(762, Reg(37), Reg(34)) { return exit; }
    'c763: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(37)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(37));
            if let Err(exit) = ctx.direct_result(763, Reg(34), value) { return exit; }
            break 'c763;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(763, FunctionId(9), (Reg(37), 1), (false, Reg(34)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 765 }; }
    if let Err(exit) = ctx.echo(765, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 767 }; }
    if let Err(exit) = ctx.load_const(767, Reg(34), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(768, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 770 }; }
    break 'b791;
    }
    if let Err(exit) = ctx.instance_of(771, Reg(34), Reg(33), SymbolId(69)) { return exit; }
    match ctx.is_truthy(772, Reg(34)) {
        Ok(true) => { break 'b774; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b790;
    }
    if let Err(exit) = ctx.assign_take(774, Reg(7), Reg(33)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(775, BuiltinUnary::GetClass, Reg(35), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(776, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 778 }; }
    if let Err(exit) = ctx.load_const(778, Reg(35), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(779, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 781 }; }
    match ctx.call_method_at(781, MethodSiteId(27), Reg(35)) {
        Ok(782) => {}
        Ok(784) => { break 'b784; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(782, Reg(7), NameId(55)) {
        Ok(783) => {}
        Ok(784) => { break 'b784; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(783, Reg(35)) { return exit; }
    }
    if let Err(exit) = ctx.echo(784, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 786 }; }
    if let Err(exit) = ctx.load_const(786, Reg(35), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(787, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 789 }; }
    break 'b791;
    }
    return ctx.interpret_at(790);
    }
    if let Err(exit) = ctx.load_const(791, Reg(35), ConstId(64)) { return exit; }
    if let Err(exit) = ctx.echo(792, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 794 }; }
    return ctx.return_at(794, None);
    }
}

// PHP: {closure:run():149}
pub fn phera_aot_u0_f57<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b13: {    'b12: {    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        12 => break 'b12,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(65)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(1), Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(7, &[Reg(1), Reg(2)]) { return exit; }
    if let Err(exit) = ctx.load_const(9, Reg(1), ConstId(66)) { return exit; }
    match ctx.compare_branch(10, BinaryOp::Identical, Reg(0), Reg(1)) {
        Ok(false) => { break 'b13; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    return ctx.interpret_at(11);
    }
    break 'b13;
    }
    return ctx.return_at(13, None);
}

// PHP: {initializer}
pub fn phera_aot_u0_f58<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(67)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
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
    (6, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>)),
    (7, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>)),
    (8, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>)),
    (9, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>)),
    (10, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>)),
    (11, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>)),
    (12, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>)),
    (13, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>)),
    (14, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>)),
    (15, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>)),
    (16, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f16::<false>, phera_aot_u0_f16::<true>)),
    (17, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f17::<false>, phera_aot_u0_f17::<true>)),
    (18, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f18::<false>, phera_aot_u0_f18::<true>)),
    (19, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>)),
    (20, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>)),
    (21, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>)),
    (22, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>)),
    (23, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>)),
    (24, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>)),
    (25, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f25::<false>, phera_aot_u0_f25::<true>)),
    (26, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f26::<false>, phera_aot_u0_f26::<true>)),
    (27, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f27::<false>, phera_aot_u0_f27::<true>)),
    (28, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f28::<false>, phera_aot_u0_f28::<true>)),
    (29, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f29::<false>, phera_aot_u0_f29::<true>)),
    (30, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f30::<false>, phera_aot_u0_f30::<true>)),
    (31, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f31::<false>, phera_aot_u0_f31::<true>)),
    (32, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f32::<false>, phera_aot_u0_f32::<true>)),
    (33, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f33::<false>, phera_aot_u0_f33::<true>)),
    (34, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f34::<false>, phera_aot_u0_f34::<true>)),
    (35, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f35::<false>, phera_aot_u0_f35::<true>)),
    (36, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f36::<false>, phera_aot_u0_f36::<true>)),
    (37, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f37::<false>, phera_aot_u0_f37::<true>)),
    (38, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f38::<false>, phera_aot_u0_f38::<true>)),
    (39, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f39::<false>, phera_aot_u0_f39::<true>)),
    (40, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f40::<false>, phera_aot_u0_f40::<true>)),
    (41, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f41::<false>, phera_aot_u0_f41::<true>)),
    (42, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f42::<false>, phera_aot_u0_f42::<true>)),
    (43, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f43::<false>, phera_aot_u0_f43::<true>)),
    (44, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f44::<false>, phera_aot_u0_f44::<true>)),
    (45, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f45::<false>, phera_aot_u0_f45::<true>)),
    (46, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f46::<false>, phera_aot_u0_f46::<true>)),
    (47, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f47::<false>, phera_aot_u0_f47::<true>)),
    (48, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f48::<false>, phera_aot_u0_f48::<true>)),
    (49, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f49::<false>, phera_aot_u0_f49::<true>)),
    (50, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f50::<false>, phera_aot_u0_f50::<true>)),
    (51, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f51::<false>, phera_aot_u0_f51::<true>)),
    (52, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f52::<false>, phera_aot_u0_f52::<true>)),
    (53, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f53::<false>, phera_aot_u0_f53::<true>)),
    (54, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f54::<false>, phera_aot_u0_f54::<true>)),
    (55, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f55::<false>, phera_aot_u0_f55::<true>)),
    (56, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f56::<false>, phera_aot_u0_f56::<true>)),
    (57, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f57::<false>, phera_aot_u0_f57::<true>)),
    (58, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f58::<false>, phera_aot_u0_f58::<true>)),
];
