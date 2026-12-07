//! Generated native AOT unit `parity_direct_a8.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, TypeMask};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Iter, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b43: {    'b40: {    'b38: {    'b36: {    'b35: {    'b28: {    'b27: {    'b23: {    'b20: {    'b18: {    'b16: {    'b14: {    'b13: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b0: {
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
        13 => break 'b13,
        14 => break 'b14,
        16 => break 'b16,
        18 => break 'b18,
        20 => break 'b20,
        23 => break 'b23,
        27 => break 'b27,
        28 => break 'b28,
        35 => break 'b35,
        36 => break 'b36,
        38 => break 'b38,
        40 => break 'b40,
        43 => break 'b43,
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
    if let Err(exit) = ctx.call_direct_compiled(8, FunctionId(55), (Reg(5), 0), (false, Reg(1)), phera_aot_u0_f56::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.load_const(10, Reg(5), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(7), ConstId(1)) { return exit; }
    match ctx.new_object(12, SymbolId(3)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(13, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(14, Reg(9), ConstId(2)) { return exit; }
    'c15: {
    if !G && !RESTARTS_U0_F59.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(58), 3, phera_aot_u0_f59::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(9)) else { break 'direct None };
            fast_u0_f59::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(7));
            ctx.direct_consume(Reg(8));
            ctx.direct_consume(Reg(9));
            if let Err(exit) = ctx.direct_result(15, Reg(2), value) { return exit; }
            break 'c15;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(15, FunctionId(58), (Reg(7), 3), (false, Reg(2)), phera_aot_u0_f59::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.move_reg(16, Reg(6), Reg(2)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(17, SymbolId(1), (Reg(5), 2), Reg(1), CallResult::Used) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.echo(19, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 21 }; }
    if let Err(exit) = ctx.load_const(21, Reg(1), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(22, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 24 }; }
    if let Err(exit) = ctx.load_const(24, Reg(5), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.load_const(25, Reg(7), ConstId(4)) { return exit; }
    match ctx.new_object(26, SymbolId(3)) {
        Ok(27) => {}
        Ok(28) => { break 'b28; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(27, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(28, Reg(8), Reg(1)) { return exit; }
    if let Err(exit) = ctx.new_array(29, Reg(2), 65535) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(30, Reg(3), SymbolId(3)) { return exit; }
    if let Err(exit) = ctx.load_const(31, Reg(4), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.array_set(32, Reg(2), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(33, Reg(9), Reg(2)) { return exit; }
    'c34: {
    if !G && !RESTARTS_U0_F59.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(58), 3, phera_aot_u0_f59::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(9)) else { break 'direct None };
            fast_u0_f59::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(7));
            ctx.direct_consume(Reg(8));
            ctx.direct_consume(Reg(9));
            if let Err(exit) = ctx.direct_result(34, Reg(2), value) { return exit; }
            break 'c34;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(34, FunctionId(58), (Reg(7), 3), (false, Reg(2)), phera_aot_u0_f59::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.clear_set(35, phera_bytecode::RegisterSet { first: Reg(1), others: 6 }) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(36, Reg(6), Reg(2)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(37, SymbolId(1), (Reg(5), 2), Reg(1), CallResult::Used) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 39 }; }
    if let Err(exit) = ctx.echo(39, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 41 }; }
    if let Err(exit) = ctx.load_const(41, Reg(1), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(42, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 44 }; }
    if ctx.load_int(Reg(1), 1i64) { return CompiledExit::Destructors { ip: 45 }; }
    return ctx.return_at(45, Some(Reg(1)));
}

// PHP: Shadow\strlen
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
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: Shadow\strlen (direct form)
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
    return Some(Value::Int(-1i64));
    return None;
}

// PHP: Shadow\size
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f2::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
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
    break 'b4;
    }
    'c3: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(1), value) { return exit; }
            break 'c3;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(3, FunctionId(0), (Reg(0), 1), (true, Reg(1)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    return ctx.return_at(4, Some(Reg(1)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: Shadow\size (direct form)
#[inline]
pub fn fast_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F2.give_up(); return None; }
    let value = fast_u0_f2_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::builtin(BuiltinUnary::Strlen, r0?)?; direct::set(&mut r1, value); }
    'b4: {
    break 'b4;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\size
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f3::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::Strlen, Reg(1), Reg(0)) { return exit; }
    break 'b6;
    }
    match ctx.init_call(3, SymbolId(5)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(5, Reg(1)) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
}

pub(crate) static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: App\size (direct form)
#[inline]
pub fn fast_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F3.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F3.give_up(); return None; }
    let value = fast_u0_f3_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F3.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f3_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::builtin(BuiltinUnary::Strlen, r0?)?; direct::set(&mut r1, value); }
    'b6: {
    break 'b6;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\kind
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
        if let Some(value) = value { return ctx.direct_entered(88, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b88: {    'b86: {    'b85: {    'b84: {    'b83: {    'b79: {    'b78: {    'b77: {    'b73: {    'b72: {    'b71: {    'b70: {    'b67: {    'b66: {    'b65: {    'b62: {    'b61: {    'b60: {    'b59: {    'b58: {    'b55: {    'b54: {    'b53: {    'b49: {    'b48: {    'b47: {    'b46: {    'b43: {    'b42: {    'b41: {    'b39: {    'b38: {    'b37: {    'b36: {    'b30: {    'b29: {    'b28: {    'b27: {    'b24: {    'b23: {    'b22: {    'b18: {    'b17: {    'b16: {    'b15: {    'b12: {    'b11: {    'b10: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        12 => break 'b12,
        15 => break 'b15,
        16 => break 'b16,
        17 => break 'b17,
        18 => break 'b18,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        36 => break 'b36,
        37 => break 'b37,
        38 => break 'b38,
        39 => break 'b39,
        41 => break 'b41,
        42 => break 'b42,
        43 => break 'b43,
        46 => break 'b46,
        47 => break 'b47,
        48 => break 'b48,
        49 => break 'b49,
        53 => break 'b53,
        54 => break 'b54,
        55 => break 'b55,
        58 => break 'b58,
        59 => break 'b59,
        60 => break 'b60,
        61 => break 'b61,
        62 => break 'b62,
        65 => break 'b65,
        66 => break 'b66,
        67 => break 'b67,
        70 => break 'b70,
        71 => break 'b71,
        72 => break 'b72,
        73 => break 'b73,
        77 => break 'b77,
        78 => break 'b78,
        79 => break 'b79,
        83 => break 'b83,
        84 => break 'b84,
        85 => break 'b85,
        86 => break 'b86,
        88 => break 'b88,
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
    break 'b6;
    }
    match ctx.init_call(3, SymbolId(6)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(5, Reg(1)) { return exit; }
    }
    match ctx.is_truthy(6, Reg(1)) {
        Ok(false) => { break 'b11; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.load_const(8, Reg(1), ConstId(6)) { return exit; }
    return ctx.return_at(9, Some(Reg(1)));
    }
    break 'b12;
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 12 }; }
    }
    match ctx.guard_builtin(12) {
        Ok(13) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(13, BuiltinUnary::TypeCheck(TypeMask(32)), Reg(2), Reg(0)) { return exit; }
    break 'b18;
    }
    match ctx.init_call(15, SymbolId(7)) {
        Ok(16) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(16, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(17, Reg(2)) { return exit; }
    }
    match ctx.is_truthy(18, Reg(2)) {
        Ok(false) => { break 'b23; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 20 }; }
    if let Err(exit) = ctx.load_const(20, Reg(2), ConstId(7)) { return exit; }
    return ctx.return_at(21, Some(Reg(2)));
    }
    break 'b24;
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 24 }; }
    }
    match ctx.guard_builtin(24) {
        Ok(25) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(25, BuiltinUnary::TypeCheck(TypeMask(64)), Reg(3), Reg(0)) { return exit; }
    break 'b30;
    }
    match ctx.init_call(27, SymbolId(8)) {
        Ok(28) => {}
        Ok(29) => { break 'b29; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(28, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(29, Reg(3)) { return exit; }
    }
    match ctx.is_truthy(30, Reg(3)) {
        Ok(false) => { break 'b42; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 32 }; }
    if let Err(exit) = ctx.load_const(32, Reg(3), ConstId(8)) { return exit; }
    match ctx.guard_builtin(33) {
        Ok(34) => {}
        Ok(36) => { break 'b36; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(34, BuiltinUnary::Count, Reg(4), Reg(0)) { return exit; }
    break 'b39;
    }
    match ctx.init_call(36, SymbolId(9)) {
        Ok(37) => {}
        Ok(38) => { break 'b38; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(37, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(38, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.concat(39, Reg(3), Reg(3), Reg(4)) { return exit; }
    return ctx.return_at(40, Some(Reg(3)));
    }
    break 'b43;
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 43 }; }
    }
    match ctx.guard_builtin(43) {
        Ok(44) => {}
        Ok(46) => { break 'b46; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(44, BuiltinUnary::TypeCheck(TypeMask(6)), Reg(4), Reg(0)) { return exit; }
    break 'b49;
    }
    match ctx.init_call(46, SymbolId(10)) {
        Ok(47) => {}
        Ok(48) => { break 'b48; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(47, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(48, Reg(4)) { return exit; }
    }
    match ctx.is_truthy(49, Reg(4)) {
        Ok(false) => { break 'b54; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Err(exit) = ctx.load_const(51, Reg(4), ConstId(9)) { return exit; }
    return ctx.return_at(52, Some(Reg(4)));
    }
    break 'b55;
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 55 }; }
    }
    match ctx.guard_builtin(55) {
        Ok(56) => {}
        Ok(58) => { break 'b58; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    match ctx.is_null(56, Reg(0)) {
        Ok(false) => { break 'b66; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    break 'b62;
    }
    match ctx.init_call(58, SymbolId(11)) {
        Ok(59) => {}
        Ok(60) => { break 'b60; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(59, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(60, Reg(5)) { return exit; }
    }
    match ctx.is_truthy(61, Reg(5)) {
        Ok(false) => { break 'b66; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.load_const(63, Reg(5), ConstId(10)) { return exit; }
    return ctx.return_at(64, Some(Reg(5)));
    }
    break 'b67;
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 67 }; }
    }
    match ctx.guard_builtin(67) {
        Ok(68) => {}
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(68, BuiltinUnary::TypeCheck(TypeMask(16)), Reg(6), Reg(0)) { return exit; }
    break 'b73;
    }
    match ctx.init_call(70, SymbolId(12)) {
        Ok(71) => {}
        Ok(72) => { break 'b72; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(71, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(72, Reg(6)) { return exit; }
    }
    match ctx.is_truthy(73, Reg(6)) {
        Ok(false) => { break 'b78; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 75 }; }
    if let Err(exit) = ctx.load_const(75, Reg(6), ConstId(11)) { return exit; }
    return ctx.return_at(76, Some(Reg(6)));
    }
    break 'b79;
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 79 }; }
    }
    if let Err(exit) = ctx.load_const(79, Reg(7), ConstId(12)) { return exit; }
    match ctx.guard_builtin(80) {
        Ok(81) => {}
        Ok(83) => { break 'b83; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(81, BuiltinUnary::GetClass, Reg(8), Reg(0)) { return exit; }
    break 'b86;
    }
    match ctx.init_call(83, SymbolId(13)) {
        Ok(84) => {}
        Ok(85) => { break 'b85; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(84, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(85, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.concat(86, Reg(7), Reg(7), Reg(8)) { return exit; }
    return ctx.return_at(87, Some(Reg(7)));
    }
    return ctx.return_at(88, None);
}

pub(crate) static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: App\kind (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r8: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(8), r0?)?); direct::set(&mut r1, value); }
    'b6: {
    break 'b6;
    }
    'b11: {
    if !(direct::truthy(r1.as_ref()?)) { break 'b11; }
    direct::clear(&mut r1);
    return Some(ctx.direct_const(f, ConstId(6))?);
    }
    direct::clear(&mut r1);
    if !ctx.direct_builtin(f, 12) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(32), r0?)?); direct::set(&mut r2, value); }
    'b18: {
    break 'b18;
    }
    'b23: {
    if !(direct::truthy(r2.as_ref()?)) { break 'b23; }
    direct::clear(&mut r2);
    return Some(ctx.direct_const(f, ConstId(7))?);
    }
    direct::clear(&mut r2);
    if !ctx.direct_builtin(f, 24) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(64), r0?)?); direct::set(&mut r3, value); }
    'b30: {
    break 'b30;
    }
    'b42: {
    if !(direct::truthy(r3.as_ref()?)) { break 'b42; }
    direct::clear(&mut r3);
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r3, value); }
    if !ctx.direct_builtin(f, 33) { return None; }
    { let value = direct::builtin(BuiltinUnary::Count, r0?)?; direct::set(&mut r4, value); }
    'b39: {
    break 'b39;
    }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    }
    direct::clear(&mut r3);
    if !ctx.direct_builtin(f, 43) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(6), r0?)?); direct::set(&mut r4, value); }
    'b49: {
    break 'b49;
    }
    'b54: {
    if !(direct::truthy(r4.as_ref()?)) { break 'b54; }
    direct::clear(&mut r4);
    return Some(ctx.direct_const(f, ConstId(9))?);
    }
    direct::clear(&mut r4);
    if !ctx.direct_builtin(f, 55) { return None; }
    'b66: {
    if !direct::is_null(r0?) { break 'b66; }
    'b62: {
    break 'b62;
    }
    direct::clear(&mut r5);
    return Some(ctx.direct_const(f, ConstId(10))?);
    }
    direct::clear(&mut r5);
    if !ctx.direct_builtin(f, 67) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(16), r0?)?); direct::set(&mut r6, value); }
    'b73: {
    break 'b73;
    }
    'b78: {
    if !(direct::truthy(r6.as_ref()?)) { break 'b78; }
    direct::clear(&mut r6);
    return Some(ctx.direct_const(f, ConstId(11))?);
    }
    direct::clear(&mut r6);
    { let value = ctx.direct_const(f, ConstId(12))?; direct::set(&mut r7, value); }
    if !ctx.direct_builtin(f, 80) { return None; }
    { let value = direct::builtin(BuiltinUnary::GetClass, r0?)?; direct::set(&mut r8, value); }
    'b86: {
    break 'b86;
    }
    { let value = direct::binary(BinaryOp::Concat, r7.as_ref()?, r8.as_ref()?)?; direct::set(&mut r7, value); }
    return Some(direct::take(&mut r7)?);
    return None;
}

// PHP: App\text
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f5::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(96, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b96: {    'b95: {    'b94: {    'b93: {    'b92: {    'b90: {    'b87: {    'b86: {    'b85: {    'b84: {    'b78: {    'b77: {    'b76: {    'b74: {    'b72: {    'b70: {    'b69: {    'b68: {    'b67: {    'b58: {    'b56: {    'b55: {    'b54: {    'b53: {    'b49: {    'b48: {    'b47: {    'b46: {    'b45: {    'b44: {    'b43: {    'b38: {    'b36: {    'b35: {    'b34: {    'b33: {    'b29: {    'b28: {    'b27: {    'b26: {    'b25: {    'b24: {    'b23: {    'b22: {    'b17: {    'b15: {    'b14: {    'b13: {    'b12: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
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
        15 => break 'b15,
        17 => break 'b17,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        26 => break 'b26,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        33 => break 'b33,
        34 => break 'b34,
        35 => break 'b35,
        36 => break 'b36,
        38 => break 'b38,
        43 => break 'b43,
        44 => break 'b44,
        45 => break 'b45,
        46 => break 'b46,
        47 => break 'b47,
        48 => break 'b48,
        49 => break 'b49,
        53 => break 'b53,
        54 => break 'b54,
        55 => break 'b55,
        56 => break 'b56,
        58 => break 'b58,
        67 => break 'b67,
        68 => break 'b68,
        69 => break 'b69,
        70 => break 'b70,
        72 => break 'b72,
        74 => break 'b74,
        76 => break 'b76,
        77 => break 'b77,
        78 => break 'b78,
        84 => break 'b84,
        85 => break 'b85,
        86 => break 'b86,
        87 => break 'b87,
        90 => break 'b90,
        92 => break 'b92,
        93 => break 'b93,
        94 => break 'b94,
        95 => break 'b95,
        96 => break 'b96,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(1, Reg(9), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(15), (Reg(9), 1), Reg(2), CallResult::Used) { return exit; }
    }
    break 'b7;
    }
    match ctx.init_call(4, SymbolId(14)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(5, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(6, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(2)) { return exit; }
    match ctx.guard_builtin(8) {
        Ok(9) => {}
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(9, Reg(9), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(10, Reg(10), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(11, SymbolId(17), (Reg(9), 2), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b17;
    }
    match ctx.init_call(13, SymbolId(16)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(14, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(15, ConstId(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(16, Reg(3)) { return exit; }
    }
    match ctx.is_truthy(17, Reg(3)) {
        Ok(false) => { break 'b28; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 19 }; }
    match ctx.guard_builtin(19) {
        Ok(20) => {}
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(20, Reg(9), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(21, SymbolId(19), (Reg(9), 1), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b26;
    }
    match ctx.init_call(23, SymbolId(18)) {
        Ok(24) => {}
        Ok(25) => { break 'b25; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(24, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(25, Reg(3)) { return exit; }
    }
    return ctx.return_at(26, Some(Reg(3)));
    }
    break 'b29;
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 29 }; }
    }
    match ctx.guard_builtin(29) {
        Ok(30) => {}
        Ok(34) => { break 'b34; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(30, Reg(9), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(31, Reg(10), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(32, SymbolId(21), (Reg(9), 2), Reg(4), CallResult::Used) { return exit; }
    }
    break 'b38;
    }
    match ctx.init_call(34, SymbolId(20)) {
        Ok(35) => {}
        Ok(36) => { break 'b36; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(35, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(36, ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared(37, Reg(4)) { return exit; }
    }
    match ctx.is_truthy(38, Reg(4)) {
        Ok(false) => { break 'b48; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 40 }; }
    match ctx.guard_builtin(40) {
        Ok(41) => {}
        Ok(43) => { break 'b43; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(41, BuiltinUnary::StrToLower, Reg(4), Reg(1)) { return exit; }
    break 'b46;
    }
    match ctx.init_call(43, SymbolId(22)) {
        Ok(44) => {}
        Ok(45) => { break 'b45; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(44, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(45, Reg(4)) { return exit; }
    }
    return ctx.return_at(46, Some(Reg(4)));
    }
    break 'b49;
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 49 }; }
    }
    match ctx.guard_builtin(49) {
        Ok(50) => {}
        Ok(54) => { break 'b54; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(50, Reg(9), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(51, Reg(10), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(52, SymbolId(24), (Reg(9), 2), Reg(5), CallResult::Used) { return exit; }
    }
    break 'b58;
    }
    match ctx.init_call(54, SymbolId(23)) {
        Ok(55) => {}
        Ok(56) => { break 'b56; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(55, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(56, ConstId(15)) { return exit; }
    if let Err(exit) = ctx.call_prepared(57, Reg(5)) { return exit; }
    }
    match ctx.is_truthy(58, Reg(5)) {
        Ok(false) => { break 'b94; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 60 }; }
    match ctx.guard_builtin(60) {
        Ok(61) => {}
        Ok(76) => { break 'b76; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(61, Reg(9), Reg(1)) { return exit; }
    if ctx.load_int(Reg(10), 0i64) { return CompiledExit::Destructors { ip: 63 }; }
    match ctx.guard_builtin(63) {
        Ok(64) => {}
        Ok(68) => { break 'b68; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(64, Reg(12), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(65, Reg(13), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(66, SymbolId(28), (Reg(12), 2), Reg(6), CallResult::Used) { return exit; }
    }
    break 'b72;
    }
    match ctx.init_call(68, SymbolId(27)) {
        Ok(69) => {}
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(69, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(70, ConstId(15)) { return exit; }
    if let Err(exit) = ctx.call_prepared(71, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(72, Reg(11), Reg(6)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(73, SymbolId(26), (Reg(9), 3), Reg(5), CallResult::Used) { return exit; }
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 75 }; }
    break 'b92;
    }
    match ctx.init_call(76, SymbolId(25)) {
        Ok(77) => {}
        Ok(78) => { break 'b78; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(77, Reg(1)) { return exit; }
    }
    if ctx.load_int(Reg(6), 0i64) { return CompiledExit::Destructors { ip: 79 }; }
    if let Err(exit) = ctx.send_value(79, Reg(6)) { return exit; }
    match ctx.guard_builtin(80) {
        Ok(81) => {}
        Ok(85) => { break 'b85; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(81, Reg(9), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(82, Reg(10), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(83, SymbolId(28), (Reg(9), 2), Reg(6), CallResult::Used) { return exit; }
    }
    break 'b90;
    }
    match ctx.init_call(85, SymbolId(27)) {
        Ok(86) => {}
        Ok(87) => { break 'b87; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(86, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(87, Reg(7), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.send_value(88, Reg(7)) { return exit; }
    if let Err(exit) = ctx.call_prepared(89, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(90, Reg(6)) { return exit; }
    if let Err(exit) = ctx.call_prepared(91, Reg(5)) { return exit; }
    }
    return ctx.return_at(92, Some(Reg(5)));
    }
    break 'b95;
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 95 }; }
    }
    return ctx.return_at(95, Some(Reg(1)));
    }
    return ctx.return_at(96, None);
}

pub(crate) static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: App\text (direct form)
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut r10: Option<Value> = None;
    let mut r11: Option<Value> = None;
    let mut r12: Option<Value> = None;
    let mut r13: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::copy(r0?); direct::set(&mut r9, value); }
    { let value = ctx.direct_native(f, SymbolId(15), &[r9.take()])?; direct::set(&mut r2, value); }
    'b7: {
    break 'b7;
    }
    { let value = direct::take(&mut r2)?; direct::set(&mut r1, value); }
    if !ctx.direct_builtin(f, 8) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r9, value); }
    { let value = ctx.direct_const(f, ConstId(13))?; direct::set(&mut r10, value); }
    { let value = ctx.direct_native(f, SymbolId(17), &[r9.take(), r10.take()])?; direct::set(&mut r3, value); }
    'b17: {
    break 'b17;
    }
    'b28: {
    if !(direct::truthy(r3.as_ref()?)) { break 'b28; }
    direct::clear(&mut r3);
    if !ctx.direct_builtin(f, 19) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r9, value); }
    { let value = ctx.direct_native(f, SymbolId(19), &[r9.take()])?; direct::set(&mut r3, value); }
    'b26: {
    break 'b26;
    }
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r3);
    if !ctx.direct_builtin(f, 29) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r9, value); }
    { let value = ctx.direct_const(f, ConstId(14))?; direct::set(&mut r10, value); }
    { let value = ctx.direct_native(f, SymbolId(21), &[r9.take(), r10.take()])?; direct::set(&mut r4, value); }
    'b38: {
    break 'b38;
    }
    'b48: {
    if !(direct::truthy(r4.as_ref()?)) { break 'b48; }
    direct::clear(&mut r4);
    if !ctx.direct_builtin(f, 40) { return None; }
    { let value = direct::builtin(BuiltinUnary::StrToLower, r1.as_ref()?)?; direct::set(&mut r4, value); }
    'b46: {
    break 'b46;
    }
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r4);
    if !ctx.direct_builtin(f, 49) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r9, value); }
    { let value = ctx.direct_const(f, ConstId(15))?; direct::set(&mut r10, value); }
    { let value = ctx.direct_native(f, SymbolId(24), &[r9.take(), r10.take()])?; direct::set(&mut r5, value); }
    'b58: {
    break 'b58;
    }
    'b94: {
    if !(direct::truthy(r5.as_ref()?)) { break 'b94; }
    direct::clear(&mut r5);
    if !ctx.direct_builtin(f, 60) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r9, value); }
    { let value = Value::Int(0i64); direct::set(&mut r10, value); }
    if !ctx.direct_builtin(f, 63) { return None; }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r12, value); }
    { let value = ctx.direct_const(f, ConstId(15))?; direct::set(&mut r13, value); }
    { let value = ctx.direct_native(f, SymbolId(28), &[r12.take(), r13.take()])?; direct::set(&mut r6, value); }
    'b72: {
    break 'b72;
    }
    { let value = direct::copy(r6.as_ref()?); direct::set(&mut r11, value); }
    { let value = ctx.direct_native(f, SymbolId(26), &[r9.take(), r10.take(), r11.take()])?; direct::set(&mut r5, value); }
    direct::clear(&mut r6);
    'b92: {
    break 'b92;
    }
    { let mut value = direct::take(&mut r5)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    direct::clear(&mut r5);
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: App\pick
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f6::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(42, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b42: {    'b41: {    'b36: {    'b30: {    'b29: {    'b28: {    'b24: {    'b21: {    'b20: {    'b19: {    'b15: {    'b14: {    'b13: {    'b8: {    'b6: {    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        24 => break 'b24,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        36 => break 'b36,
        41 => break 'b41,
        42 => break 'b42,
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
    break 'b8;
    }
    match ctx.init_call(4, SymbolId(29)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(5, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(6, Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_prepared(7, Reg(2)) { return exit; }
    }
    match ctx.is_truthy(8, Reg(2)) {
        Ok(false) => { break 'b14; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.move_reg(10, Reg(2), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(11, Reg(3), (Reg(0), Reg(2)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(12, Some(Reg(3)));
    }
    break 'b15;
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 15 }; }
    }
    match ctx.guard_builtin(15) {
        Ok(16) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.in_literal_array(16, Reg(5), Reg(1), ConstId(16), true) { return exit; }
    if let Err(exit) = ctx.move_reg(17, Reg(4), Reg(5)) { return exit; }
    break 'b24;
    }
    match ctx.init_call(19, SymbolId(30)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(20, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(21, ConstId(17)) { return exit; }
    if let Err(exit) = ctx.send_const(22, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(23, Reg(4)) { return exit; }
    }
    match ctx.is_truthy(24, Reg(4)) {
        Ok(false) => { break 'b29; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(4), ConstId(19)) { return exit; }
    return ctx.return_at(27, Some(Reg(4)));
    }
    break 'b30;
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 30 }; }
    }
    if let Err(exit) = ctx.load_const(30, Reg(5), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(31, Reg(6), (Reg(0), Reg(5)), PathId(1), FetchMode::Isset) { return exit; }
    match ctx.is_null(32, Reg(6)) {
        Ok(true) => { break 'b36; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 34 }; }
    if let Err(exit) = ctx.load_const(34, Reg(5), ConstId(20)) { return exit; }
    return ctx.return_at(35, Some(Reg(5)));
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 37 }; }
    if let Err(exit) = ctx.load_const(37, Reg(6), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(38, Reg(7), (Reg(0), Reg(6)), PathId(2), FetchMode::Quiet) { return exit; }
    match ctx.is_null(39, Reg(7)) {
        Ok(false) => { break 'b41; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(40, Reg(7), ConstId(21)) { return exit; }
    }
    return ctx.return_at(41, Some(Reg(7)));
    }
    return ctx.return_at(42, None);
}

pub(crate) static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: App\pick (direct form)
#[inline]
pub fn fast_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F6.give_up(); return None; }
    let value = fast_u0_f6_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = Value::Bool(direct::key_exists(r1?, r0?)?); direct::set(&mut r3, value); }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r2, value); }
    'b8: {
    break 'b8;
    }
    'b14: {
    if !(direct::truthy(r2.as_ref()?)) { break 'b14; }
    direct::clear(&mut r2);
    { let value = direct::copy(r1?); direct::set(&mut r2, value); }
    { let value = direct::index(r0?, r2.as_ref()?, FetchMode::Read)?; direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    }
    direct::clear(&mut r2);
    if !ctx.direct_builtin(f, 15) { return None; }
    { let value = Value::Bool(ctx.direct_in_literal(f, ConstId(16), r1?, true)?); direct::set(&mut r5, value); }
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r4, value); }
    'b24: {
    break 'b24;
    }
    'b29: {
    if !(direct::truthy(r4.as_ref()?)) { break 'b29; }
    direct::clear(&mut r4);
    return Some(ctx.direct_const(f, ConstId(19))?);
    }
    direct::clear(&mut r4);
    { let value = ctx.direct_const(f, ConstId(20))?; direct::set(&mut r5, value); }
    { let value = direct::index(r0?, r5.as_ref()?, FetchMode::Isset)?; direct::set(&mut r6, value); }
    'b36: {
    if direct::is_null(r6.as_ref()?) { break 'b36; }
    direct::clear(&mut r6);
    return Some(ctx.direct_const(f, ConstId(20))?);
    }
    direct::clear(&mut r6);
    { let value = ctx.direct_const(f, ConstId(14))?; direct::set(&mut r6, value); }
    { let value = direct::index(r0?, r6.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r7, value); }
    'b41: {
    if !direct::is_null(r7.as_ref()?) { break 'b41; }
    { let value = ctx.direct_const(f, ConstId(21))?; direct::set(&mut r7, value); }
    }
    return Some(direct::take(&mut r7)?);
    return None;
}

// PHP: App\element
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f7::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_index_at(0, Reg(3), (Reg(0), Reg(1)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(1, Some(Reg(3)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: App\element (direct form)
#[inline]
pub fn fast_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F7.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F7.give_up(); return None; }
    let value = fast_u0_f7_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F7.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f7_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r3: Option<Value> = None;
    { let value = direct::index(r0?, r1?, FetchMode::Read)?; direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: App\limit
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f8::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_constant(0, Reg(0), SymbolId(31)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F8: Restarts = Restarts::new();

// PHP: App\limit (direct form)
#[inline]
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
    { let value = ctx.direct_constant(f, SymbolId(31))?; direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: App\later
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f9::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_constant(0, Reg(0), SymbolId(32)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F9: Restarts = Restarts::new();

// PHP: App\later (direct form)
#[inline]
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
    { let value = ctx.direct_constant(f, SymbolId(32))?; direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: App\total
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f10::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: App\total (direct form)
#[inline]
pub fn fast_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F10.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F10.give_up(); return None; }
    let value = fast_u0_f10_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F10.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f10_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut it5 = Iter::new();
    { let value = Value::Int(0i64); direct::set(&mut r3, value); }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r1, value); }
    { let value = direct::copy(r0?); direct::set(&mut r4, value); }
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
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f11::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(11, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F11: Restarts = Restarts::new();

// PHP: App\find (direct form)
#[inline]
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut it5 = Iter::new();
    { let value = direct::copy(r0?); direct::set(&mut r4, value); }
    direct::iter_start(&mut it5, r4.as_ref()?)?;
    'b7: {
    'l2: loop {
    if !direct::iter_next_keyed(&mut it5, &mut r3, &mut r2)? { break 'b7; }
    'b6: {
    if !direct::holds(BinaryOp::Identical, r2.as_ref()?, r1?)? { break 'b6; }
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
    if !G && resume == 0 && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f12::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    match ctx.init_call(0, SymbolId(33)) {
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

pub(crate) static RESTARTS_U0_F12: Restarts = Restarts::new();

// PHP: App\head (direct form)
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
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0?));
    if RESTARTS_U0_F16.off() { return None; }
    { let g = ctx.direct_named(f, (SymbolId(33), 0), (1, phera_aot_u0_f16::<false>))?; let value = fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(s0_0.as_ref()?))?; direct::clear(&mut s0_0); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\headOf
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f13::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    match ctx.init_call(0, SymbolId(33)) {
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

pub(crate) static RESTARTS_U0_F13: Restarts = Restarts::new();

// PHP: App\headOf (direct form)
#[inline]
pub fn fast_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F13.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F13.give_up(); return None; }
    let value = fast_u0_f13_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F13.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f13_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(ctx.direct_prop(f, PathId(0), r0?)?);
    if RESTARTS_U0_F16.off() { return None; }
    { let g = ctx.direct_named(f, (SymbolId(33), 0), (1, phera_aot_u0_f16::<false>))?; let value = fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(s0_0.as_ref()?))?; direct::clear(&mut s0_0); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\within
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let l2 = ctx.direct_lend(Reg(2));
        let value = fast_u0_f14::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get(), l2.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend(Reg(2), l2);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F14: Restarts = Restarts::new();

// PHP: App\within (direct form)
#[inline]
pub fn fast_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F14.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F14.give_up(); return None; }
    let value = fast_u0_f14_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F14.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f14_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<&Value> = a2;
    if let Some(value) = r2 { if !ctx.direct_param_ref(f, 2, value) { return None; } }
    'b4: {
    if !direct::holds(BinaryOp::Less, r0?, r1?)? { break 'b4; }
    { let mut value = Value::Bool(false); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    'b8: {
    if !direct::holds(BinaryOp::Greater, r0?, r2?)? { break 'b8; }
    { let mut value = Value::Bool(false); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Bool(true); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shaped::area
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f15::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(0, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.return_at(0, None);
}

pub(crate) static RESTARTS_U0_F15: Restarts = Restarts::new();

// PHP: Shaped::area (direct form)
#[inline]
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
    if !G && resume == 0 && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f16::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b7: {    'b6: {    'b0: {
    match resume {
        0 => break 'b0,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.builtin_unary(0, BuiltinUnary::TypeCheck(TypeMask(64)), Reg(1), Reg(0)) { return exit; }
    match ctx.is_truthy(1, Reg(1)) {
        Ok(false) => { break 'b7; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.fetch_index_at(3, Reg(3), (Reg(0), Reg(2)), PathId(0), FetchMode::Quiet) { return exit; }
    match ctx.is_null(4, Reg(3)) {
        Ok(false) => { break 'b6; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(3)) { return CompiledExit::Destructors { ip: 6 }; }
    }
    return ctx.return_at(6, Some(Reg(3)));
    }
    return ctx.return_at(7, Some(Reg(0)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F16: Restarts = Restarts::new();

// PHP: first_a8 (direct form)
#[inline]
pub fn fast_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F16.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F16.give_up(); return None; }
    let value = fast_u0_f16_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F16.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f16_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    'b7: {
    if !(direct::type_check(TypeMask(64), r0?)?) { break 'b7; }
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    { let value = direct::index(r0?, r2.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r3, value); }
    'b6: {
    if !direct::is_null(r3.as_ref()?) { break 'b6; }
    { let value = Value::Null; direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    }
    return Some(direct::copy(r0?));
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(24)) { return exit; }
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(25)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(26)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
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
    if !G && resume == 0 && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f22::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F22: Restarts = Restarts::new();

// PHP: Base::area (direct form)
#[inline]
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
    if !G && resume == 0 && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f23::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    'c1: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(1, Reg(0), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(11), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F23: Restarts = Restarts::new();

// PHP: Base::firstOf (direct form)
#[inline]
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
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    if RESTARTS_U0_F12.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>)?; let value = fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r1.as_ref()?))?; direct::clear(&mut r1); direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::format
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f24::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b0: {
    match resume {
        0 => break 'b0,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_class_name(0, Reg(1), SymbolId(35)) { return exit; }
    if let Err(exit) = ctx.fetch_class_constant(1, Reg(2), Reg(1), NameId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(2), Reg(2), Reg(0)) { return exit; }
    return ctx.return_at(5, Some(Reg(2)));
    }
    return ctx.return_at(6, None);
}

pub(crate) static RESTARTS_U0_F24: Restarts = Restarts::new();

// PHP: Base::format (direct form)
#[inline]
pub fn fast_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F24.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F24.give_up(); return None; }
    let value = fast_u0_f24_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F24.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f24_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_class_name(f, SymbolId(35), (this, called))?; direct::set(&mut r1, value); }
    { let value = ctx.direct_class_constant_of(f, r1.as_ref()?, NameId(19), (this, called))?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(27))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r0?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::make
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f25::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(1, Reg(1), SymbolId(35)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F25: Restarts = Restarts::new();

// PHP: Base::make (direct form)
#[inline]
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
    { let value = ctx.direct_const(f, ConstId(28))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(35), (this, called))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::create
pub fn phera_aot_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f26::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G && !RESTARTS_U0_F25.off() {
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
    match ctx.init_static_call(0, (SymbolId(35), SymbolId(36)), ClassBinding::Forward) {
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

pub(crate) static RESTARTS_U0_F26: Restarts = Restarts::new();

// PHP: Base::create (direct form)
#[inline]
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
    if RESTARTS_U0_F25.off() { return None; }
    { let (g, how, gc) = ctx.direct_late_static(f, 0, (0, phera_aot_u0_f25::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f25::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::registered
pub fn phera_aot_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f27::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_path(0, Reg(3), PathId(0), FetchMode::Quiet) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
    match ctx.is_null(2, Reg(3)) {
        Ok(false) => { break 'b4; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 4 }; }
    }
    return ctx.return_at(4, Some(Reg(3)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F27: Restarts = Restarts::new();

// PHP: Base::registered (direct form)
#[inline]
pub fn fast_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F27.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F27.give_up(); return None; }
    let value = fast_u0_f27_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F27.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f27_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_static_prop(f, PathId(0), (this, called), &[r0?], true)?; direct::set(&mut r3, value); }
    direct::clear(&mut r1);
    'b4: {
    if !direct::is_null(r3.as_ref()?) { break 'b4; }
    { let value = Value::Int(0i64); direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: Base::known
pub fn phera_aot_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f28::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_bool(Reg(1), false) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.fetch_path(1, Reg(4), PathId(0), FetchMode::Isset) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 3 }; }
    match ctx.is_null(3, Reg(4)) {
        Ok(true) => { break 'b5; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(1), true) { return CompiledExit::Destructors { ip: 5 }; }
    }
    return ctx.return_at(5, Some(Reg(1)));
    }
    return ctx.return_at(6, None);
}

pub(crate) static RESTARTS_U0_F28: Restarts = Restarts::new();

// PHP: Base::known (direct form)
#[inline]
pub fn fast_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F28.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F28.give_up(); return None; }
    let value = fast_u0_f28_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F28.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f28_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = Value::Bool(false); direct::set(&mut r1, value); }
    { let value = ctx.direct_static_prop(f, PathId(0), (this, called), &[r0?], true)?; direct::set(&mut r4, value); }
    direct::clear(&mut r2);
    'b5: {
    if direct::is_null(r4.as_ref()?) { break 'b5; }
    { let value = Value::Bool(true); direct::set(&mut r1, value); }
    }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::strict
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f29::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_path(0, Reg(3), PathId(0), FetchMode::Read) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.return_at(2, Some(Reg(3)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F29: Restarts = Restarts::new();

// PHP: Base::strict (direct form)
#[inline]
pub fn fast_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F29.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F29.give_up(); return None; }
    let value = fast_u0_f29_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F29.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f29_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_static_prop(f, PathId(0), (this, called), &[r0?], false)?; direct::set(&mut r3, value); }
    direct::clear(&mut r1);
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: Base::instance
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f30::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    match ctx.new_object(3, SymbolId(38)) {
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

pub(crate) static RESTARTS_U0_F30: Restarts = Restarts::new();

// PHP: Base::instance (direct form)
#[inline]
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
    if direct::is_null(r1.as_ref()?) { return None; }
    'b7: {
    break 'b7;
    }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::name
pub fn phera_aot_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f31::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(11, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b11: {    'b0: {
    match resume {
        0 => break 'b0,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_named_class_constant(0, Reg(0), SymbolId(38), NameId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(3, Reg(1), SymbolId(35)) { return exit; }
    if let Err(exit) = ctx.fetch_class_constant(4, Reg(2), Reg(1), NameId(19)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(0), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(1), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(8, Reg(1), SymbolId(37)) { return exit; }
    if let Err(exit) = ctx.concat(9, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(10, Some(Reg(0)));
    }
    return ctx.return_at(11, None);
}

pub(crate) static RESTARTS_U0_F31: Restarts = Restarts::new();

// PHP: Base::name (direct form)
#[inline]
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
    { let value = ctx.direct_class_constant(f, (SymbolId(38), NameId(19)), (this, called))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(29))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(35), (this, called))?; direct::set(&mut r1, value); }
    { let value = ctx.direct_class_constant_of(f, r1.as_ref()?, NameId(19), (this, called))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(29))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(37), (this, called))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::has
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f32::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_bool(Reg(1), false) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.fetch_path(1, Reg(4), PathId(0), FetchMode::Isset) { return exit; }
    }
    match ctx.is_null(2, Reg(4)) {
        Ok(true) => { break 'b4; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(1), true) { return CompiledExit::Destructors { ip: 4 }; }
    }
    return ctx.return_at(4, Some(Reg(1)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F32: Restarts = Restarts::new();

// PHP: Base::has (direct form)
#[inline]
pub fn fast_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F32.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F32.give_up(); return None; }
    let value = fast_u0_f32_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F32.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f32_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = Value::Bool(false); direct::set(&mut r1, value); }
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r0?], true)?; direct::set(&mut r4, value); }
    'b4: {
    if direct::is_null(r4.as_ref()?) { break 'b4; }
    { let value = Value::Bool(true); direct::set(&mut r1, value); }
    }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::read
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f33::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(30)) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(3)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F33: Restarts = Restarts::new();

// PHP: Base::read (direct form)
#[inline]
pub fn fast_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F33.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F33.give_up(); return None; }
    let value = fast_u0_f33_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F33.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f33_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r0?], true)?; direct::set(&mut r3, value); }
    'b3: {
    if !direct::is_null(r3.as_ref()?) { break 'b3; }
    { let value = ctx.direct_const(f, ConstId(30))?; direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: Base::whoami
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f34::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F34: Restarts = Restarts::new();

// PHP: Base::whoami (direct form)
#[inline]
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
    if !G && resume == 0 && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f35::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.instance_of(1, Reg(2), Reg(1), SymbolId(37)) { return exit; }
    return ctx.return_at(2, Some(Reg(2)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F35: Restarts = Restarts::new();

// PHP: Base::same (direct form)
#[inline]
pub fn fast_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F35.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F35.give_up(); return None; }
    let value = fast_u0_f35_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F35.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f35_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(r0?); direct::set(&mut r1, value); }
    { let value = Value::Bool(ctx.direct_instance_of(f, SymbolId(37), (this, called), r1.as_ref()?)?); direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Base::shaped
pub fn phera_aot_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F36.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f36::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.instance_of_branch(0, (Reg(0), SymbolId(39)), Target(3), false) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(31)) { return exit; }
    return ctx.return_at(2, Some(Reg(1)));
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(32)) { return exit; }
    return ctx.return_at(4, Some(Reg(2)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F36: Restarts = Restarts::new();

// PHP: Base::shaped (direct form)
#[inline]
pub fn fast_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F36.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F36.give_up(); return None; }
    let value = fast_u0_f36_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F36.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f36_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    'b3: {
    if !ctx.direct_instance_of(f, SymbolId(39), (this, called), r0?)? { break 'b3; }
    { let mut value = ctx.direct_const(f, ConstId(31))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(32))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(33)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Child::rawFormat
pub fn phera_aot_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F38.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f38::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 0, (1, phera_aot_u0_f24::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(1), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.init_static_call(0, (SymbolId(40), SymbolId(41)), ClassBinding::Forward) {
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

pub(crate) static RESTARTS_U0_F38: Restarts = Restarts::new();

// PHP: Child::rawFormat (direct form)
#[inline]
pub fn fast_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F38.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F38.give_up(); return None; }
    let value = fast_u0_f38_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F38.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f38_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0?));
    if RESTARTS_U0_F24.off() { return None; }
    { let (g, how, gc) = ctx.direct_static(f, 0, (1, phera_aot_u0_f24::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f24::<G>(ctx, g, this, gc, depth + 1, Some(s0_0.as_ref()?))?; direct::clear(&mut s0_0); direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Child::parentName
pub fn phera_aot_u0_f39<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F39.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f39::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_named_class_constant(0, Reg(0), SymbolId(38), NameId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(3, Reg(1), SymbolId(35)) { return exit; }
    if let Err(exit) = ctx.fetch_class_constant(4, Reg(2), Reg(1), NameId(19)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(6, Some(Reg(0)));
    }
    return ctx.return_at(7, None);
}

pub(crate) static RESTARTS_U0_F39: Restarts = Restarts::new();

// PHP: Child::parentName (direct form)
#[inline]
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
    { let value = ctx.direct_class_constant(f, (SymbolId(38), NameId(19)), (this, called))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(34))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(35), (this, called))?; direct::set(&mut r1, value); }
    { let value = ctx.direct_class_constant_of(f, r1.as_ref()?, NameId(19), (this, called))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Child::kind
pub fn phera_aot_u0_f40<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F40.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f40::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_path(0, Reg(1), PathId(0), FetchMode::Read) { return exit; }
    }
    'c1: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(1, Reg(0), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(3), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F40: Restarts = Restarts::new();

// PHP: Child::kind (direct form)
#[inline]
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
    let mut r1: Option<Value> = None;
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    if RESTARTS_U0_F4.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r1.as_ref()?))?; direct::clear(&mut r1); direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Stamp::rawFormat
pub fn phera_aot_u0_f41<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F41.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f41::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    match ctx.init_static_call(0, (SymbolId(40), SymbolId(41)), ClassBinding::Forward) {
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

pub(crate) static RESTARTS_U0_F41: Restarts = Restarts::new();

// PHP: Stamp::rawFormat (direct form)
#[inline]
pub fn fast_u0_f41<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F41.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F41.give_up(); return None; }
    let value = fast_u0_f41_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F41.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f41_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0?));
    { let value = ctx.direct_parent_native(f, (SymbolId(40), SymbolId(41)), this, &[s0_0.take()])?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Stamp::format
pub fn phera_aot_u0_f42<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F42.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f42::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.fetch_this(1, Reg(2)) { return exit; }
    if !G && !RESTARTS_U0_F41.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f41::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f41::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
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

pub(crate) static RESTARTS_U0_F42: Restarts = Restarts::new();

// PHP: Stamp::format (direct form)
#[inline]
pub fn fast_u0_f42<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F42.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F42.give_up(); return None; }
    let value = fast_u0_f42_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F42.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f42_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(35))?; direct::set(&mut r1, value); }
    { let value = direct::copy(this?); direct::set(&mut r2, value); }
    'b7: {
    if RESTARTS_U0_F41.off() { return None; }
    { let receiver = r2.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f41::<false>)?; let value = fast_u0_f41::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r0?))?; direct::set(&mut r3, value); }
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
    match ctx.init_static_call(0, (SymbolId(40), SymbolId(43)), ClassBinding::Forward) {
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(36)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f45<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(32)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Magic::__get
pub fn phera_aot_u0_f46<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b12: {    'b11: {    'b9: {    'b8: {    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        12 => break 'b12,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(1), Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(7, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_path(8, Reg(3), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(9, Reg(3)) {
        Ok(false) => { break 'b11; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(3)) { return CompiledExit::Destructors { ip: 11 }; }
    }
    return ctx.return_at(11, Some(Reg(3)));
    }
    return ctx.return_at(12, None);
}

// PHP: Magic::__isset
pub fn phera_aot_u0_f47<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b13: {    'b12: {    'b10: {    'b8: {    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        8 => break 'b8,
        10 => break 'b10,
        12 => break 'b12,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(1), Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(7, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if ctx.load_bool(Reg(1), false) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.fetch_path(9, Reg(4), PathId(0), FetchMode::Isset) { return exit; }
    }
    match ctx.is_null(10, Reg(4)) {
        Ok(true) => { break 'b12; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(1), true) { return CompiledExit::Destructors { ip: 12 }; }
    }
    return ctx.return_at(12, Some(Reg(1)));
    }
    return ctx.return_at(13, None);
}

// PHP: Magic::x
pub fn phera_aot_u0_f48<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F48.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f48::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F48: Restarts = Restarts::new();

// PHP: Magic::x (direct form)
#[inline]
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
    if !G && resume == 0 && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f49::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_bool(Reg(0), false) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(2), Reg(0)), PathId(0), FetchMode::Isset, true) { return exit; }
    }
    match ctx.is_null(2, Reg(2)) {
        Ok(true) => { break 'b4; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(0), true) { return CompiledExit::Destructors { ip: 4 }; }
    }
    return ctx.return_at(4, Some(Reg(0)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F49: Restarts = Restarts::new();

// PHP: Magic::hasX (direct form)
#[inline]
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
    let mut r2: Option<Value> = None;
    { let value = Value::Bool(false); direct::set(&mut r0, value); }
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    'b4: {
    if direct::is_null(r2.as_ref()?) { break 'b4; }
    { let value = Value::Bool(true); direct::set(&mut r0, value); }
    }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Magic::plain
pub fn phera_aot_u0_f50<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F50.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f50::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F50: Restarts = Restarts::new();

// PHP: Magic::plain (direct form)
#[inline]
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(41)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Hooked::$full::get
pub fn phera_aot_u0_f52<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F52.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f52::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.interpret_at(4);
}

pub(crate) static RESTARTS_U0_F52: Restarts = Restarts::new();

// PHP: Hooked::$full::get (direct form)
#[inline]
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
    { let value = ctx.direct_const(f, ConstId(42))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Hooked::full
pub fn phera_aot_u0_f53<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F53.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f53::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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

pub(crate) static RESTARTS_U0_F53: Restarts = Restarts::new();

// PHP: Hooked::full (direct form)
#[inline]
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
    if !G && resume == 0 && !RESTARTS_U0_F54.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f54::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(2, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_named_class_constant(0, Reg(0), SymbolId(44), NameId(30)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F54: Restarts = Restarts::new();

// PHP: late_value (direct form)
#[inline]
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
    { let value = ctx.direct_class_constant(f, (SymbolId(44), NameId(30)), (this, called))?; direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: report
pub fn phera_aot_u0_f55<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b16: {    'b14: {    'b13: {    'b0: {
    match resume {
        0 => break 'b0,
        13 => break 'b13,
        14 => break 'b14,
        16 => break 'b16,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(4), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(5), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(4), Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(5), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(4), Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(7, Reg(5), ConstId(45)) { return exit; }
    if let Err(exit) = ctx.concat(8, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.concat(9, Reg(4), Reg(4), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(10, Reg(5), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.concat(11, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.echo(12, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(13, phera_bytecode::RegisterSet { first: Reg(4), others: 1 }) { return exit; }
    }
    if ctx.load_bool(Reg(4), true) { return CompiledExit::Destructors { ip: 15 }; }
    return ctx.return_at(15, Some(Reg(4)));
    }
    return ctx.return_at(16, None);
}

// PHP: run
pub fn phera_aot_u0_f56<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f56::<G>(ctx, resume); }
    let mut state = resume;
    'dispatch: loop {
    'b730: {    'b728: {    'b727: {    'b725: {    'b722: {    'b721: {    'b720: {    'b719: {    'b717: {    'b714: {    'b711: {    'b708: {    'b706: {    'b703: {    'b702: {    'b699: {    'b696: {    'b695: {    'b692: {    'b689: {    'b688: {    'b684: {    'b681: {    'b680: {    'b674: {    'b673: {    'b669: {    'b666: {    'b665: {    'b663: {    'b660: {    'b659: {    'b657: {    'b654: {    'b653: {    'b651: {    'b648: {    'b647: {    'b645: {    'b643: {    'b642: {    'b641: {    'b640: {    'b638: {    'b635: {    'b634: {    'b633: {    'b632: {    'b630: {    'b627: {    'b624: {    'b621: {    'b619: {    'b616: {    'b615: {    'b613: {    'b610: {    'b609: {    'b606: {    'b605: {    'b604: {    'b603: {    'b601: {    'b598: {    'b597: {    'b594: {    'b592: {    'b591: {    'b589: {    'b587: {    'b584: {    'b583: {    'b582: {    'b581: {    'b580: {    'b579: {    'b578: {    'b576: {    'b573: {    'b572: {    'b571: {    'b570: {    'b568: {    'b565: {    'b564: {    'b561: {    'b560: {    'b559: {    'b558: {    'b556: {    'b553: {    'b552: {    'b551: {    'b550: {    'b548: {    'b547: {    'b545: {    'b542: {    'b541: {    'b540: {    'b539: {    'b537: {    'b534: {    'b533: {    'b532: {    'b531: {    'b530: {    'b527: {    'b524: {    'b523: {    'b522: {    'b521: {    'b520: {    'b517: {    'b515: {    'b514: {    'b513: {    'b512: {    'b511: {    'b509: {    'b506: {    'b505: {    'b503: {    'b500: {    'b499: {    'b496: {    'b495: {    'b494: {    'b493: {    'b491: {    'b488: {    'b487: {    'b484: {    'b481: {    'b480: {    'b477: {    'b474: {    'b473: {    'b472: {    'b471: {    'b469: {    'b466: {    'b465: {    'b463: {    'b462: {    'b461: {    'b459: {    'b456: {    'b455: {    'b454: {    'b453: {    'b452: {    'b450: {    'b447: {    'b446: {    'b443: {    'b442: {    'b441: {    'b440: {    'b439: {    'b438: {    'b436: {    'b435: {    'b432: {    'b431: {    'b430: {    'b429: {    'b428: {    'b426: {    'b425: {    'b422: {    'b421: {    'b420: {    'b419: {    'b418: {    'b416: {    'b413: {    'b412: {    'b411: {    'b410: {    'b408: {    'b405: {    'b404: {    'b403: {    'b402: {    'b400: {    'b397: {    'b396: {    'b395: {    'b394: {    'b392: {    'b389: {    'b388: {    'b387: {    'b386: {    'b385: {    'b382: {    'b379: {    'b378: {    'b377: {    'b376: {    'b375: {    'b372: {    'b369: {    'b368: {    'b367: {    'b366: {    'b365: {    'b362: {    'b359: {    'b358: {    'b355: {    'b354: {    'b353: {    'b352: {    'b351: {    'b350: {    'b348: {    'b347: {    'b344: {    'b343: {    'b342: {    'b341: {    'b340: {    'b339: {    'b337: {    'b334: {    'b333: {    'b332: {    'b331: {    'b329: {    'b326: {    'b325: {    'b324: {    'b323: {    'b321: {    'b318: {    'b316: {    'b313: {    'b312: {    'b311: {    'b310: {    'b309: {    'b308: {    'b306: {    'b303: {    'b301: {    'b300: {    'b299: {    'b297: {    'b294: {    'b293: {    'b290: {    'b289: {    'b288: {    'b287: {    'b285: {    'b284: {    'b281: {    'b280: {    'b279: {    'b278: {    'b276: {    'b273: {    'b272: {    'b271: {    'b270: {    'b268: {    'b267: {    'b266: {    'b265: {    'b263: {    'b260: {    'b259: {    'b258: {    'b256: {    'b253: {    'b252: {    'b251: {    'b249: {    'b246: {    'b245: {    'b244: {    'b242: {    'b239: {    'b238: {    'b237: {    'b235: {    'b232: {    'b231: {    'b230: {    'b229: {    'b227: {    'b224: {    'b223: {    'b222: {    'b221: {    'b220: {    'b217: {    'b214: {    'b213: {    'b212: {    'b211: {    'b210: {    'b207: {    'b206: {    'b204: {    'b203: {    'b201: {    'b198: {    'b197: {    'b194: {    'b191: {    'b190: {    'b188: {    'b187: {    'b184: {    'b181: {    'b180: {    'b178: {    'b177: {    'b174: {    'b171: {    'b170: {    'b168: {    'b165: {    'b164: {    'b161: {    'b159: {    'b158: {    'b156: {    'b153: {    'b152: {    'b148: {    'b145: {    'b144: {    'b141: {    'b138: {    'b137: {    'b134: {    'b131: {    'b130: {    'b128: {    'b125: {    'b124: {    'b120: {    'b117: {    'b116: {    'b112: {    'b109: {    'b108: {    'b104: {    'b101: {    'b100: {    'b97: {    'b95: {    'b94: {    'b92: {    'b89: {    'b88: {    'b83: {    'b80: {    'b79: {    'b76: {    'b73: {    'b72: {    'b69: {    'b66: {    'b65: {    'b62: {    'b59: {    'b58: {    'b55: {    'b53: {    'b51: {    'b49: {    'b46: {    'b45: {    'b43: {    'b41: {    'b40: {    'b25: {    'b22: {    'b21: {    'b18: {    'b15: {    'b14: {    'b12: {    'b8: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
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
        40 => break 'b40,
        41 => break 'b41,
        43 => break 'b43,
        45 => break 'b45,
        46 => break 'b46,
        49 => break 'b49,
        51 => break 'b51,
        53 => break 'b53,
        55 => break 'b55,
        58 => break 'b58,
        59 => break 'b59,
        62 => break 'b62,
        65 => break 'b65,
        66 => break 'b66,
        69 => break 'b69,
        72 => break 'b72,
        73 => break 'b73,
        76 => break 'b76,
        79 => break 'b79,
        80 => break 'b80,
        83 => break 'b83,
        88 => break 'b88,
        89 => break 'b89,
        92 => break 'b92,
        94 => break 'b94,
        95 => break 'b95,
        97 => break 'b97,
        100 => break 'b100,
        101 => break 'b101,
        104 => break 'b104,
        108 => break 'b108,
        109 => break 'b109,
        112 => break 'b112,
        116 => break 'b116,
        117 => break 'b117,
        120 => break 'b120,
        124 => break 'b124,
        125 => break 'b125,
        128 => break 'b128,
        130 => break 'b130,
        131 => break 'b131,
        134 => break 'b134,
        137 => break 'b137,
        138 => break 'b138,
        141 => break 'b141,
        144 => break 'b144,
        145 => break 'b145,
        148 => break 'b148,
        152 => break 'b152,
        153 => break 'b153,
        156 => break 'b156,
        158 => break 'b158,
        159 => break 'b159,
        161 => break 'b161,
        164 => break 'b164,
        165 => break 'b165,
        168 => break 'b168,
        170 => break 'b170,
        171 => break 'b171,
        174 => break 'b174,
        177 => break 'b177,
        178 => break 'b178,
        180 => break 'b180,
        181 => break 'b181,
        184 => break 'b184,
        187 => break 'b187,
        188 => break 'b188,
        190 => break 'b190,
        191 => break 'b191,
        194 => break 'b194,
        197 => break 'b197,
        198 => break 'b198,
        201 => break 'b201,
        203 => break 'b203,
        204 => break 'b204,
        206 => break 'b206,
        207 => break 'b207,
        210 => break 'b210,
        211 => break 'b211,
        212 => break 'b212,
        213 => break 'b213,
        214 => break 'b214,
        217 => break 'b217,
        220 => break 'b220,
        221 => break 'b221,
        222 => break 'b222,
        223 => break 'b223,
        224 => break 'b224,
        227 => break 'b227,
        229 => break 'b229,
        230 => break 'b230,
        231 => break 'b231,
        232 => break 'b232,
        235 => break 'b235,
        237 => break 'b237,
        238 => break 'b238,
        239 => break 'b239,
        242 => break 'b242,
        244 => break 'b244,
        245 => break 'b245,
        246 => break 'b246,
        249 => break 'b249,
        251 => break 'b251,
        252 => break 'b252,
        253 => break 'b253,
        256 => break 'b256,
        258 => break 'b258,
        259 => break 'b259,
        260 => break 'b260,
        263 => break 'b263,
        265 => break 'b265,
        266 => break 'b266,
        267 => break 'b267,
        268 => break 'b268,
        270 => break 'b270,
        271 => break 'b271,
        272 => break 'b272,
        273 => break 'b273,
        276 => break 'b276,
        278 => break 'b278,
        279 => break 'b279,
        280 => break 'b280,
        281 => break 'b281,
        284 => break 'b284,
        285 => break 'b285,
        287 => break 'b287,
        288 => break 'b288,
        289 => break 'b289,
        290 => break 'b290,
        293 => break 'b293,
        294 => break 'b294,
        297 => break 'b297,
        299 => break 'b299,
        300 => break 'b300,
        301 => break 'b301,
        303 => break 'b303,
        306 => break 'b306,
        308 => break 'b308,
        309 => break 'b309,
        310 => break 'b310,
        311 => break 'b311,
        312 => break 'b312,
        313 => break 'b313,
        316 => break 'b316,
        318 => break 'b318,
        321 => break 'b321,
        323 => break 'b323,
        324 => break 'b324,
        325 => break 'b325,
        326 => break 'b326,
        329 => break 'b329,
        331 => break 'b331,
        332 => break 'b332,
        333 => break 'b333,
        334 => break 'b334,
        337 => break 'b337,
        339 => break 'b339,
        340 => break 'b340,
        341 => break 'b341,
        342 => break 'b342,
        343 => break 'b343,
        344 => break 'b344,
        347 => break 'b347,
        348 => break 'b348,
        350 => break 'b350,
        351 => break 'b351,
        352 => break 'b352,
        353 => break 'b353,
        354 => break 'b354,
        355 => break 'b355,
        358 => break 'b358,
        359 => break 'b359,
        362 => break 'b362,
        365 => break 'b365,
        366 => break 'b366,
        367 => break 'b367,
        368 => break 'b368,
        369 => break 'b369,
        372 => break 'b372,
        375 => break 'b375,
        376 => break 'b376,
        377 => break 'b377,
        378 => break 'b378,
        379 => break 'b379,
        382 => break 'b382,
        385 => break 'b385,
        386 => break 'b386,
        387 => break 'b387,
        388 => break 'b388,
        389 => break 'b389,
        392 => break 'b392,
        394 => break 'b394,
        395 => break 'b395,
        396 => break 'b396,
        397 => break 'b397,
        400 => break 'b400,
        402 => break 'b402,
        403 => break 'b403,
        404 => break 'b404,
        405 => break 'b405,
        408 => break 'b408,
        410 => break 'b410,
        411 => break 'b411,
        412 => break 'b412,
        413 => break 'b413,
        416 => break 'b416,
        418 => break 'b418,
        419 => break 'b419,
        420 => break 'b420,
        421 => break 'b421,
        422 => break 'b422,
        425 => break 'b425,
        426 => break 'b426,
        428 => break 'b428,
        429 => break 'b429,
        430 => break 'b430,
        431 => break 'b431,
        432 => break 'b432,
        435 => break 'b435,
        436 => break 'b436,
        438 => break 'b438,
        439 => break 'b439,
        440 => break 'b440,
        441 => break 'b441,
        442 => break 'b442,
        443 => break 'b443,
        446 => break 'b446,
        447 => break 'b447,
        450 => break 'b450,
        452 => break 'b452,
        453 => break 'b453,
        454 => break 'b454,
        455 => break 'b455,
        456 => break 'b456,
        459 => break 'b459,
        461 => break 'b461,
        462 => break 'b462,
        463 => break 'b463,
        465 => break 'b465,
        466 => break 'b466,
        469 => break 'b469,
        471 => break 'b471,
        472 => break 'b472,
        473 => break 'b473,
        474 => break 'b474,
        477 => break 'b477,
        480 => break 'b480,
        481 => break 'b481,
        484 => break 'b484,
        487 => break 'b487,
        488 => break 'b488,
        491 => break 'b491,
        493 => break 'b493,
        494 => break 'b494,
        495 => break 'b495,
        496 => break 'b496,
        499 => break 'b499,
        500 => break 'b500,
        503 => break 'b503,
        505 => break 'b505,
        506 => break 'b506,
        509 => break 'b509,
        511 => break 'b511,
        512 => break 'b512,
        513 => break 'b513,
        514 => break 'b514,
        515 => break 'b515,
        517 => break 'b517,
        520 => break 'b520,
        521 => break 'b521,
        522 => break 'b522,
        523 => break 'b523,
        524 => break 'b524,
        527 => break 'b527,
        530 => break 'b530,
        531 => break 'b531,
        532 => break 'b532,
        533 => break 'b533,
        534 => break 'b534,
        537 => break 'b537,
        539 => break 'b539,
        540 => break 'b540,
        541 => break 'b541,
        542 => break 'b542,
        545 => break 'b545,
        547 => break 'b547,
        548 => break 'b548,
        550 => break 'b550,
        551 => break 'b551,
        552 => break 'b552,
        553 => break 'b553,
        556 => break 'b556,
        558 => break 'b558,
        559 => break 'b559,
        560 => break 'b560,
        561 => break 'b561,
        564 => break 'b564,
        565 => break 'b565,
        568 => break 'b568,
        570 => break 'b570,
        571 => break 'b571,
        572 => break 'b572,
        573 => break 'b573,
        576 => break 'b576,
        578 => break 'b578,
        579 => break 'b579,
        580 => break 'b580,
        581 => break 'b581,
        582 => break 'b582,
        583 => break 'b583,
        584 => break 'b584,
        587 => break 'b587,
        589 => break 'b589,
        591 => break 'b591,
        592 => break 'b592,
        594 => break 'b594,
        597 => break 'b597,
        598 => break 'b598,
        601 => break 'b601,
        603 => break 'b603,
        604 => break 'b604,
        605 => break 'b605,
        606 => break 'b606,
        609 => break 'b609,
        610 => break 'b610,
        613 => break 'b613,
        615 => break 'b615,
        616 => break 'b616,
        619 => break 'b619,
        621 => break 'b621,
        624 => break 'b624,
        627 => break 'b627,
        630 => break 'b630,
        632 => break 'b632,
        633 => break 'b633,
        634 => break 'b634,
        635 => break 'b635,
        638 => break 'b638,
        640 => break 'b640,
        641 => break 'b641,
        642 => break 'b642,
        643 => break 'b643,
        645 => break 'b645,
        647 => break 'b647,
        648 => break 'b648,
        651 => break 'b651,
        653 => break 'b653,
        654 => break 'b654,
        657 => break 'b657,
        659 => break 'b659,
        660 => break 'b660,
        663 => break 'b663,
        665 => break 'b665,
        666 => break 'b666,
        669 => break 'b669,
        673 => break 'b673,
        674 => break 'b674,
        680 => break 'b680,
        681 => break 'b681,
        684 => break 'b684,
        688 => break 'b688,
        689 => break 'b689,
        692 => break 'b692,
        695 => break 'b695,
        696 => break 'b696,
        699 => break 'b699,
        702 => break 'b702,
        703 => break 'b703,
        706 => break 'b706,
        708 => break 'b708,
        711 => break 'b711,
        714 => break 'b714,
        717 => break 'b717,
        719 => break 'b719,
        720 => break 'b720,
        721 => break 'b721,
        722 => break 'b722,
        725 => break 'b725,
        727 => break 'b727,
        728 => break 'b728,
        730 => break 'b730,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    match ctx.init_call(0, SymbolId(45)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(46)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(2, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 4 }; }
    match ctx.init_call(4, SymbolId(46)) {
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
    break 'b589;
    }
    if let Err(exit) = ctx.load_const(12, Reg(30), ConstId(47)) { return exit; }
    'c13: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(13, Reg(11), value) { return exit; }
            break 'c13;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(13, FunctionId(2), (Reg(30), 1), (false, Reg(11)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(14, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.load_const(16, Reg(11), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(17, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(30), ConstId(47)) { return exit; }
    'c20: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(20, Reg(11), value) { return exit; }
            break 'c20;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(20, FunctionId(1), (Reg(30), 1), (false, Reg(11)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(21, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 23 }; }
    if let Err(exit) = ctx.load_const(23, Reg(11), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(24, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.new_array(26, Reg(11), 7) { return exit; }
    if ctx.load_int(Reg(12), 1i64) { return CompiledExit::Destructors { ip: 28 }; }
    if let Err(exit) = ctx.array_push(28, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.load_const(29, Reg(12), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.array_push(30, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.load_const(31, Reg(12), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.array_push(32, Reg(11), Reg(12)) { return exit; }
    if ctx.load_bool(Reg(12), true) { return CompiledExit::Destructors { ip: 34 }; }
    if let Err(exit) = ctx.array_push(34, Reg(11), Reg(12)) { return exit; }
    if ctx.load_null(Reg(12)) { return CompiledExit::Destructors { ip: 36 }; }
    if let Err(exit) = ctx.array_push(36, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.load_const(37, Reg(12), ConstId(51)) { return exit; }
    if let Err(exit) = ctx.array_push(38, Reg(11), Reg(12)) { return exit; }
    match ctx.new_object(39, SymbolId(49)) {
        Ok(40) => {}
        Ok(41) => { break 'b41; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(40, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(41, Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.iter_start(42, IterId(13), Reg(11)) { return exit; }
    }
    match ctx.iter_next(43, IterId(13), Reg(1), Target(51)) {
        Ok(44) => {}
        Ok(51) => { break 'b51; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c44: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(44, Reg(14), value) { return exit; }
            break 'c44;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(44, FunctionId(3), (Reg(1), 1), (true, Reg(14)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(45, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 47 }; }
    if let Err(exit) = ctx.load_const(47, Reg(14), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(48, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 50 }; }
    if let Some(exit) = ctx.check_yield(43) { return exit; } state = 43; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(51, IterId(13)) { return exit; }
    if let Err(exit) = ctx.clear_set(52, phera_bytecode::RegisterSet { first: Reg(11), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(53, Reg(14), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(54, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 56 }; }
    if let Err(exit) = ctx.load_const(56, Reg(30), ConstId(52)) { return exit; }
    'c57: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(57, Reg(14), value) { return exit; }
            break 'c57;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(57, FunctionId(4), (Reg(30), 1), (false, Reg(14)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(58, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 60 }; }
    if let Err(exit) = ctx.load_const(60, Reg(14), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(61, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.load_const(63, Reg(30), ConstId(53)) { return exit; }
    'c64: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(64, Reg(14), value) { return exit; }
            break 'c64;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(64, FunctionId(4), (Reg(30), 1), (false, Reg(14)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(65, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 67 }; }
    if let Err(exit) = ctx.load_const(67, Reg(14), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(68, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 70 }; }
    if let Err(exit) = ctx.load_const(70, Reg(30), ConstId(54)) { return exit; }
    'c71: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(71, Reg(14), value) { return exit; }
            break 'c71;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(71, FunctionId(4), (Reg(30), 1), (false, Reg(14)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(72, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 74 }; }
    if let Err(exit) = ctx.load_const(74, Reg(14), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(75, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 77 }; }
    if let Err(exit) = ctx.load_const(77, Reg(30), ConstId(32)) { return exit; }
    'c78: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(78, Reg(14), value) { return exit; }
            break 'c78;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(78, FunctionId(4), (Reg(30), 1), (false, Reg(14)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(79, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 81 }; }
    if let Err(exit) = ctx.load_const(81, Reg(14), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(82, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 84 }; }
    if let Err(exit) = ctx.assign_const(84, Reg(2), ConstId(55)) { return exit; }
    if let Err(exit) = ctx.move_reg(85, Reg(30), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(86, Reg(31), ConstId(49)) { return exit; }
    'c87: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(87, Reg(15), value) { return exit; }
            break 'c87;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(87, FunctionId(5), (Reg(30), 2), (false, Reg(15)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(88, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 90 }; }
    if let Err(exit) = ctx.load_const(90, Reg(15), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(91, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 93 }; }
    match ctx.init_call(93, SymbolId(52)) {
        Ok(94) => {}
        Ok(95) => { break 'b95; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.move_reg(94, Reg(30), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(95, Reg(31), ConstId(56)) { return exit; }
    'c96: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(96, Reg(15), value) { return exit; }
            break 'c96;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(96, FunctionId(5), (Reg(30), 2), (false, Reg(15)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(97, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(98, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(99, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(100, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 102 }; }
    if let Err(exit) = ctx.load_const(102, Reg(15), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(103, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 105 }; }
    if let Err(exit) = ctx.move_reg(105, Reg(30), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(106, Reg(31), ConstId(57)) { return exit; }
    'c107: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(107, Reg(15), value) { return exit; }
            break 'c107;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(107, FunctionId(5), (Reg(30), 2), (false, Reg(15)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(108, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 110 }; }
    if let Err(exit) = ctx.load_const(110, Reg(15), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(111, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 113 }; }
    if let Err(exit) = ctx.move_reg(113, Reg(30), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(114, Reg(31), ConstId(58)) { return exit; }
    'c115: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(115, Reg(15), value) { return exit; }
            break 'c115;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(115, FunctionId(5), (Reg(30), 2), (false, Reg(15)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(116, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 118 }; }
    if let Err(exit) = ctx.load_const(118, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(119, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 121 }; }
    if let Err(exit) = ctx.move_reg(121, Reg(30), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(122, Reg(31), ConstId(49)) { return exit; }
    'c123: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(123, Reg(15), value) { return exit; }
            break 'c123;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(123, FunctionId(6), (Reg(30), 2), (false, Reg(15)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(124, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 126 }; }
    if let Err(exit) = ctx.load_const(126, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(127, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 129 }; }
    'c129: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 0, phera_aot_u0_f8::<false>) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(129, Reg(15), value) { return exit; }
            break 'c129;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(129, FunctionId(7), (Reg(30), 0), (false, Reg(15)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(130, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 132 }; }
    if let Err(exit) = ctx.load_const(132, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(133, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 135 }; }
    if let Err(exit) = ctx.load_const(135, Reg(30), ConstId(59)) { return exit; }
    'c136: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(136, Reg(15), value) { return exit; }
            break 'c136;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(136, FunctionId(9), (Reg(30), 1), (false, Reg(15)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(137, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 139 }; }
    if let Err(exit) = ctx.load_const(139, Reg(15), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(140, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 142 }; }
    if let Err(exit) = ctx.load_const(142, Reg(30), ConstId(60)) { return exit; }
    'c143: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(143, Reg(15), value) { return exit; }
            break 'c143;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(143, FunctionId(9), (Reg(30), 1), (false, Reg(15)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(144, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 146 }; }
    if let Err(exit) = ctx.load_const(146, Reg(15), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(147, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 149 }; }
    if let Err(exit) = ctx.load_const(149, Reg(30), ConstId(61)) { return exit; }
    if ctx.load_int(Reg(31), 2i64) { return CompiledExit::Destructors { ip: 151 }; }
    'c151: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(151, Reg(15), value) { return exit; }
            break 'c151;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(151, FunctionId(10), (Reg(30), 2), (false, Reg(15)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(152, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 154 }; }
    if let Err(exit) = ctx.load_const(154, Reg(15), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(155, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 157 }; }
    match ctx.init_call(157, SymbolId(52)) {
        Ok(158) => {}
        Ok(159) => { break 'b159; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(158, Reg(30), ConstId(62)) { return exit; }
    }
    if ctx.load_int(Reg(31), 5i64) { return CompiledExit::Destructors { ip: 160 }; }
    'c160: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(160, Reg(15), value) { return exit; }
            break 'c160;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(160, FunctionId(10), (Reg(30), 2), (false, Reg(15)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(161, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(162, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(163, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(164, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 166 }; }
    if let Err(exit) = ctx.load_const(166, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(167, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 169 }; }
    match ctx.init_call(169, SymbolId(52)) {
        Ok(170) => {}
        Ok(171) => { break 'b171; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(30), 5i64) { return CompiledExit::Destructors { ip: 171 }; }
    }
    if ctx.load_int(Reg(31), 1i64) { return CompiledExit::Destructors { ip: 172 }; }
    if ctx.load_int(Reg(32), 9i64) { return CompiledExit::Destructors { ip: 173 }; }
    'c173: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(32)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            ctx.direct_consume(Reg(32));
            if let Err(exit) = ctx.direct_result(173, Reg(15), value) { return exit; }
            break 'c173;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(173, FunctionId(13), (Reg(30), 3), (false, Reg(15)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(174, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(175, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(176, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(177, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 179 }; }
    match ctx.init_call(179, SymbolId(52)) {
        Ok(180) => {}
        Ok(181) => { break 'b181; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(30), 0i64) { return CompiledExit::Destructors { ip: 181 }; }
    }
    if ctx.load_int(Reg(31), 1i64) { return CompiledExit::Destructors { ip: 182 }; }
    if ctx.load_int(Reg(32), 9i64) { return CompiledExit::Destructors { ip: 183 }; }
    'c183: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(32)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            ctx.direct_consume(Reg(32));
            if let Err(exit) = ctx.direct_result(183, Reg(15), value) { return exit; }
            break 'c183;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(183, FunctionId(13), (Reg(30), 3), (false, Reg(15)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(184, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(185, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(186, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(187, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 189 }; }
    match ctx.init_call(189, SymbolId(52)) {
        Ok(190) => {}
        Ok(191) => { break 'b191; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(30), 10i64) { return CompiledExit::Destructors { ip: 191 }; }
    }
    if ctx.load_int(Reg(31), 1i64) { return CompiledExit::Destructors { ip: 192 }; }
    if ctx.load_int(Reg(32), 9i64) { return CompiledExit::Destructors { ip: 193 }; }
    'c193: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(32)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            ctx.direct_consume(Reg(32));
            if let Err(exit) = ctx.direct_result(193, Reg(15), value) { return exit; }
            break 'c193;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(193, FunctionId(13), (Reg(30), 3), (false, Reg(15)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(194, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(195, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(196, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(197, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 199 }; }
    if let Err(exit) = ctx.load_const(199, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(200, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 202 }; }
    match ctx.new_object(202, SymbolId(38)) {
        Ok(203) => {}
        Ok(204) => { break 'b204; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(203, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(204, Reg(3), Reg(15)) { return exit; }
    match ctx.new_object(205, SymbolId(49)) {
        Ok(206) => {}
        Ok(207) => { break 'b207; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(206, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(207, Reg(4), Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(208, Reg(17), ConstId(63)) { return exit; }
    match ctx.call_method_at(209, MethodSiteId(0), Reg(17)) {
        Ok(210) => {}
        Ok(213) => { break 'b213; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(210, Reg(3), NameId(42)) {
        Ok(211) => {}
        Ok(212) => { break 'b212; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(211, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(212, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(213, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 215 }; }
    if let Err(exit) = ctx.load_const(215, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(216, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 218 }; }
    if let Err(exit) = ctx.load_const(218, Reg(17), ConstId(58)) { return exit; }
    match ctx.call_method_at(219, MethodSiteId(1), Reg(17)) {
        Ok(220) => {}
        Ok(223) => { break 'b223; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(220, Reg(4), NameId(24)) {
        Ok(221) => {}
        Ok(222) => { break 'b222; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(221, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(222, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(223, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 225 }; }
    if let Err(exit) = ctx.load_const(225, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(226, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 228 }; }
    if !G && !RESTARTS_U0_F39.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f39::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f39::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(228, Reg(17), value) { return exit; }
            break 'b231;
        }
    }
    match ctx.call_method_known(228, MethodSiteId(2), Reg(17), phera_aot_u0_f39::<G>) {
        Ok(229) => {}
        Ok(231) => { break 'b231; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(229, Reg(4), NameId(43)) {
        Ok(230) => {}
        Ok(231) => { break 'b231; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(230, Reg(17), phera_aot_u0_f39::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(231, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 233 }; }
    if let Err(exit) = ctx.load_const(233, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(234, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 236 }; }
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 236, (0, phera_aot_u0_f25::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f25::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(236, Reg(17), value) { return exit; }
            break 'b238;
        }
    }
    match ctx.init_static_call(236, (SymbolId(38), SymbolId(36)), ClassBinding::Explicit) {
        Ok(237) => {}
        Ok(238) => { break 'b238; }
        Ok(239) => { break 'b239; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(237, Reg(17), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(238, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 240 }; }
    if let Err(exit) = ctx.load_const(240, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(241, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 243 }; }
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 243, (0, phera_aot_u0_f25::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f25::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(243, Reg(17), value) { return exit; }
            break 'b245;
        }
    }
    match ctx.init_static_call(243, (SymbolId(49), SymbolId(36)), ClassBinding::Explicit) {
        Ok(244) => {}
        Ok(245) => { break 'b245; }
        Ok(246) => { break 'b246; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(244, Reg(17), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(245, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 247 }; }
    if let Err(exit) = ctx.load_const(247, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(248, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 250 }; }
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 250, (0, phera_aot_u0_f26::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f26::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(250, Reg(17), value) { return exit; }
            break 'b252;
        }
    }
    match ctx.init_static_call(250, (SymbolId(38), SymbolId(58)), ClassBinding::Explicit) {
        Ok(251) => {}
        Ok(252) => { break 'b252; }
        Ok(253) => { break 'b253; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(251, Reg(17), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(252, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 254 }; }
    if let Err(exit) = ctx.load_const(254, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(255, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 257 }; }
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 257, (0, phera_aot_u0_f26::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f26::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(257, Reg(17), value) { return exit; }
            break 'b259;
        }
    }
    match ctx.init_static_call(257, (SymbolId(49), SymbolId(58)), ClassBinding::Explicit) {
        Ok(258) => {}
        Ok(259) => { break 'b259; }
        Ok(260) => { break 'b260; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(258, Reg(17), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(259, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 261 }; }
    if let Err(exit) = ctx.load_const(261, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(262, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 264 }; }
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 264, (1, phera_aot_u0_f27::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(49)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f27::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(264, Reg(17), value) { return exit; }
            break 'b267;
        }
    }
    match ctx.init_static_call(264, (SymbolId(38), SymbolId(59)), ClassBinding::Explicit) {
        Ok(265) => {}
        Ok(266) => { break 'b266; }
        Ok(267) => { break 'b267; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(265, ConstId(49)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(266, Reg(17), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(267, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 269 }; }
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 269, (1, phera_aot_u0_f27::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(20)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f27::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(269, Reg(17), value) { return exit; }
            break 'b272;
        }
    }
    match ctx.init_static_call(269, (SymbolId(38), SymbolId(59)), ClassBinding::Explicit) {
        Ok(270) => {}
        Ok(271) => { break 'b271; }
        Ok(272) => { break 'b272; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(270, ConstId(20)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(271, Reg(17), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(272, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 274 }; }
    if let Err(exit) = ctx.load_const(274, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(275, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 277 }; }
    match ctx.init_call(277, SymbolId(52)) {
        Ok(278) => {}
        Ok(279) => { break 'b279; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 278, (1, phera_aot_u0_f28::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(64)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f28::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(278, Reg(17), value) { return exit; }
            break 'b281;
        }
    }
    match ctx.init_static_call(278, (SymbolId(38), SymbolId(60)), ClassBinding::Explicit) {
        Ok(279) => {}
        Ok(280) => { break 'b280; }
        Ok(281) => { break 'b281; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(279, ConstId(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(280, Reg(17), phera_aot_u0_f28::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(281, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(282, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(283, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(284, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 286 }; }
    match ctx.init_call(286, SymbolId(52)) {
        Ok(287) => {}
        Ok(288) => { break 'b288; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 287, (1, phera_aot_u0_f28::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(65)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f28::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(287, Reg(17), value) { return exit; }
            break 'b290;
        }
    }
    match ctx.init_static_call(287, (SymbolId(38), SymbolId(60)), ClassBinding::Explicit) {
        Ok(288) => {}
        Ok(289) => { break 'b289; }
        Ok(290) => { break 'b290; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(288, ConstId(65)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(289, Reg(17), phera_aot_u0_f28::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(290, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(291, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(292, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(293, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 295 }; }
    if let Err(exit) = ctx.load_const(295, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(296, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 298 }; }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 298, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(298, Reg(17), value) { return exit; }
            break 'b300;
        }
    }
    match ctx.init_static_call(298, (SymbolId(38), SymbolId(61)), ClassBinding::Explicit) {
        Ok(299) => {}
        Ok(300) => { break 'b300; }
        Ok(301) => { break 'b301; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(299, Reg(17), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(300, BuiltinUnary::GetClass, Reg(18), Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 302 }; }
    if let Err(exit) = ctx.echo(302, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 304 }; }
    if let Err(exit) = ctx.load_const(304, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(305, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 307 }; }
    match ctx.init_call(307, SymbolId(52)) {
        Ok(308) => {}
        Ok(309) => { break 'b309; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 308, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(308, Reg(17), value) { return exit; }
            break 'b310;
        }
    }
    match ctx.init_static_call(308, (SymbolId(38), SymbolId(61)), ClassBinding::Explicit) {
        Ok(309) => {}
        Ok(310) => { break 'b310; }
        Ok(311) => { break 'b311; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(309, Reg(17), phera_aot_u0_f30::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 310, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(310, Reg(18), value) { return exit; }
            break 'b312;
        }
    }
    match ctx.init_static_call(310, (SymbolId(38), SymbolId(61)), ClassBinding::Explicit) {
        Ok(311) => {}
        Ok(312) => { break 'b312; }
        Ok(313) => { break 'b313; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(311, Reg(18), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.identical(312, Reg(17), (Reg(17), Reg(18)), false) { return exit; }
    }
    if let Err(exit) = ctx.send_value(313, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(314, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(315, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 317 }; }
    if let Err(exit) = ctx.echo(317, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 319 }; }
    if let Err(exit) = ctx.load_const(319, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(320, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 322 }; }
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f31::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f31::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(322, Reg(17), value) { return exit; }
            break 'b325;
        }
    }
    match ctx.call_method_known(322, MethodSiteId(3), Reg(17), phera_aot_u0_f31::<G>) {
        Ok(323) => {}
        Ok(325) => { break 'b325; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(323, Reg(3), NameId(44)) {
        Ok(324) => {}
        Ok(325) => { break 'b325; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(324, Reg(17), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(325, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 327 }; }
    if let Err(exit) = ctx.load_const(327, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(328, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 330 }; }
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 0, phera_aot_u0_f31::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f31::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(330, Reg(17), value) { return exit; }
            break 'b333;
        }
    }
    match ctx.call_method_known(330, MethodSiteId(4), Reg(17), phera_aot_u0_f31::<G>) {
        Ok(331) => {}
        Ok(333) => { break 'b333; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(331, Reg(4), NameId(44)) {
        Ok(332) => {}
        Ok(333) => { break 'b333; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(332, Reg(17), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(333, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 335 }; }
    if let Err(exit) = ctx.load_const(335, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(336, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 338 }; }
    match ctx.init_call(338, SymbolId(52)) {
        Ok(339) => {}
        Ok(340) => { break 'b340; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(339, Reg(17), ConstId(66)) { return exit; }
    }
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 1, phera_aot_u0_f32::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(17)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f32::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(340, Reg(17), value) { return exit; }
            break 'b344;
        }
    }
    match ctx.call_method_known(340, MethodSiteId(5), Reg(17), phera_aot_u0_f32::<G>) {
        Ok(341) => {}
        Ok(344) => { break 'b344; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(341, Reg(3), NameId(45)) {
        Ok(342) => {}
        Ok(343) => { break 'b343; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(342, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(343, Reg(17), phera_aot_u0_f32::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(344, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(345, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(346, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(347, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 349 }; }
    match ctx.init_call(349, SymbolId(52)) {
        Ok(350) => {}
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(350, Reg(17), ConstId(56)) { return exit; }
    }
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), &receiver, 1, phera_aot_u0_f32::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(17)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f32::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(351, Reg(17), value) { return exit; }
            break 'b355;
        }
    }
    match ctx.call_method_known(351, MethodSiteId(6), Reg(17), phera_aot_u0_f32::<G>) {
        Ok(352) => {}
        Ok(355) => { break 'b355; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(352, Reg(3), NameId(45)) {
        Ok(353) => {}
        Ok(354) => { break 'b354; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(353, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(354, Reg(17), phera_aot_u0_f32::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(355, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(356, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(357, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(358, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 360 }; }
    if let Err(exit) = ctx.load_const(360, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(361, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 363 }; }
    if let Err(exit) = ctx.load_const(363, Reg(17), ConstId(66)) { return exit; }
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(7), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(17)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(364, Reg(17), value) { return exit; }
            break 'b368;
        }
    }
    match ctx.call_method_known(364, MethodSiteId(7), Reg(17), phera_aot_u0_f33::<G>) {
        Ok(365) => {}
        Ok(368) => { break 'b368; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(365, Reg(3), NameId(46)) {
        Ok(366) => {}
        Ok(367) => { break 'b367; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(366, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(367, Reg(17), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(368, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 370 }; }
    if let Err(exit) = ctx.load_const(370, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(371, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 373 }; }
    if let Err(exit) = ctx.load_const(373, Reg(17), ConstId(56)) { return exit; }
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(17)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(374, Reg(17), value) { return exit; }
            break 'b378;
        }
    }
    match ctx.call_method_known(374, MethodSiteId(8), Reg(17), phera_aot_u0_f33::<G>) {
        Ok(375) => {}
        Ok(378) => { break 'b378; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(375, Reg(3), NameId(46)) {
        Ok(376) => {}
        Ok(377) => { break 'b377; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(376, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(377, Reg(17), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(378, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 380 }; }
    if let Err(exit) = ctx.load_const(380, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(381, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 383 }; }
    if let Err(exit) = ctx.load_const(383, Reg(17), ConstId(65)) { return exit; }
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(17)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(384, Reg(17), value) { return exit; }
            break 'b388;
        }
    }
    match ctx.call_method_known(384, MethodSiteId(9), Reg(17), phera_aot_u0_f33::<G>) {
        Ok(385) => {}
        Ok(388) => { break 'b388; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(385, Reg(3), NameId(46)) {
        Ok(386) => {}
        Ok(387) => { break 'b387; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(386, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(387, Reg(17), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(388, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 390 }; }
    if let Err(exit) = ctx.load_const(390, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(391, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 393 }; }
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(10), &receiver, 0, phera_aot_u0_f34::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f34::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(393, Reg(17), value) { return exit; }
            break 'b396;
        }
    }
    match ctx.call_method_known(393, MethodSiteId(10), Reg(17), phera_aot_u0_f34::<G>) {
        Ok(394) => {}
        Ok(396) => { break 'b396; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(394, Reg(3), NameId(47)) {
        Ok(395) => {}
        Ok(396) => { break 'b396; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(395, Reg(17), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(396, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 398 }; }
    if let Err(exit) = ctx.load_const(398, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(399, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 401 }; }
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(11), &receiver, 0, phera_aot_u0_f34::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f34::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(401, Reg(17), value) { return exit; }
            break 'b404;
        }
    }
    match ctx.call_method_known(401, MethodSiteId(11), Reg(17), phera_aot_u0_f34::<G>) {
        Ok(402) => {}
        Ok(404) => { break 'b404; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(402, Reg(4), NameId(47)) {
        Ok(403) => {}
        Ok(404) => { break 'b404; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(403, Reg(17), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(404, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 406 }; }
    if let Err(exit) = ctx.load_const(406, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(407, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 409 }; }
    if !G && !RESTARTS_U0_F40.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(12), &receiver, 0, phera_aot_u0_f40::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f40::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(409, Reg(17), value) { return exit; }
            break 'b412;
        }
    }
    match ctx.call_method_known(409, MethodSiteId(12), Reg(17), phera_aot_u0_f40::<G>) {
        Ok(410) => {}
        Ok(412) => { break 'b412; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(410, Reg(4), NameId(48)) {
        Ok(411) => {}
        Ok(412) => { break 'b412; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(411, Reg(17), phera_aot_u0_f40::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(412, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 414 }; }
    if let Err(exit) = ctx.load_const(414, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(415, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 417 }; }
    match ctx.init_call(417, SymbolId(52)) {
        Ok(418) => {}
        Ok(419) => { break 'b419; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(13), &receiver, 1, phera_aot_u0_f35::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f35::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(418, Reg(17), value) { return exit; }
            break 'b422;
        }
    }
    match ctx.call_method_known(418, MethodSiteId(13), Reg(17), phera_aot_u0_f35::<G>) {
        Ok(419) => {}
        Ok(422) => { break 'b422; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(419, Reg(3), NameId(49)) {
        Ok(420) => {}
        Ok(421) => { break 'b421; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(420, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(421, Reg(17), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(422, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(423, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(424, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(425, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 427 }; }
    match ctx.init_call(427, SymbolId(52)) {
        Ok(428) => {}
        Ok(429) => { break 'b429; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(14), &receiver, 1, phera_aot_u0_f35::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f35::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(428, Reg(17), value) { return exit; }
            break 'b432;
        }
    }
    match ctx.call_method_known(428, MethodSiteId(14), Reg(17), phera_aot_u0_f35::<G>) {
        Ok(429) => {}
        Ok(432) => { break 'b432; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(429, Reg(4), NameId(49)) {
        Ok(430) => {}
        Ok(431) => { break 'b431; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(430, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(431, Reg(17), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(432, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(433, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(434, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(435, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 437 }; }
    match ctx.init_call(437, SymbolId(52)) {
        Ok(438) => {}
        Ok(439) => { break 'b439; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(438, Reg(17), ConstId(13)) { return exit; }
    }
    if !G && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(15), &receiver, 1, phera_aot_u0_f35::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(17)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f35::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(439, Reg(17), value) { return exit; }
            break 'b443;
        }
    }
    match ctx.call_method_known(439, MethodSiteId(15), Reg(17), phera_aot_u0_f35::<G>) {
        Ok(440) => {}
        Ok(443) => { break 'b443; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(440, Reg(3), NameId(49)) {
        Ok(441) => {}
        Ok(442) => { break 'b442; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(441, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(442, Reg(17), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(443, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(444, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(445, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(446, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 448 }; }
    if let Err(exit) = ctx.load_const(448, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(449, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 451 }; }
    if !G && !RESTARTS_U0_F36.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(16), &receiver, 1, phera_aot_u0_f36::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f36::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(451, Reg(17), value) { return exit; }
            break 'b455;
        }
    }
    match ctx.call_method_known(451, MethodSiteId(16), Reg(17), phera_aot_u0_f36::<G>) {
        Ok(452) => {}
        Ok(455) => { break 'b455; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(452, Reg(3), NameId(50)) {
        Ok(453) => {}
        Ok(454) => { break 'b454; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(453, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(454, Reg(17), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(455, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 457 }; }
    if let Err(exit) = ctx.load_const(457, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(458, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 460 }; }
    match ctx.init_method_call(460, Reg(3), NameId(50)) {
        Ok(461) => {}
        Ok(462) => { break 'b462; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(461, SymbolId(3)) {
        Ok(462) => {}
        Ok(463) => { break 'b463; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(462, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(463, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(464, Reg(18), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(465, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 467 }; }
    if let Err(exit) = ctx.load_const(467, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(468, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 470 }; }
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(17), &receiver, 0, phera_aot_u0_f22::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f22::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(470, Reg(17), value) { return exit; }
            break 'b473;
        }
    }
    match ctx.call_method_known(470, MethodSiteId(17), Reg(17), phera_aot_u0_f22::<G>) {
        Ok(471) => {}
        Ok(473) => { break 'b473; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(471, Reg(3), NameId(51)) {
        Ok(472) => {}
        Ok(473) => { break 'b473; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(472, Reg(17), phera_aot_u0_f22::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(473, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 475 }; }
    if let Err(exit) = ctx.load_const(475, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(476, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 478 }; }
    if let Err(exit) = ctx.load_const(478, Reg(30), ConstId(67)) { return exit; }
    'c479: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(479, Reg(17), value) { return exit; }
            break 'c479;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(479, FunctionId(11), (Reg(30), 1), (false, Reg(17)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(480, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 482 }; }
    if let Err(exit) = ctx.load_const(482, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(483, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 485 }; }
    if let Err(exit) = ctx.load_const(485, Reg(30), ConstId(68)) { return exit; }
    'c486: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(486, Reg(17), value) { return exit; }
            break 'c486;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(486, FunctionId(11), (Reg(30), 1), (false, Reg(17)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(487, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 489 }; }
    if let Err(exit) = ctx.load_const(489, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(490, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 492 }; }
    match ctx.init_call(492, SymbolId(52)) {
        Ok(493) => {}
        Ok(494) => { break 'b494; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(18), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(493, Reg(17), value) { return exit; }
            break 'b496;
        }
    }
    match ctx.call_method_known(493, MethodSiteId(18), Reg(17), phera_aot_u0_f23::<G>) {
        Ok(494) => {}
        Ok(496) => { break 'b496; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(494, Reg(3), NameId(52)) {
        Ok(495) => {}
        Ok(496) => { break 'b496; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(495, Reg(17), phera_aot_u0_f23::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(496, Reg(17)) { return exit; }
    if let Err(exit) = ctx.send_const(497, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(498, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(499, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 501 }; }
    if let Err(exit) = ctx.load_const(501, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(502, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 504 }; }
    'c504: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 1, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(504, Reg(17), value) { return exit; }
            break 'c504;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(504, FunctionId(12), (Reg(3), 1), (true, Reg(17)), phera_aot_u0_f13::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(505, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 507 }; }
    if let Err(exit) = ctx.load_const(507, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(508, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 510 }; }
    match ctx.new_object(510, SymbolId(63)) {
        Ok(511) => {}
        Ok(512) => { break 'b512; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(511, ConstId(69)) { return exit; }
    }
    match ctx.new_object(512, SymbolId(64)) {
        Ok(513) => {}
        Ok(514) => { break 'b514; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(513, ConstId(70)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(514, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(515, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(516, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(517, Reg(5), Reg(18)) { return exit; }
    if let Err(exit) = ctx.load_const(518, Reg(19), ConstId(71)) { return exit; }
    match ctx.call_method_at(519, MethodSiteId(19), Reg(19)) {
        Ok(520) => {}
        Ok(523) => { break 'b523; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(520, Reg(5), NameId(42)) {
        Ok(521) => {}
        Ok(522) => { break 'b522; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(521, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(522, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.echo(523, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 525 }; }
    if let Err(exit) = ctx.load_const(525, Reg(19), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(526, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 528 }; }
    if let Err(exit) = ctx.load_const(528, Reg(19), ConstId(72)) { return exit; }
    match ctx.call_method_at(529, MethodSiteId(20), Reg(19)) {
        Ok(530) => {}
        Ok(533) => { break 'b533; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(530, Reg(5), NameId(24)) {
        Ok(531) => {}
        Ok(532) => { break 'b532; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(531, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(532, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.echo(533, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 535 }; }
    if let Err(exit) = ctx.load_const(535, Reg(19), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(536, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 538 }; }
    match ctx.call_method_known(538, MethodSiteId(21), Reg(19), phera_aot_u0_f43::<G>) {
        Ok(539) => {}
        Ok(541) => { break 'b541; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(539, Reg(5), NameId(53)) {
        Ok(540) => {}
        Ok(541) => { break 'b541; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(540, Reg(19), phera_aot_u0_f43::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(541, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 543 }; }
    if let Err(exit) = ctx.load_const(543, Reg(19), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(544, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 546 }; }
    match ctx.new_object(546, SymbolId(65)) {
        Ok(547) => {}
        Ok(548) => { break 'b548; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(547, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(548, Reg(6), Reg(19)) { return exit; }
    if !G && !RESTARTS_U0_F48.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(22), &receiver, 0, phera_aot_u0_f48::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f48::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(549, Reg(20), value) { return exit; }
            break 'b552;
        }
    }
    match ctx.call_method_known(549, MethodSiteId(22), Reg(20), phera_aot_u0_f48::<G>) {
        Ok(550) => {}
        Ok(552) => { break 'b552; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(550, Reg(6), NameId(8)) {
        Ok(551) => {}
        Ok(552) => { break 'b552; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(551, Reg(20), phera_aot_u0_f48::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(552, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 554 }; }
    if let Err(exit) = ctx.load_const(554, Reg(20), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(555, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 557 }; }
    match ctx.init_call(557, SymbolId(52)) {
        Ok(558) => {}
        Ok(559) => { break 'b559; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(23), &receiver, 0, phera_aot_u0_f49::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f49::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(558, Reg(20), value) { return exit; }
            break 'b561;
        }
    }
    match ctx.call_method_known(558, MethodSiteId(23), Reg(20), phera_aot_u0_f49::<G>) {
        Ok(559) => {}
        Ok(561) => { break 'b561; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(559, Reg(6), NameId(54)) {
        Ok(560) => {}
        Ok(561) => { break 'b561; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(560, Reg(20), phera_aot_u0_f49::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(561, Reg(20)) { return exit; }
    if let Err(exit) = ctx.send_const(562, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(563, Reg(20)) { return exit; }
    }
    if let Err(exit) = ctx.echo(564, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 566 }; }
    if let Err(exit) = ctx.load_const(566, Reg(20), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(567, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 569 }; }
    if !G && !RESTARTS_U0_F50.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(24), &receiver, 0, phera_aot_u0_f50::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f50::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(569, Reg(20), value) { return exit; }
            break 'b572;
        }
    }
    match ctx.call_method_known(569, MethodSiteId(24), Reg(20), phera_aot_u0_f50::<G>) {
        Ok(570) => {}
        Ok(572) => { break 'b572; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(570, Reg(6), NameId(27)) {
        Ok(571) => {}
        Ok(572) => { break 'b572; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(571, Reg(20), phera_aot_u0_f50::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(572, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 574 }; }
    if let Err(exit) = ctx.load_const(574, Reg(20), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(575, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 577 }; }
    match ctx.new_object(577, SymbolId(66)) {
        Ok(578) => {}
        Ok(579) => { break 'b579; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(578, Reg(20)) { return exit; }
    }
    if !G && !RESTARTS_U0_F53.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(20)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(25), &receiver, 0, phera_aot_u0_f53::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f53::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(20));
            if let Err(exit) = ctx.direct_result(579, Reg(21), value) { return exit; }
            break 'b583;
        }
    }
    match ctx.call_method_known(579, MethodSiteId(25), Reg(21), phera_aot_u0_f53::<G>) {
        Ok(580) => {}
        Ok(583) => { break 'b583; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(580, Reg(20), NameId(29)) {
        Ok(581) => {}
        Ok(582) => { break 'b582; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 582 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(582, Reg(21), phera_aot_u0_f53::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(583, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 585 }; }
    if let Err(exit) = ctx.load_const(585, Reg(20), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(586, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 588 }; }
    if let Err(exit) = ctx.inc_dec_local(588, IncDec::PostIncrement, Reg(22), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(589, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(12) { return exit; } state = 12; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.init_call(590, SymbolId(52)) {
        Ok(591) => {}
        Ok(592) => { break 'b592; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(591, Reg(30), ConstId(73)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(592, Reg(31), ConstId(64)) { return exit; }
    'c593: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(593, Reg(23), value) { return exit; }
            break 'c593;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(593, FunctionId(6), (Reg(30), 2), (false, Reg(23)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(594, Reg(23)) { return exit; }
    if let Err(exit) = ctx.send_const(595, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(596, Reg(23)) { return exit; }
    }
    if let Err(exit) = ctx.echo(597, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 599 }; }
    if let Err(exit) = ctx.load_const(599, Reg(23), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(600, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 602 }; }
    match ctx.init_call(602, SymbolId(52)) {
        Ok(603) => {}
        Ok(604) => { break 'b604; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 603, (1, phera_aot_u0_f29::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(74)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f29::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(603, Reg(23), value) { return exit; }
            break 'b606;
        }
    }
    match ctx.init_static_call(603, (SymbolId(38), SymbolId(67)), ClassBinding::Explicit) {
        Ok(604) => {}
        Ok(605) => { break 'b605; }
        Ok(606) => { break 'b606; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(604, ConstId(74)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(605, Reg(23), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(606, Reg(23)) { return exit; }
    if let Err(exit) = ctx.send_const(607, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(608, Reg(23)) { return exit; }
    }
    if let Err(exit) = ctx.echo(609, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 611 }; }
    if let Err(exit) = ctx.load_const(611, Reg(23), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(612, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 614 }; }
    'c614: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(614, Reg(24), value) { return exit; }
            break 'c614;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(614, FunctionId(8), (Reg(30), 0), (false, Reg(24)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(615, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 617 }; }
    if let Err(exit) = ctx.load_const(617, Reg(24), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(618, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 620 }; }
    break 'b641;
    }
    if let Err(exit) = ctx.instance_of(621, Reg(24), Reg(23), SymbolId(69)) { return exit; }
    match ctx.is_truthy(622, Reg(24)) {
        Ok(true) => { break 'b624; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b640;
    }
    if let Err(exit) = ctx.assign_take(624, Reg(7), Reg(23)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(625, BuiltinUnary::GetClass, Reg(25), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(626, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 628 }; }
    if let Err(exit) = ctx.load_const(628, Reg(25), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(629, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 631 }; }
    match ctx.call_method_at(631, MethodSiteId(26), Reg(25)) {
        Ok(632) => {}
        Ok(634) => { break 'b634; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(632, Reg(7), NameId(55)) {
        Ok(633) => {}
        Ok(634) => { break 'b634; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(633, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.echo(634, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 636 }; }
    if let Err(exit) = ctx.load_const(636, Reg(25), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(637, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 639 }; }
    break 'b641;
    }
    return ctx.interpret_at(640);
    }
    match ctx.init_call(641, SymbolId(70)) {
        Ok(642) => {}
        Ok(643) => { break 'b643; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(642, ConstId(75)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(643, ConstId(76)) { return exit; }
    if let Err(exit) = ctx.call_prepared(644, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 646 }; }
    'c646: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(646, Reg(25), value) { return exit; }
            break 'c646;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(646, FunctionId(8), (Reg(30), 0), (false, Reg(25)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(647, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 649 }; }
    if let Err(exit) = ctx.load_const(649, Reg(25), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(650, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 652 }; }
    'c652: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(652, Reg(25), value) { return exit; }
            break 'c652;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(652, FunctionId(8), (Reg(30), 0), (false, Reg(25)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(653, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 655 }; }
    if let Err(exit) = ctx.load_const(655, Reg(25), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(656, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 658 }; }
    'c658: {
    if !G && !RESTARTS_U0_F54.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>) else { break 'direct None };
            fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(658, Reg(25), value) { return exit; }
            break 'c658;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(658, FunctionId(53), (Reg(30), 0), (false, Reg(25)), phera_aot_u0_f54::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(659, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 661 }; }
    if let Err(exit) = ctx.load_const(661, Reg(25), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(662, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 664 }; }
    'c664: {
    if !G && !RESTARTS_U0_F54.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>) else { break 'direct None };
            fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(664, Reg(25), value) { return exit; }
            break 'c664;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(664, FunctionId(53), (Reg(30), 0), (false, Reg(25)), phera_aot_u0_f54::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(665, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 667 }; }
    if let Err(exit) = ctx.load_const(667, Reg(25), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(668, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 670 }; }
    if let Err(exit) = ctx.assign_const(670, Reg(8), ConstId(59)) { return exit; }
    if ctx.load_int(Reg(26), 1i64) { return CompiledExit::Destructors { ip: 672 }; }
    if let Err(exit) = ctx.make_reference(672, Reg(29), PathId(0)) { return exit; }
    }
    return ctx.interpret_at(673);
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 675 }; }
    if let Err(exit) = ctx.move_reg(675, Reg(27), Reg(9)) { return exit; }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 677 }; }
    if ctx.load_int(Reg(26), 20i64) { return CompiledExit::Destructors { ip: 678 }; }
    if let Err(exit) = ctx.assign_reg(678, Reg(9), Reg(26)) { return exit; }
    'c679: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(679, Reg(26), value) { return exit; }
            break 'c679;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(679, FunctionId(9), (Reg(8), 1), (true, Reg(26)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(680, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 682 }; }
    if let Err(exit) = ctx.load_const(682, Reg(26), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(683, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 685 }; }
    if let Err(exit) = ctx.move_reg(685, Reg(30), Reg(8)) { return exit; }
    if ctx.load_int(Reg(31), 20i64) { return CompiledExit::Destructors { ip: 687 }; }
    'c687: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(31)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            ctx.direct_consume(Reg(31));
            if let Err(exit) = ctx.direct_result(687, Reg(26), value) { return exit; }
            break 'c687;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(687, FunctionId(10), (Reg(30), 2), (false, Reg(26)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(688, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 690 }; }
    if let Err(exit) = ctx.load_const(690, Reg(26), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(691, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 693 }; }
    if let Err(exit) = ctx.load_const(693, Reg(30), ConstId(77)) { return exit; }
    'c694: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(694, Reg(26), value) { return exit; }
            break 'c694;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(694, FunctionId(9), (Reg(30), 1), (false, Reg(26)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(695, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 697 }; }
    if let Err(exit) = ctx.load_const(697, Reg(26), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(698, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 700 }; }
    if let Err(exit) = ctx.load_const(700, Reg(30), ConstId(78)) { return exit; }
    'c701: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(30)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(30));
            if let Err(exit) = ctx.direct_result(701, Reg(27), value) { return exit; }
            break 'c701;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(701, FunctionId(9), (Reg(30), 1), (false, Reg(27)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(702, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 704 }; }
    if let Err(exit) = ctx.load_const(704, Reg(27), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(705, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 707 }; }
    break 'b728;
    }
    if let Err(exit) = ctx.instance_of(708, Reg(27), Reg(26), SymbolId(72)) { return exit; }
    match ctx.is_truthy(709, Reg(27)) {
        Ok(true) => { break 'b711; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b727;
    }
    if let Err(exit) = ctx.assign_take(711, Reg(7), Reg(26)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(712, BuiltinUnary::GetClass, Reg(28), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(713, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 715 }; }
    if let Err(exit) = ctx.load_const(715, Reg(28), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(716, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 718 }; }
    match ctx.call_method_at(718, MethodSiteId(27), Reg(28)) {
        Ok(719) => {}
        Ok(721) => { break 'b721; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(719, Reg(7), NameId(55)) {
        Ok(720) => {}
        Ok(721) => { break 'b721; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(720, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.echo(721, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 723 }; }
    if let Err(exit) = ctx.load_const(723, Reg(28), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(724, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 726 }; }
    break 'b728;
    }
    return ctx.interpret_at(727);
    }
    if let Err(exit) = ctx.load_const(728, Reg(28), ConstId(79)) { return exit; }
    if let Err(exit) = ctx.echo(729, Reg(28)) { return exit; }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 731 }; }
    return ctx.return_at(731, None);
    }
}

pub(crate) static RESTARTS_U0_F56: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F56: [u64; 12] = [0x108, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x4c48092602600000, 0x8912120624924920, 0x4262404];

// PHP: run (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f56<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
    if G { return CompiledExit::InterpretFrame { ip: resume }; }
    let depth = ctx.direct_depth();
    let f = ctx.direct_here();
    let called = ctx.direct_called();
    let lent = ctx.direct_lend_this();
    let this = lent.get();
    let mut refs = false;
    let mut r0: Option<Value> = ctx.framed_take(Reg(0), &mut refs);
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut r9: Option<Value> = ctx.framed_take(Reg(9), &mut refs);
    let mut r10: Option<Value> = ctx.framed_take(Reg(10), &mut refs);
    let mut r11: Option<Value> = ctx.framed_take(Reg(11), &mut refs);
    let mut r23: Option<Value> = ctx.framed_take(Reg(23), &mut refs);
    let mut r24: Option<Value> = ctx.framed_take(Reg(24), &mut refs);
    let mut r25: Option<Value> = ctx.framed_take(Reg(25), &mut refs);
    let mut r26: Option<Value> = ctx.framed_take(Reg(26), &mut refs);
    let mut r27: Option<Value> = ctx.framed_take(Reg(27), &mut refs);
    let mut r28: Option<Value> = ctx.framed_take(Reg(28), &mut refs);
    let mut r29: Option<Value> = ctx.framed_take(Reg(29), &mut refs);
    let mut r30: Option<Value> = ctx.framed_take(Reg(30), &mut refs);
    let mut r31: Option<Value> = ctx.framed_take(Reg(31), &mut refs);
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip589 = false;
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F56.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b730: {
    'b728: {
    'b725: {
    'b722: {
    'b721: {
    'b717: {
    'b714: {
    'b706: {
    'b703: {
    'b699: {
    'b696: {
    'b692: {
    'b689: {
    'b684: {
    'b681: {
    'b674: {
    'b673: {
    'b669: {
    'b666: {
    'b663: {
    'b660: {
    'b657: {
    'b654: {
    'b651: {
    'b648: {
    'b645: {
    'b641: {
    'b638: {
    'b635: {
    'b634: {
    'b630: {
    'b627: {
    'b619: {
    'b616: {
    'b613: {
    'b610: {
    'b609: {
    'b601: {
    'b598: {
    'b597: {
    'b8: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 3 => break 'b3, 8 => break 'b8, 597 => break 'b597, 598 => break 'b598, 601 => break 'b601, 609 => break 'b609, 610 => break 'b610, 613 => break 'b613, 616 => break 'b616, 619 => break 'b619, 627 => break 'b627, 630 => break 'b630, 634 => break 'b634, 635 => break 'b635, 638 => break 'b638, 645 => break 'b645, 648 => break 'b648, 651 => break 'b651, 654 => break 'b654, 657 => break 'b657, 660 => break 'b660, 663 => break 'b663, 666 => break 'b666, 669 => break 'b669, 673 => break 'b673, 674 => break 'b674, 681 => break 'b681, 684 => break 'b684, 689 => break 'b689, 692 => break 'b692, 696 => break 'b696, 699 => break 'b699, 703 => break 'b703, 706 => break 'b706, 714 => break 'b714, 717 => break 'b717, 721 => break 'b721, 722 => break 'b722, 725 => break 'b725, 730 => break 'b730, _ => return None, }
    at = 0; return None;
    }
    at = 3;
    direct::clear(&mut r10);
    at = 4; return None;
    }
    at = 8;
    direct::clear(&mut r10);
    at = 9;
    { let value = Value::Int(0i64); direct::set(&mut r10, value); }
    at = 10;
    { let value = direct::copy(r10.as_ref()?); direct::set(&mut r0, value); }
    at = 11;
    skip589 = true;
    'l12: loop {
    'b589: {
    if skip589 { skip589 = false; break 'b589; }
    at = 12;
    { let value = ctx.direct_const(f, ConstId(47))?; direct::set(&mut r30, value); }
    at = 13;
    if RESTARTS_U0_F3.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>)?; let value = fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r30.as_ref()?))?; direct::clear(&mut r30); direct::set(&mut r11, value); }
    at = 2147483662; return None;
    }
    at = 589;
    if direct::holds(BinaryOp::Less, r0.as_ref()?, &Value::Int(2i64))? { budget = budget.checked_sub(1)?; continue 'l12; }
    break 'l12; }
    at = 590; return None;
    }
    at = 2147484245; return None;
    }
    at = 598;
    direct::clear(&mut r23);
    at = 599;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r23, value); }
    at = 2147484248; return None;
    }
    at = 601;
    direct::clear(&mut r23);
    at = 602; return None;
    }
    at = 2147484257; return None;
    }
    at = 610;
    direct::clear(&mut r23);
    at = 611;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r23, value); }
    at = 2147484260; return None;
    }
    at = 613;
    direct::clear(&mut r23);
    at = 614;
    if RESTARTS_U0_F9.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>)?; let value = fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth + 1)?; direct::set(&mut r24, value); }
    at = 2147484263; return None;
    }
    at = 616;
    direct::clear(&mut r24);
    at = 617;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r24, value); }
    at = 2147484266; return None;
    }
    at = 619;
    direct::clear(&mut r24);
    at = 620;
    break 'b641;
    }
    at = 627;
    direct::clear(&mut r25);
    at = 628;
    { let value = ctx.direct_const(f, ConstId(44))?; direct::set(&mut r25, value); }
    at = 2147484277; return None;
    }
    at = 630;
    direct::clear(&mut r25);
    at = 2147484279; return None;
    }
    at = 2147484282; return None;
    }
    at = 635;
    direct::clear(&mut r25);
    at = 636;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r25, value); }
    at = 2147484285; return None;
    }
    at = 638;
    direct::clear(&mut r25);
    at = 639;
    break 'b641;
    }
    at = 641; return None;
    }
    at = 645;
    direct::clear(&mut r25);
    at = 646;
    if RESTARTS_U0_F9.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>)?; let value = fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth + 1)?; direct::set(&mut r25, value); }
    at = 2147484295; return None;
    }
    at = 648;
    direct::clear(&mut r25);
    at = 649;
    { let value = ctx.direct_const(f, ConstId(48))?; direct::set(&mut r25, value); }
    at = 2147484298; return None;
    }
    at = 651;
    direct::clear(&mut r25);
    at = 652;
    if RESTARTS_U0_F9.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>)?; let value = fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth + 1)?; direct::set(&mut r25, value); }
    at = 2147484301; return None;
    }
    at = 654;
    direct::clear(&mut r25);
    at = 655;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r25, value); }
    at = 2147484304; return None;
    }
    at = 657;
    direct::clear(&mut r25);
    at = 658;
    if RESTARTS_U0_F54.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>)?; let value = fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth + 1)?; direct::set(&mut r25, value); }
    at = 2147484307; return None;
    }
    at = 660;
    direct::clear(&mut r25);
    at = 661;
    { let value = ctx.direct_const(f, ConstId(48))?; direct::set(&mut r25, value); }
    at = 2147484310; return None;
    }
    at = 663;
    direct::clear(&mut r25);
    at = 664;
    if RESTARTS_U0_F54.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>)?; let value = fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth + 1)?; direct::set(&mut r25, value); }
    at = 2147484313; return None;
    }
    at = 666;
    direct::clear(&mut r25);
    at = 667;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r25, value); }
    at = 2147484316; return None;
    }
    at = 669;
    direct::clear(&mut r25);
    at = 670;
    { let value = ctx.direct_const(f, ConstId(59))?; direct::set(&mut r8, value); }
    at = 671;
    { let value = Value::Int(1i64); direct::set(&mut r26, value); }
    at = 2147484320; return None;
    }
    at = 2147484321; return None;
    }
    at = 674;
    direct::clear(&mut r29);
    at = 675;
    { let value = direct::copy(r9.as_ref()?); direct::set(&mut r27, value); }
    at = 676;
    direct::clear(&mut r27);
    at = 677;
    { let value = Value::Int(20i64); direct::set(&mut r26, value); }
    at = 678;
    { let value = direct::copy(r26.as_ref()?); direct::set(&mut r9, value); }
    at = 679;
    if RESTARTS_U0_F10.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>)?; let value = fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r8.as_ref()?))?; direct::set(&mut r26, value); }
    at = 2147484328; return None;
    }
    at = 681;
    direct::clear(&mut r26);
    at = 682;
    { let value = ctx.direct_const(f, ConstId(48))?; direct::set(&mut r26, value); }
    at = 2147484331; return None;
    }
    at = 684;
    direct::clear(&mut r26);
    at = 685;
    { let value = direct::copy(r8.as_ref()?); direct::set(&mut r30, value); }
    at = 686;
    { let value = Value::Int(20i64); direct::set(&mut r31, value); }
    at = 687;
    if RESTARTS_U0_F11.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>)?; let value = fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r30.as_ref()?), Some(r31.as_ref()?))?; direct::clear(&mut r30); direct::clear(&mut r31); direct::set(&mut r26, value); }
    at = 2147484336; return None;
    }
    at = 689;
    direct::clear(&mut r26);
    at = 690;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r26, value); }
    at = 2147484339; return None;
    }
    at = 692;
    direct::clear(&mut r26);
    at = 693;
    { let value = ctx.direct_const(f, ConstId(77))?; direct::set(&mut r30, value); }
    at = 694;
    if RESTARTS_U0_F10.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>)?; let value = fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r30.as_ref()?))?; direct::clear(&mut r30); direct::set(&mut r26, value); }
    at = 2147484343; return None;
    }
    at = 696;
    direct::clear(&mut r26);
    at = 697;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r26, value); }
    at = 2147484346; return None;
    }
    at = 699;
    direct::clear(&mut r26);
    at = 700;
    { let value = ctx.direct_const(f, ConstId(78))?; direct::set(&mut r30, value); }
    at = 701;
    if RESTARTS_U0_F10.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>)?; let value = fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r30.as_ref()?))?; direct::clear(&mut r30); direct::set(&mut r27, value); }
    at = 2147484350; return None;
    }
    at = 703;
    direct::clear(&mut r27);
    at = 704;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r27, value); }
    at = 2147484353; return None;
    }
    at = 706;
    direct::clear(&mut r27);
    at = 707;
    break 'b728;
    }
    at = 714;
    direct::clear(&mut r28);
    at = 715;
    { let value = ctx.direct_const(f, ConstId(44))?; direct::set(&mut r28, value); }
    at = 2147484364; return None;
    }
    at = 717;
    direct::clear(&mut r28);
    at = 2147484366; return None;
    }
    at = 2147484369; return None;
    }
    at = 722;
    direct::clear(&mut r28);
    at = 723;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r28, value); }
    at = 2147484372; return None;
    }
    at = 725;
    direct::clear(&mut r28);
    at = 726;
    break 'b728;
    }
    at = 728;
    { let value = ctx.direct_const(f, ConstId(79))?; direct::set(&mut r28, value); }
    at = 2147484377; return None;
    }
    at = 730;
    direct::clear(&mut r28);
    at = 731;
    { let mut value = Value::Null; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F56.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    if let Some(value) = r9 { ctx.framed_put(Reg(9), value); }
    if let Some(value) = r10 { ctx.framed_put(Reg(10), value); }
    if let Some(value) = r11 { ctx.framed_put(Reg(11), value); }
    if let Some(value) = r23 { ctx.framed_put(Reg(23), value); }
    if let Some(value) = r24 { ctx.framed_put(Reg(24), value); }
    if let Some(value) = r25 { ctx.framed_put(Reg(25), value); }
    if let Some(value) = r26 { ctx.framed_put(Reg(26), value); }
    if let Some(value) = r27 { ctx.framed_put(Reg(27), value); }
    if let Some(value) = r28 { ctx.framed_put(Reg(28), value); }
    if let Some(value) = r29 { ctx.framed_put(Reg(29), value); }
    if let Some(value) = r30 { ctx.framed_put(Reg(30), value); }
    if let Some(value) = r31 { ctx.framed_put(Reg(31), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: {closure:run():149}
pub fn phera_aot_u0_f57<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b12: {    'b11: {    'b8: {    'b7: {    'b0: {
    match resume {
        0 => break 'b0,
        7 => break 'b7,
        8 => break 'b8,
        11 => break 'b11,
        12 => break 'b12,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(80)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(1), Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(7, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(8, Reg(1), ConstId(81)) { return exit; }
    match ctx.compare_branch(9, BinaryOp::Identical, Reg(0), Reg(1)) {
        Ok(false) => { break 'b12; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    return ctx.interpret_at(10);
    }
    break 'b12;
    }
    return ctx.return_at(12, None);
}

// PHP: {initializer}
pub fn phera_aot_u0_f58<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(82)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: select_callbacks
pub fn phera_aot_u0_f59<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F59.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let l2 = ctx.direct_lend(Reg(2));
        let value = fast_u0_f59::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get(), l2.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend(Reg(2), l2);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(17, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b17: {    'b14: {    'b13: {    'b11: {    'b8: {    'b4: {    'b0: {
    match state {
        0 => break 'b0,
        4 => break 'b4,
        8 => break 'b8,
        11 => break 'b11,
        13 => break 'b13,
        14 => break 'b14,
        17 => break 'b17,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(6), ConstId(60)) { return exit; }
    if let Err(exit) = ctx.assign_reg(1, Reg(3), Reg(6)) { return exit; }
    if let Err(exit) = ctx.move_reg(2, Reg(7), Reg(2)) { return exit; }
    if let Err(exit) = ctx.iter_start(3, IterId(8), Reg(7)) { return exit; }
    }
    match ctx.iter_next_keyed(4, IterId(8), (Reg(5), Reg(4)), Target(14)) {
        Ok(5) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    match ctx.compare_branch(5, BinaryOp::Identical, Reg(5), Reg(0)) {
        Ok(true) => { break 'b8; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(6, Reg(9), Reg(5)) { return exit; }
    return ctx.interpret_at(7);
    }
    if let Err(exit) = ctx.move_reg(8, Reg(11), Reg(3)) { return exit; }
    if let Err(exit) = ctx.move_reg(9, Reg(12), Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(10, SymbolId(73), (Reg(11), 2), Reg(9), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(11, Reg(3), Reg(9)) { return exit; }
    break 'b13;
    }
    if let Some(exit) = ctx.check_yield(4) { return exit; } state = 4; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(14, IterId(8)) { return exit; }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 16 }; }
    return ctx.return_at(16, Some(Reg(3)));
    }
    return ctx.return_at(17, None);
    }
}

pub(crate) static RESTARTS_U0_F59: Restarts = Restarts::new();

// PHP: select_callbacks (direct form)
#[inline]
pub fn fast_u0_f59<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F59.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F59.give_up(); return None; }
    let value = fast_u0_f59_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F59.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f59_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<&Value> = a2;
    if let Some(value) = r2 { if !ctx.direct_param_ref(f, 2, value) { return None; } }
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut r11: Option<Value> = None;
    let mut r12: Option<Value> = None;
    let mut it8 = Iter::new();
    { let value = ctx.direct_const(f, ConstId(60))?; direct::set(&mut r6, value); }
    { let value = direct::copy(r6.as_ref()?); direct::set(&mut r3, value); }
    { let value = direct::copy(r2?); direct::set(&mut r7, value); }
    direct::iter_start(&mut it8, r7.as_ref()?)?;
    'b14: {
    'l4: loop {
    if !direct::iter_next_keyed(&mut it8, &mut r5, &mut r4)? { break 'b14; }
    'b8: {
    if direct::holds(BinaryOp::Identical, r5.as_ref()?, r0?)? { break 'b8; }
    return None;
    }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r11, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r12, value); }
    { let value = ctx.direct_native(f, SymbolId(73), &[r11.take(), r12.take()])?; direct::set(&mut r9, value); }
    { let value = direct::take(&mut r9)?; direct::set(&mut r3, value); }
    continue 'l4;
    break 'l4; }
    }
    direct::iter_end(&mut it8);
    direct::clear(&mut r7);
    return Some(direct::take(&mut r3)?);
    return None;
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>, &RESTARTS_U0_F1).leaf()),
    (2, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>, &RESTARTS_U0_F2)),
    (3, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>, &RESTARTS_U0_F3).leaf()),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>, &RESTARTS_U0_F4).leaf()),
    (5, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>, &RESTARTS_U0_F5).leaf()),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6).leaf()),
    (7, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>, &RESTARTS_U0_F7).leaf()),
    (8, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>, &RESTARTS_U0_F8).leaf()),
    (9, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>, &RESTARTS_U0_F9).leaf()),
    (10, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>, &RESTARTS_U0_F10)),
    (11, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>, &RESTARTS_U0_F11)),
    (12, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>, &RESTARTS_U0_F12)),
    (13, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>, &RESTARTS_U0_F13)),
    (14, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>, &RESTARTS_U0_F14).leaf()),
    (15, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>, &RESTARTS_U0_F15).leaf()),
    (16, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f16::<false>, phera_aot_u0_f16::<true>, &RESTARTS_U0_F16).leaf()),
    (17, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f17::<false>, phera_aot_u0_f17::<true>)),
    (18, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f18::<false>, phera_aot_u0_f18::<true>)),
    (19, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>)),
    (20, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>)),
    (21, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>)),
    (22, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>, &RESTARTS_U0_F22).leaf()),
    (23, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>, &RESTARTS_U0_F23)),
    (24, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>, &RESTARTS_U0_F24).leaf()),
    (25, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f25::<false>, phera_aot_u0_f25::<true>, &RESTARTS_U0_F25).leaf()),
    (26, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f26::<false>, phera_aot_u0_f26::<true>, &RESTARTS_U0_F26)),
    (27, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f27::<false>, phera_aot_u0_f27::<true>, &RESTARTS_U0_F27).leaf()),
    (28, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f28::<false>, phera_aot_u0_f28::<true>, &RESTARTS_U0_F28).leaf()),
    (29, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f29::<false>, phera_aot_u0_f29::<true>, &RESTARTS_U0_F29).leaf()),
    (30, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f30::<false>, phera_aot_u0_f30::<true>, &RESTARTS_U0_F30).leaf()),
    (31, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f31::<false>, phera_aot_u0_f31::<true>, &RESTARTS_U0_F31).leaf()),
    (32, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f32::<false>, phera_aot_u0_f32::<true>, &RESTARTS_U0_F32).leaf()),
    (33, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f33::<false>, phera_aot_u0_f33::<true>, &RESTARTS_U0_F33).leaf()),
    (34, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f34::<false>, phera_aot_u0_f34::<true>, &RESTARTS_U0_F34).leaf()),
    (35, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f35::<false>, phera_aot_u0_f35::<true>, &RESTARTS_U0_F35).leaf()),
    (36, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f36::<false>, phera_aot_u0_f36::<true>, &RESTARTS_U0_F36).leaf()),
    (37, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f37::<false>, phera_aot_u0_f37::<true>)),
    (38, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f38::<false>, phera_aot_u0_f38::<true>, &RESTARTS_U0_F38)),
    (39, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f39::<false>, phera_aot_u0_f39::<true>, &RESTARTS_U0_F39).leaf()),
    (40, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f40::<false>, phera_aot_u0_f40::<true>, &RESTARTS_U0_F40)),
    (41, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f41::<false>, phera_aot_u0_f41::<true>, &RESTARTS_U0_F41).leaf()),
    (42, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f42::<false>, phera_aot_u0_f42::<true>, &RESTARTS_U0_F42)),
    (43, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f43::<false>, phera_aot_u0_f43::<true>)),
    (44, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f44::<false>, phera_aot_u0_f44::<true>)),
    (45, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f45::<false>, phera_aot_u0_f45::<true>)),
    (46, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f46::<false>, phera_aot_u0_f46::<true>)),
    (47, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f47::<false>, phera_aot_u0_f47::<true>)),
    (48, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f48::<false>, phera_aot_u0_f48::<true>, &RESTARTS_U0_F48).leaf()),
    (49, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f49::<false>, phera_aot_u0_f49::<true>, &RESTARTS_U0_F49).leaf()),
    (50, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f50::<false>, phera_aot_u0_f50::<true>, &RESTARTS_U0_F50).leaf()),
    (51, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f51::<false>, phera_aot_u0_f51::<true>)),
    (52, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f52::<false>, phera_aot_u0_f52::<true>, &RESTARTS_U0_F52).leaf()),
    (53, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f53::<false>, phera_aot_u0_f53::<true>, &RESTARTS_U0_F53).leaf()),
    (54, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f54::<false>, phera_aot_u0_f54::<true>, &RESTARTS_U0_F54).leaf()),
    (55, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f55::<false>, phera_aot_u0_f55::<true>)),
    (56, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f56::<false>, phera_aot_u0_f56::<true>, &RESTARTS_U0_F56, &RESUMES_U0_F56)),
    (57, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f57::<false>, phera_aot_u0_f57::<true>)),
    (58, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f58::<false>, phera_aot_u0_f58::<true>)),
    (59, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f59::<false>, phera_aot_u0_f59::<true>, &RESTARTS_U0_F59)),
];
