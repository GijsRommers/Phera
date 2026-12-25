//! Generated native AOT unit `parity_direct_a8.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, TypeMask};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Iter, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b39: {    'b37: {    'b36: {    'b35: {    'b34: {    'b26: {    'b25: {    'b21: {    'b18: {    'b17: {    'b16: {    'b14: {    'b13: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b0: {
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
        17 => break 'b17,
        18 => break 'b18,
        21 => break 'b21,
        25 => break 'b25,
        26 => break 'b26,
        34 => break 'b34,
        35 => break 'b35,
        36 => break 'b36,
        37 => break 'b37,
        39 => break 'b39,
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
    if let Err(exit) = ctx.call_direct_compiled(8, FunctionId(55), (Reg(4), 0), (false, Reg(1)), phera_aot_u0_f56::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.load_const(10, Reg(4), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(6), ConstId(1)) { return exit; }
    match ctx.new_object(12, SymbolId(3)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(13, Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(14, Reg(8), ConstId(2)) { return exit; }
    'c15: {
    if !G && !RESTARTS_U0_F59.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(58), 3, phera_aot_u0_f59::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f59::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            ctx.direct_consume(Reg(7));
            ctx.direct_consume(Reg(8));
            if let Err(exit) = ctx.direct_result(15, Reg(5), value) { return exit; }
            break 'c15;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(15, FunctionId(58), (Reg(6), 3), (false, Reg(5)), phera_aot_u0_f59::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(16, SymbolId(1), (Reg(4), 2), Reg(1), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(17, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(1), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 22 }; }
    if let Err(exit) = ctx.load_const(22, Reg(4), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.load_const(23, Reg(6), ConstId(4)) { return exit; }
    match ctx.new_object(24, SymbolId(3)) {
        Ok(25) => {}
        Ok(26) => { break 'b26; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(25, Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.new_array(26, Reg(1), 65535) { return exit; }
    if let Err(exit) = ctx.fetch_class_name(27, Reg(2), SymbolId(3)) { return exit; }
    if let Err(exit) = ctx.load_const(28, Reg(3), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.array_set(29, Reg(1), Reg(2), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 31 }; }
    if let Err(exit) = ctx.move_reg(31, Reg(8), Reg(1)) { return exit; }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 33 }; }
    'c33: {
    if !G && !RESTARTS_U0_F59.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(58), 3, phera_aot_u0_f59::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f59::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            ctx.direct_consume(Reg(7));
            ctx.direct_consume(Reg(8));
            if let Err(exit) = ctx.direct_result(33, Reg(5), value) { return exit; }
            break 'c33;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(33, FunctionId(58), (Reg(6), 3), (false, Reg(5)), phera_aot_u0_f59::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(34, SymbolId(1), (Reg(4), 2), Reg(1), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(35, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(36, phera_bytecode::RegisterSet { first: Reg(1), others: 2 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(37, Reg(1), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(38, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 40 }; }
    if ctx.load_int(Reg(1), 1i64) { return CompiledExit::Destructors { ip: 41 }; }
    return ctx.return_at(41, Some(Reg(1)));
}

// PHP: Shadow\strlen
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F1.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(2, &RESTARTS_U0_F1, fast_u0_f1_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(5, &RESTARTS_U0_F2, fast_u0_f2_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F3, fast_u0_f3_body::<G>); }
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
        Ok(6) => { break 'b6; }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(88, &RESTARTS_U0_F4, fast_u0_f4_body::<G>); }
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
        Ok(6) => { break 'b6; }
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
    if let Err(exit) = ctx.builtin_unary(13, BuiltinUnary::TypeCheck(TypeMask(32)), Reg(1), Reg(0)) { return exit; }
    break 'b18;
    }
    match ctx.init_call(15, SymbolId(7)) {
        Ok(16) => {}
        Ok(17) => { break 'b17; }
        Ok(18) => { break 'b18; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(16, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(17, Reg(1)) { return exit; }
    }
    match ctx.is_truthy(18, Reg(1)) {
        Ok(false) => { break 'b23; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 20 }; }
    if let Err(exit) = ctx.load_const(20, Reg(1), ConstId(7)) { return exit; }
    return ctx.return_at(21, Some(Reg(1)));
    }
    break 'b24;
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 24 }; }
    }
    match ctx.guard_builtin(24) {
        Ok(25) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(25, BuiltinUnary::TypeCheck(TypeMask(64)), Reg(1), Reg(0)) { return exit; }
    break 'b30;
    }
    match ctx.init_call(27, SymbolId(8)) {
        Ok(28) => {}
        Ok(29) => { break 'b29; }
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(28, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(29, Reg(1)) { return exit; }
    }
    match ctx.is_truthy(30, Reg(1)) {
        Ok(false) => { break 'b42; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 32 }; }
    if let Err(exit) = ctx.load_const(32, Reg(1), ConstId(8)) { return exit; }
    match ctx.guard_builtin(33) {
        Ok(34) => {}
        Ok(36) => { break 'b36; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(34, BuiltinUnary::Count, Reg(2), Reg(0)) { return exit; }
    break 'b39;
    }
    match ctx.init_call(36, SymbolId(9)) {
        Ok(37) => {}
        Ok(38) => { break 'b38; }
        Ok(39) => { break 'b39; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(37, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(38, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.concat(39, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(40, Some(Reg(1)));
    }
    break 'b43;
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 43 }; }
    }
    match ctx.guard_builtin(43) {
        Ok(44) => {}
        Ok(46) => { break 'b46; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(44, BuiltinUnary::TypeCheck(TypeMask(6)), Reg(2), Reg(0)) { return exit; }
    break 'b49;
    }
    match ctx.init_call(46, SymbolId(10)) {
        Ok(47) => {}
        Ok(48) => { break 'b48; }
        Ok(49) => { break 'b49; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(47, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(48, Reg(2)) { return exit; }
    }
    match ctx.is_truthy(49, Reg(2)) {
        Ok(false) => { break 'b54; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Err(exit) = ctx.load_const(51, Reg(2), ConstId(9)) { return exit; }
    return ctx.return_at(52, Some(Reg(2)));
    }
    break 'b55;
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 55 }; }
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
        Ok(61) => { break 'b61; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(59, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(60, Reg(1)) { return exit; }
    }
    match ctx.is_truthy(61, Reg(1)) {
        Ok(false) => { break 'b66; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.load_const(63, Reg(1), ConstId(10)) { return exit; }
    return ctx.return_at(64, Some(Reg(1)));
    }
    break 'b67;
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 67 }; }
    }
    match ctx.guard_builtin(67) {
        Ok(68) => {}
        Ok(70) => { break 'b70; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(68, BuiltinUnary::TypeCheck(TypeMask(16)), Reg(1), Reg(0)) { return exit; }
    break 'b73;
    }
    match ctx.init_call(70, SymbolId(12)) {
        Ok(71) => {}
        Ok(72) => { break 'b72; }
        Ok(73) => { break 'b73; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(71, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(72, Reg(1)) { return exit; }
    }
    match ctx.is_truthy(73, Reg(1)) {
        Ok(false) => { break 'b78; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 75 }; }
    if let Err(exit) = ctx.load_const(75, Reg(1), ConstId(11)) { return exit; }
    return ctx.return_at(76, Some(Reg(1)));
    }
    break 'b79;
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 79 }; }
    }
    if let Err(exit) = ctx.load_const(79, Reg(1), ConstId(12)) { return exit; }
    match ctx.guard_builtin(80) {
        Ok(81) => {}
        Ok(83) => { break 'b83; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(81, BuiltinUnary::GetClass, Reg(2), Reg(0)) { return exit; }
    break 'b86;
    }
    match ctx.init_call(83, SymbolId(13)) {
        Ok(84) => {}
        Ok(85) => { break 'b85; }
        Ok(86) => { break 'b86; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(84, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(85, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.concat(86, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(87, Some(Reg(1)));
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
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(8), r0?)?); direct::set(&mut r1, value); }
    'b6: {
    break 'b6;
    }
    'b11: {
    if !(direct::condition(r1.as_ref()?)?) { break 'b11; }
    direct::clear(&mut r1);
    return Some(ctx.direct_const(f, ConstId(6))?);
    }
    direct::clear(&mut r1);
    if !ctx.direct_builtin(f, 12) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(32), r0?)?); direct::set(&mut r1, value); }
    'b18: {
    break 'b18;
    }
    'b23: {
    if !(direct::condition(r1.as_ref()?)?) { break 'b23; }
    direct::clear(&mut r1);
    return Some(ctx.direct_const(f, ConstId(7))?);
    }
    direct::clear(&mut r1);
    if !ctx.direct_builtin(f, 24) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(64), r0?)?); direct::set(&mut r1, value); }
    'b30: {
    break 'b30;
    }
    'b42: {
    if !(direct::condition(r1.as_ref()?)?) { break 'b42; }
    direct::clear(&mut r1);
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r1, value); }
    if !ctx.direct_builtin(f, 33) { return None; }
    { let value = direct::builtin(BuiltinUnary::Count, r0?)?; direct::set(&mut r2, value); }
    'b39: {
    break 'b39;
    }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    }
    direct::clear(&mut r1);
    if !ctx.direct_builtin(f, 43) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(6), r0?)?); direct::set(&mut r2, value); }
    'b49: {
    break 'b49;
    }
    'b54: {
    if !(direct::condition(r2.as_ref()?)?) { break 'b54; }
    direct::clear(&mut r2);
    return Some(ctx.direct_const(f, ConstId(9))?);
    }
    direct::clear(&mut r2);
    if !ctx.direct_builtin(f, 55) { return None; }
    'b66: {
    if !direct::is_null(r0?) { break 'b66; }
    'b62: {
    break 'b62;
    }
    direct::clear(&mut r1);
    return Some(ctx.direct_const(f, ConstId(10))?);
    }
    direct::clear(&mut r1);
    if !ctx.direct_builtin(f, 67) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(16), r0?)?); direct::set(&mut r1, value); }
    'b73: {
    break 'b73;
    }
    'b78: {
    if !(direct::condition(r1.as_ref()?)?) { break 'b78; }
    direct::clear(&mut r1);
    return Some(ctx.direct_const(f, ConstId(11))?);
    }
    direct::clear(&mut r1);
    { let value = ctx.direct_const(f, ConstId(12))?; direct::set(&mut r1, value); }
    if !ctx.direct_builtin(f, 80) { return None; }
    { let value = direct::builtin(BuiltinUnary::GetClass, r0?)?; direct::set(&mut r2, value); }
    'b86: {
    break 'b86;
    }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\text
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(96, &RESTARTS_U0_F5, fast_u0_f5_body::<G>); }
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
    'b96: {    'b95: {    'b94: {    'b93: {    'b92: {    'b90: {    'b87: {    'b86: {    'b85: {    'b84: {    'b80: {    'b78: {    'b77: {    'b76: {    'b75: {    'b72: {    'b70: {    'b69: {    'b68: {    'b67: {    'b58: {    'b56: {    'b55: {    'b54: {    'b53: {    'b49: {    'b48: {    'b47: {    'b46: {    'b45: {    'b44: {    'b43: {    'b38: {    'b36: {    'b35: {    'b34: {    'b33: {    'b29: {    'b28: {    'b27: {    'b26: {    'b25: {    'b24: {    'b23: {    'b22: {    'b17: {    'b15: {    'b14: {    'b13: {    'b12: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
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
        75 => break 'b75,
        76 => break 'b76,
        77 => break 'b77,
        78 => break 'b78,
        80 => break 'b80,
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
        Ok(7) => { break 'b7; }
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
        Ok(17) => { break 'b17; }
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
        Ok(26) => { break 'b26; }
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
        Ok(38) => { break 'b38; }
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
        Ok(46) => { break 'b46; }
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
        Ok(58) => { break 'b58; }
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
        Ok(72) => { break 'b72; }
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
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 74 }; }
    if let Err(exit) = ctx.call_native_direct(74, SymbolId(26), (Reg(9), 3), Reg(5), CallResult::Used) { return exit; }
    }
    break 'b92;
    }
    match ctx.init_call(76, SymbolId(25)) {
        Ok(77) => {}
        Ok(78) => { break 'b78; }
        Ok(80) => { break 'b80; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(77, Reg(1)) { return exit; }
    }
    if ctx.load_int(Reg(6), 0i64) { return CompiledExit::Destructors { ip: 79 }; }
    if let Err(exit) = ctx.send_value(79, Reg(6)) { return exit; }
    }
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
        Ok(90) => { break 'b90; }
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
    if !(direct::condition(r3.as_ref()?)?) { break 'b28; }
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
    if !(direct::condition(r4.as_ref()?)?) { break 'b48; }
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
    if !(direct::condition(r5.as_ref()?)?) { break 'b94; }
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
    direct::clear(&mut r6);
    { let value = ctx.direct_native(f, SymbolId(26), &[r9.take(), r10.take(), r11.take()])?; direct::set(&mut r5, value); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(41, &RESTARTS_U0_F6, fast_u0_f6_body::<G>); }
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
        if let Some(value) = value { return ctx.direct_entered(41, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b41: {    'b40: {    'b35: {    'b29: {    'b28: {    'b27: {    'b23: {    'b20: {    'b19: {    'b18: {    'b14: {    'b13: {    'b12: {    'b8: {    'b6: {    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        23 => break 'b23,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        35 => break 'b35,
        40 => break 'b40,
        41 => break 'b41,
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
        Ok(8) => { break 'b8; }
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
        Ok(false) => { break 'b13; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.fetch_index_at(10, Reg(3), (Reg(0), Reg(1)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(11, Some(Reg(3)));
    }
    break 'b14;
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 14 }; }
    }
    match ctx.guard_builtin(14) {
        Ok(15) => {}
        Ok(18) => { break 'b18; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.in_literal_array(15, Reg(5), Reg(1), ConstId(16), true) { return exit; }
    if let Err(exit) = ctx.move_reg(16, Reg(4), Reg(5)) { return exit; }
    break 'b23;
    }
    match ctx.init_call(18, SymbolId(30)) {
        Ok(19) => {}
        Ok(20) => { break 'b20; }
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(19, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(20, ConstId(17)) { return exit; }
    if let Err(exit) = ctx.send_const(21, ConstId(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(22, Reg(4)) { return exit; }
    }
    match ctx.is_truthy(23, Reg(4)) {
        Ok(false) => { break 'b28; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 25 }; }
    if let Err(exit) = ctx.load_const(25, Reg(4), ConstId(19)) { return exit; }
    return ctx.return_at(26, Some(Reg(4)));
    }
    break 'b29;
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 29 }; }
    }
    if let Err(exit) = ctx.load_const(29, Reg(5), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(30, Reg(6), (Reg(0), Reg(5)), PathId(1), FetchMode::Isset) { return exit; }
    match ctx.is_null(31, Reg(6)) {
        Ok(true) => { break 'b35; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 33 }; }
    if let Err(exit) = ctx.load_const(33, Reg(5), ConstId(20)) { return exit; }
    return ctx.return_at(34, Some(Reg(5)));
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 36 }; }
    if let Err(exit) = ctx.load_const(36, Reg(6), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(37, Reg(7), (Reg(0), Reg(6)), PathId(2), FetchMode::Quiet) { return exit; }
    match ctx.is_null(38, Reg(7)) {
        Ok(false) => { break 'b40; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(39, Reg(7), ConstId(21)) { return exit; }
    }
    return ctx.return_at(40, Some(Reg(7)));
    }
    return ctx.return_at(41, None);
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
    'b13: {
    if !(direct::condition(r2.as_ref()?)?) { break 'b13; }
    direct::clear(&mut r2);
    { let value = direct::index(r0?, r1?, FetchMode::Read)?; direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    }
    direct::clear(&mut r2);
    if !ctx.direct_builtin(f, 14) { return None; }
    { let value = Value::Bool(ctx.direct_in_literal(f, ConstId(16), r1?, true)?); direct::set(&mut r5, value); }
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r4, value); }
    'b23: {
    break 'b23;
    }
    'b28: {
    if !(direct::condition(r4.as_ref()?)?) { break 'b28; }
    direct::clear(&mut r4);
    return Some(ctx.direct_const(f, ConstId(19))?);
    }
    direct::clear(&mut r4);
    { let value = ctx.direct_const(f, ConstId(20))?; direct::set(&mut r5, value); }
    { let value = direct::index(r0?, r5.as_ref()?, FetchMode::Isset)?; direct::set(&mut r6, value); }
    'b35: {
    if direct::is_null(r6.as_ref()?) { break 'b35; }
    direct::clear(&mut r6);
    return Some(ctx.direct_const(f, ConstId(20))?);
    }
    direct::clear(&mut r6);
    { let value = ctx.direct_const(f, ConstId(14))?; direct::set(&mut r6, value); }
    { let value = direct::index(r0?, r6.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r7, value); }
    'b40: {
    if !direct::is_null(r7.as_ref()?) { break 'b40; }
    { let value = ctx.direct_const(f, ConstId(21))?; direct::set(&mut r7, value); }
    }
    return Some(direct::take(&mut r7)?);
    return None;
}

// PHP: App\element
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F7.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(2, &RESTARTS_U0_F7, fast_u0_f7_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F8, fast_u0_f8_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F9, fast_u0_f9_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(9, &RESTARTS_U0_F10, fast_u0_f10_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f10::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b9: {    'b6: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        6 => break 'b6,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.move_reg(1, Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.iter_start(2, IterId(5), Reg(4)) { return exit; }
    }
    match ctx.iter_next(3, IterId(5), Reg(2), Target(6)) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.assign_op(4, BinaryOp::Add, (Reg(1), Reg(2)), false) { return exit; }
    if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(6, IterId(5)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 8 }; }
    return ctx.return_at(8, Some(Reg(1)));
    }
    return ctx.return_at(9, None);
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
    let mut r4: Option<Value> = None;
    let mut it5 = Iter::new();
    { let value = Value::Int(0i64); direct::set(&mut r1, value); }
    { let value = direct::copy(r0?); direct::set(&mut r4, value); }
    direct::iter_start(&mut it5, r4.as_ref()?)?;
    'b6: {
    'l3: loop {
    if !direct::iter_next(&mut it5, &mut r2)? { break 'b6; }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    continue 'l3;
    break 'l3; }
    }
    direct::iter_end(&mut it5);
    direct::clear(&mut r4);
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: App\find
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(11, &RESTARTS_U0_F11, fast_u0_f11_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F12, fast_u0_f12_body::<G>); }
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
        Ok(3) => { break 'b3; }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F13, fast_u0_f13_body::<G>); }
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
        Ok(3) => { break 'b3; }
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
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
}

// PHP: first_a8
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F16.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(8, &RESTARTS_U0_F16, fast_u0_f16_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(4, &RESTARTS_U0_F22, fast_u0_f22_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(3, &RESTARTS_U0_F23, fast_u0_f23_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(6, &RESTARTS_U0_F24, fast_u0_f24_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(4, &RESTARTS_U0_F25, fast_u0_f25_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(3, &RESTARTS_U0_F26, fast_u0_f26_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(5, &RESTARTS_U0_F27, fast_u0_f27_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(6, &RESTARTS_U0_F28, fast_u0_f28_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(3, &RESTARTS_U0_F29, fast_u0_f29_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(8, &RESTARTS_U0_F30, fast_u0_f30_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(11, &RESTARTS_U0_F31, fast_u0_f31_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(5, &RESTARTS_U0_F32, fast_u0_f32_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F33, fast_u0_f33_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(4, &RESTARTS_U0_F34, fast_u0_f34_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(3, &RESTARTS_U0_F35, fast_u0_f35_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(5, &RESTARTS_U0_F36, fast_u0_f36_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F38, fast_u0_f38_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(7, &RESTARTS_U0_F39, fast_u0_f39_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(3, &RESTARTS_U0_F40, fast_u0_f40_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F41, fast_u0_f41_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(9, &RESTARTS_U0_F42, fast_u0_f42_body::<G>); }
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
    'b9: {    'b7: {    'b5: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(35)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(1, Reg(3), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(1, MethodSiteId(0), Reg(3), phera_aot_u0_f41::<G>) {
        Ok(2) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(2)) { return exit; }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F48, fast_u0_f48_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(5, &RESTARTS_U0_F49, fast_u0_f49_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F50, fast_u0_f50_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(4, &RESTARTS_U0_F52, fast_u0_f52_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F53, fast_u0_f53_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F54, fast_u0_f54_body::<G>); }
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
    let mut state = resume;
    'dispatch: loop {
    'b700: {    'b698: {    'b697: {    'b695: {    'b692: {    'b691: {    'b690: {    'b689: {    'b687: {    'b684: {    'b681: {    'b678: {    'b676: {    'b673: {    'b672: {    'b669: {    'b666: {    'b665: {    'b662: {    'b659: {    'b658: {    'b654: {    'b651: {    'b650: {    'b644: {    'b643: {    'b639: {    'b636: {    'b635: {    'b633: {    'b630: {    'b629: {    'b627: {    'b624: {    'b623: {    'b621: {    'b618: {    'b617: {    'b615: {    'b613: {    'b612: {    'b611: {    'b610: {    'b608: {    'b605: {    'b604: {    'b603: {    'b602: {    'b600: {    'b597: {    'b594: {    'b591: {    'b589: {    'b586: {    'b585: {    'b583: {    'b580: {    'b579: {    'b577: {    'b576: {    'b575: {    'b573: {    'b570: {    'b569: {    'b567: {    'b563: {    'b561: {    'b558: {    'b557: {    'b556: {    'b555: {    'b554: {    'b553: {    'b552: {    'b550: {    'b547: {    'b546: {    'b545: {    'b544: {    'b542: {    'b539: {    'b538: {    'b536: {    'b535: {    'b534: {    'b532: {    'b529: {    'b528: {    'b527: {    'b526: {    'b524: {    'b523: {    'b521: {    'b518: {    'b517: {    'b516: {    'b515: {    'b513: {    'b510: {    'b509: {    'b508: {    'b507: {    'b506: {    'b503: {    'b500: {    'b499: {    'b498: {    'b497: {    'b496: {    'b493: {    'b491: {    'b490: {    'b489: {    'b488: {    'b487: {    'b485: {    'b482: {    'b481: {    'b479: {    'b476: {    'b475: {    'b473: {    'b472: {    'b471: {    'b469: {    'b466: {    'b465: {    'b462: {    'b459: {    'b458: {    'b455: {    'b452: {    'b451: {    'b450: {    'b449: {    'b447: {    'b444: {    'b443: {    'b441: {    'b440: {    'b439: {    'b437: {    'b434: {    'b433: {    'b432: {    'b431: {    'b430: {    'b428: {    'b425: {    'b424: {    'b421: {    'b420: {    'b419: {    'b418: {    'b415: {    'b414: {    'b412: {    'b411: {    'b410: {    'b409: {    'b407: {    'b406: {    'b404: {    'b403: {    'b402: {    'b401: {    'b399: {    'b396: {    'b395: {    'b394: {    'b393: {    'b391: {    'b388: {    'b387: {    'b386: {    'b385: {    'b383: {    'b380: {    'b379: {    'b378: {    'b377: {    'b375: {    'b372: {    'b371: {    'b370: {    'b369: {    'b368: {    'b365: {    'b362: {    'b361: {    'b360: {    'b359: {    'b358: {    'b355: {    'b352: {    'b351: {    'b350: {    'b349: {    'b348: {    'b345: {    'b342: {    'b341: {    'b338: {    'b337: {    'b336: {    'b335: {    'b332: {    'b331: {    'b328: {    'b327: {    'b326: {    'b325: {    'b322: {    'b319: {    'b318: {    'b317: {    'b316: {    'b314: {    'b311: {    'b310: {    'b309: {    'b308: {    'b306: {    'b303: {    'b302: {    'b299: {    'b298: {    'b297: {    'b296: {    'b295: {    'b293: {    'b290: {    'b288: {    'b287: {    'b286: {    'b284: {    'b281: {    'b280: {    'b278: {    'b277: {    'b276: {    'b274: {    'b273: {    'b271: {    'b270: {    'b269: {    'b267: {    'b264: {    'b263: {    'b262: {    'b261: {    'b259: {    'b258: {    'b257: {    'b256: {    'b254: {    'b251: {    'b250: {    'b249: {    'b247: {    'b244: {    'b243: {    'b242: {    'b240: {    'b237: {    'b236: {    'b235: {    'b233: {    'b230: {    'b229: {    'b228: {    'b226: {    'b223: {    'b222: {    'b221: {    'b220: {    'b218: {    'b215: {    'b214: {    'b213: {    'b212: {    'b211: {    'b208: {    'b205: {    'b204: {    'b203: {    'b202: {    'b201: {    'b198: {    'b197: {    'b195: {    'b194: {    'b192: {    'b189: {    'b188: {    'b186: {    'b181: {    'b180: {    'b178: {    'b173: {    'b172: {    'b170: {    'b165: {    'b162: {    'b161: {    'b159: {    'b155: {    'b152: {    'b151: {    'b147: {    'b144: {    'b143: {    'b140: {    'b137: {    'b136: {    'b133: {    'b130: {    'b129: {    'b127: {    'b124: {    'b123: {    'b119: {    'b116: {    'b115: {    'b111: {    'b108: {    'b107: {    'b103: {    'b100: {    'b99: {    'b97: {    'b93: {    'b90: {    'b89: {    'b84: {    'b81: {    'b80: {    'b77: {    'b74: {    'b73: {    'b70: {    'b67: {    'b66: {    'b63: {    'b60: {    'b59: {    'b56: {    'b52: {    'b50: {    'b47: {    'b46: {    'b44: {    'b41: {    'b40: {    'b25: {    'b22: {    'b21: {    'b18: {    'b15: {    'b14: {    'b12: {    'b8: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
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
        44 => break 'b44,
        46 => break 'b46,
        47 => break 'b47,
        50 => break 'b50,
        52 => break 'b52,
        56 => break 'b56,
        59 => break 'b59,
        60 => break 'b60,
        63 => break 'b63,
        66 => break 'b66,
        67 => break 'b67,
        70 => break 'b70,
        73 => break 'b73,
        74 => break 'b74,
        77 => break 'b77,
        80 => break 'b80,
        81 => break 'b81,
        84 => break 'b84,
        89 => break 'b89,
        90 => break 'b90,
        93 => break 'b93,
        97 => break 'b97,
        99 => break 'b99,
        100 => break 'b100,
        103 => break 'b103,
        107 => break 'b107,
        108 => break 'b108,
        111 => break 'b111,
        115 => break 'b115,
        116 => break 'b116,
        119 => break 'b119,
        123 => break 'b123,
        124 => break 'b124,
        127 => break 'b127,
        129 => break 'b129,
        130 => break 'b130,
        133 => break 'b133,
        136 => break 'b136,
        137 => break 'b137,
        140 => break 'b140,
        143 => break 'b143,
        144 => break 'b144,
        147 => break 'b147,
        151 => break 'b151,
        152 => break 'b152,
        155 => break 'b155,
        159 => break 'b159,
        161 => break 'b161,
        162 => break 'b162,
        165 => break 'b165,
        170 => break 'b170,
        172 => break 'b172,
        173 => break 'b173,
        178 => break 'b178,
        180 => break 'b180,
        181 => break 'b181,
        186 => break 'b186,
        188 => break 'b188,
        189 => break 'b189,
        192 => break 'b192,
        194 => break 'b194,
        195 => break 'b195,
        197 => break 'b197,
        198 => break 'b198,
        201 => break 'b201,
        202 => break 'b202,
        203 => break 'b203,
        204 => break 'b204,
        205 => break 'b205,
        208 => break 'b208,
        211 => break 'b211,
        212 => break 'b212,
        213 => break 'b213,
        214 => break 'b214,
        215 => break 'b215,
        218 => break 'b218,
        220 => break 'b220,
        221 => break 'b221,
        222 => break 'b222,
        223 => break 'b223,
        226 => break 'b226,
        228 => break 'b228,
        229 => break 'b229,
        230 => break 'b230,
        233 => break 'b233,
        235 => break 'b235,
        236 => break 'b236,
        237 => break 'b237,
        240 => break 'b240,
        242 => break 'b242,
        243 => break 'b243,
        244 => break 'b244,
        247 => break 'b247,
        249 => break 'b249,
        250 => break 'b250,
        251 => break 'b251,
        254 => break 'b254,
        256 => break 'b256,
        257 => break 'b257,
        258 => break 'b258,
        259 => break 'b259,
        261 => break 'b261,
        262 => break 'b262,
        263 => break 'b263,
        264 => break 'b264,
        267 => break 'b267,
        269 => break 'b269,
        270 => break 'b270,
        271 => break 'b271,
        273 => break 'b273,
        274 => break 'b274,
        276 => break 'b276,
        277 => break 'b277,
        278 => break 'b278,
        280 => break 'b280,
        281 => break 'b281,
        284 => break 'b284,
        286 => break 'b286,
        287 => break 'b287,
        288 => break 'b288,
        290 => break 'b290,
        293 => break 'b293,
        295 => break 'b295,
        296 => break 'b296,
        297 => break 'b297,
        298 => break 'b298,
        299 => break 'b299,
        302 => break 'b302,
        303 => break 'b303,
        306 => break 'b306,
        308 => break 'b308,
        309 => break 'b309,
        310 => break 'b310,
        311 => break 'b311,
        314 => break 'b314,
        316 => break 'b316,
        317 => break 'b317,
        318 => break 'b318,
        319 => break 'b319,
        322 => break 'b322,
        325 => break 'b325,
        326 => break 'b326,
        327 => break 'b327,
        328 => break 'b328,
        331 => break 'b331,
        332 => break 'b332,
        335 => break 'b335,
        336 => break 'b336,
        337 => break 'b337,
        338 => break 'b338,
        341 => break 'b341,
        342 => break 'b342,
        345 => break 'b345,
        348 => break 'b348,
        349 => break 'b349,
        350 => break 'b350,
        351 => break 'b351,
        352 => break 'b352,
        355 => break 'b355,
        358 => break 'b358,
        359 => break 'b359,
        360 => break 'b360,
        361 => break 'b361,
        362 => break 'b362,
        365 => break 'b365,
        368 => break 'b368,
        369 => break 'b369,
        370 => break 'b370,
        371 => break 'b371,
        372 => break 'b372,
        375 => break 'b375,
        377 => break 'b377,
        378 => break 'b378,
        379 => break 'b379,
        380 => break 'b380,
        383 => break 'b383,
        385 => break 'b385,
        386 => break 'b386,
        387 => break 'b387,
        388 => break 'b388,
        391 => break 'b391,
        393 => break 'b393,
        394 => break 'b394,
        395 => break 'b395,
        396 => break 'b396,
        399 => break 'b399,
        401 => break 'b401,
        402 => break 'b402,
        403 => break 'b403,
        404 => break 'b404,
        406 => break 'b406,
        407 => break 'b407,
        409 => break 'b409,
        410 => break 'b410,
        411 => break 'b411,
        412 => break 'b412,
        414 => break 'b414,
        415 => break 'b415,
        418 => break 'b418,
        419 => break 'b419,
        420 => break 'b420,
        421 => break 'b421,
        424 => break 'b424,
        425 => break 'b425,
        428 => break 'b428,
        430 => break 'b430,
        431 => break 'b431,
        432 => break 'b432,
        433 => break 'b433,
        434 => break 'b434,
        437 => break 'b437,
        439 => break 'b439,
        440 => break 'b440,
        441 => break 'b441,
        443 => break 'b443,
        444 => break 'b444,
        447 => break 'b447,
        449 => break 'b449,
        450 => break 'b450,
        451 => break 'b451,
        452 => break 'b452,
        455 => break 'b455,
        458 => break 'b458,
        459 => break 'b459,
        462 => break 'b462,
        465 => break 'b465,
        466 => break 'b466,
        469 => break 'b469,
        471 => break 'b471,
        472 => break 'b472,
        473 => break 'b473,
        475 => break 'b475,
        476 => break 'b476,
        479 => break 'b479,
        481 => break 'b481,
        482 => break 'b482,
        485 => break 'b485,
        487 => break 'b487,
        488 => break 'b488,
        489 => break 'b489,
        490 => break 'b490,
        491 => break 'b491,
        493 => break 'b493,
        496 => break 'b496,
        497 => break 'b497,
        498 => break 'b498,
        499 => break 'b499,
        500 => break 'b500,
        503 => break 'b503,
        506 => break 'b506,
        507 => break 'b507,
        508 => break 'b508,
        509 => break 'b509,
        510 => break 'b510,
        513 => break 'b513,
        515 => break 'b515,
        516 => break 'b516,
        517 => break 'b517,
        518 => break 'b518,
        521 => break 'b521,
        523 => break 'b523,
        524 => break 'b524,
        526 => break 'b526,
        527 => break 'b527,
        528 => break 'b528,
        529 => break 'b529,
        532 => break 'b532,
        534 => break 'b534,
        535 => break 'b535,
        536 => break 'b536,
        538 => break 'b538,
        539 => break 'b539,
        542 => break 'b542,
        544 => break 'b544,
        545 => break 'b545,
        546 => break 'b546,
        547 => break 'b547,
        550 => break 'b550,
        552 => break 'b552,
        553 => break 'b553,
        554 => break 'b554,
        555 => break 'b555,
        556 => break 'b556,
        557 => break 'b557,
        558 => break 'b558,
        561 => break 'b561,
        563 => break 'b563,
        567 => break 'b567,
        569 => break 'b569,
        570 => break 'b570,
        573 => break 'b573,
        575 => break 'b575,
        576 => break 'b576,
        577 => break 'b577,
        579 => break 'b579,
        580 => break 'b580,
        583 => break 'b583,
        585 => break 'b585,
        586 => break 'b586,
        589 => break 'b589,
        591 => break 'b591,
        594 => break 'b594,
        597 => break 'b597,
        600 => break 'b600,
        602 => break 'b602,
        603 => break 'b603,
        604 => break 'b604,
        605 => break 'b605,
        608 => break 'b608,
        610 => break 'b610,
        611 => break 'b611,
        612 => break 'b612,
        613 => break 'b613,
        615 => break 'b615,
        617 => break 'b617,
        618 => break 'b618,
        621 => break 'b621,
        623 => break 'b623,
        624 => break 'b624,
        627 => break 'b627,
        629 => break 'b629,
        630 => break 'b630,
        633 => break 'b633,
        635 => break 'b635,
        636 => break 'b636,
        639 => break 'b639,
        643 => break 'b643,
        644 => break 'b644,
        650 => break 'b650,
        651 => break 'b651,
        654 => break 'b654,
        658 => break 'b658,
        659 => break 'b659,
        662 => break 'b662,
        665 => break 'b665,
        666 => break 'b666,
        669 => break 'b669,
        672 => break 'b672,
        673 => break 'b673,
        676 => break 'b676,
        678 => break 'b678,
        681 => break 'b681,
        684 => break 'b684,
        687 => break 'b687,
        689 => break 'b689,
        690 => break 'b690,
        691 => break 'b691,
        692 => break 'b692,
        695 => break 'b695,
        697 => break 'b697,
        698 => break 'b698,
        700 => break 'b700,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    match ctx.init_call(0, SymbolId(45)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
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
    if let Err(exit) = ctx.send_take(6, Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(7, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 9 }; }
    if ctx.load_int(Reg(10), 0i64) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.assign_reg(10, Reg(0), Reg(10)) { return exit; }
    break 'b563;
    }
    if let Err(exit) = ctx.load_const(12, Reg(21), ConstId(47)) { return exit; }
    'c13: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(13, Reg(10), value) { return exit; }
            break 'c13;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(13, FunctionId(2), (Reg(21), 1), (false, Reg(10)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(14, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.load_const(16, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(17, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(21), ConstId(47)) { return exit; }
    'c20: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(20, Reg(10), value) { return exit; }
            break 'c20;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(20, FunctionId(1), (Reg(21), 1), (false, Reg(10)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(21, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 23 }; }
    if let Err(exit) = ctx.load_const(23, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(24, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.new_array(26, Reg(10), 7) { return exit; }
    if ctx.load_int(Reg(11), 1i64) { return CompiledExit::Destructors { ip: 28 }; }
    if let Err(exit) = ctx.array_push(28, Reg(10), Reg(11)) { return exit; }
    if let Err(exit) = ctx.load_const(29, Reg(11), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.array_push(30, Reg(10), Reg(11)) { return exit; }
    if let Err(exit) = ctx.load_const(31, Reg(11), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.array_push(32, Reg(10), Reg(11)) { return exit; }
    if ctx.load_bool(Reg(11), true) { return CompiledExit::Destructors { ip: 34 }; }
    if let Err(exit) = ctx.array_push(34, Reg(10), Reg(11)) { return exit; }
    if ctx.load_null(Reg(11)) { return CompiledExit::Destructors { ip: 36 }; }
    if let Err(exit) = ctx.array_push(36, Reg(10), Reg(11)) { return exit; }
    if let Err(exit) = ctx.load_const(37, Reg(11), ConstId(51)) { return exit; }
    if let Err(exit) = ctx.array_push(38, Reg(10), Reg(11)) { return exit; }
    match ctx.new_object(39, SymbolId(49)) {
        Ok(40) => {}
        Ok(41) => { break 'b41; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(40, Reg(11)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(41, Reg(10), Reg(11)) { return exit; }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 43 }; }
    if let Err(exit) = ctx.iter_start(43, IterId(11), Reg(10)) { return exit; }
    }
    match ctx.iter_next(44, IterId(11), Reg(1), Target(52)) {
        Ok(45) => {}
        Ok(52) => { break 'b52; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c45: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(45, Reg(12), value) { return exit; }
            break 'c45;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(45, FunctionId(3), (Reg(1), 1), (true, Reg(12)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(46, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 48 }; }
    if let Err(exit) = ctx.load_const(48, Reg(12), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(49, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Some(exit) = ctx.check_yield(44) { return exit; } state = 44; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(52, IterId(11)) { return exit; }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 54 }; }
    if let Err(exit) = ctx.load_const(54, Reg(12), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(55, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 57 }; }
    if let Err(exit) = ctx.load_const(57, Reg(21), ConstId(52)) { return exit; }
    'c58: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(58, Reg(12), value) { return exit; }
            break 'c58;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(58, FunctionId(4), (Reg(21), 1), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(59, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 61 }; }
    if let Err(exit) = ctx.load_const(61, Reg(12), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(62, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 64 }; }
    if let Err(exit) = ctx.load_const(64, Reg(21), ConstId(53)) { return exit; }
    'c65: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(65, Reg(12), value) { return exit; }
            break 'c65;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(65, FunctionId(4), (Reg(21), 1), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(66, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 68 }; }
    if let Err(exit) = ctx.load_const(68, Reg(12), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(69, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 71 }; }
    if let Err(exit) = ctx.load_const(71, Reg(21), ConstId(54)) { return exit; }
    'c72: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(72, Reg(12), value) { return exit; }
            break 'c72;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(72, FunctionId(4), (Reg(21), 1), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(73, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 75 }; }
    if let Err(exit) = ctx.load_const(75, Reg(12), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(76, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 78 }; }
    if let Err(exit) = ctx.load_const(78, Reg(21), ConstId(32)) { return exit; }
    'c79: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(79, Reg(12), value) { return exit; }
            break 'c79;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(79, FunctionId(4), (Reg(21), 1), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(80, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 82 }; }
    if let Err(exit) = ctx.load_const(82, Reg(12), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(83, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 85 }; }
    if let Err(exit) = ctx.assign_const(85, Reg(2), ConstId(55)) { return exit; }
    if let Err(exit) = ctx.move_reg(86, Reg(21), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(87, Reg(22), ConstId(49)) { return exit; }
    'c88: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            ctx.direct_consume(Reg(22));
            if let Err(exit) = ctx.direct_result(88, Reg(10), value) { return exit; }
            break 'c88;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(88, FunctionId(5), (Reg(21), 2), (false, Reg(10)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(89, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 91 }; }
    if let Err(exit) = ctx.load_const(91, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(92, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 94 }; }
    if let Err(exit) = ctx.move_reg(94, Reg(23), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(95, Reg(24), ConstId(56)) { return exit; }
    'c96: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(24)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(23));
            ctx.direct_consume(Reg(24));
            if let Err(exit) = ctx.direct_result(96, Reg(21), value) { return exit; }
            break 'c96;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(96, FunctionId(5), (Reg(23), 2), (false, Reg(21)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 98 }; }
    if let Err(exit) = ctx.call_native_direct(98, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(99, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 101 }; }
    if let Err(exit) = ctx.load_const(101, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(102, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 104 }; }
    if let Err(exit) = ctx.move_reg(104, Reg(21), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(105, Reg(22), ConstId(57)) { return exit; }
    'c106: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            ctx.direct_consume(Reg(22));
            if let Err(exit) = ctx.direct_result(106, Reg(10), value) { return exit; }
            break 'c106;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(106, FunctionId(5), (Reg(21), 2), (false, Reg(10)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(107, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 109 }; }
    if let Err(exit) = ctx.load_const(109, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(110, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 112 }; }
    if let Err(exit) = ctx.move_reg(112, Reg(21), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(113, Reg(22), ConstId(58)) { return exit; }
    'c114: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            ctx.direct_consume(Reg(22));
            if let Err(exit) = ctx.direct_result(114, Reg(10), value) { return exit; }
            break 'c114;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(114, FunctionId(5), (Reg(21), 2), (false, Reg(10)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(115, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 117 }; }
    if let Err(exit) = ctx.load_const(117, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(118, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 120 }; }
    if let Err(exit) = ctx.move_reg(120, Reg(21), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(121, Reg(22), ConstId(49)) { return exit; }
    'c122: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            ctx.direct_consume(Reg(22));
            if let Err(exit) = ctx.direct_result(122, Reg(10), value) { return exit; }
            break 'c122;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(122, FunctionId(6), (Reg(21), 2), (false, Reg(10)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(123, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 125 }; }
    if let Err(exit) = ctx.load_const(125, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(126, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 128 }; }
    'c128: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 0, phera_aot_u0_f8::<false>) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(128, Reg(10), value) { return exit; }
            break 'c128;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(128, FunctionId(7), (Reg(21), 0), (false, Reg(10)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(129, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 131 }; }
    if let Err(exit) = ctx.load_const(131, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(132, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 134 }; }
    if let Err(exit) = ctx.load_const(134, Reg(21), ConstId(59)) { return exit; }
    'c135: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(135, Reg(10), value) { return exit; }
            break 'c135;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(135, FunctionId(9), (Reg(21), 1), (false, Reg(10)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(136, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 138 }; }
    if let Err(exit) = ctx.load_const(138, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(139, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 141 }; }
    if let Err(exit) = ctx.load_const(141, Reg(21), ConstId(60)) { return exit; }
    'c142: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(142, Reg(10), value) { return exit; }
            break 'c142;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(142, FunctionId(9), (Reg(21), 1), (false, Reg(10)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(143, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 145 }; }
    if let Err(exit) = ctx.load_const(145, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(146, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 148 }; }
    if let Err(exit) = ctx.load_const(148, Reg(21), ConstId(61)) { return exit; }
    if ctx.load_int(Reg(22), 2i64) { return CompiledExit::Destructors { ip: 150 }; }
    'c150: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            ctx.direct_consume(Reg(22));
            if let Err(exit) = ctx.direct_result(150, Reg(10), value) { return exit; }
            break 'c150;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(150, FunctionId(10), (Reg(21), 2), (false, Reg(10)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(151, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 153 }; }
    if let Err(exit) = ctx.load_const(153, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(154, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 156 }; }
    if let Err(exit) = ctx.load_const(156, Reg(23), ConstId(62)) { return exit; }
    if ctx.load_int(Reg(24), 5i64) { return CompiledExit::Destructors { ip: 158 }; }
    'c158: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(24)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(23));
            ctx.direct_consume(Reg(24));
            if let Err(exit) = ctx.direct_result(158, Reg(21), value) { return exit; }
            break 'c158;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(158, FunctionId(10), (Reg(23), 2), (false, Reg(21)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 160 }; }
    if let Err(exit) = ctx.call_native_direct(160, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(161, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 163 }; }
    if let Err(exit) = ctx.load_const(163, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(164, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 166 }; }
    if ctx.load_int(Reg(23), 5i64) { return CompiledExit::Destructors { ip: 167 }; }
    if ctx.load_int(Reg(24), 1i64) { return CompiledExit::Destructors { ip: 168 }; }
    if ctx.load_int(Reg(25), 9i64) { return CompiledExit::Destructors { ip: 169 }; }
    'c169: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(24)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(25)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(23));
            ctx.direct_consume(Reg(24));
            ctx.direct_consume(Reg(25));
            if let Err(exit) = ctx.direct_result(169, Reg(21), value) { return exit; }
            break 'c169;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(169, FunctionId(13), (Reg(23), 3), (false, Reg(21)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 171 }; }
    if let Err(exit) = ctx.call_native_direct(171, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(172, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 174 }; }
    if ctx.load_int(Reg(23), 0i64) { return CompiledExit::Destructors { ip: 175 }; }
    if ctx.load_int(Reg(24), 1i64) { return CompiledExit::Destructors { ip: 176 }; }
    if ctx.load_int(Reg(25), 9i64) { return CompiledExit::Destructors { ip: 177 }; }
    'c177: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(24)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(25)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(23));
            ctx.direct_consume(Reg(24));
            ctx.direct_consume(Reg(25));
            if let Err(exit) = ctx.direct_result(177, Reg(21), value) { return exit; }
            break 'c177;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(177, FunctionId(13), (Reg(23), 3), (false, Reg(21)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 179 }; }
    if let Err(exit) = ctx.call_native_direct(179, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(180, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 182 }; }
    if ctx.load_int(Reg(23), 10i64) { return CompiledExit::Destructors { ip: 183 }; }
    if ctx.load_int(Reg(24), 1i64) { return CompiledExit::Destructors { ip: 184 }; }
    if ctx.load_int(Reg(25), 9i64) { return CompiledExit::Destructors { ip: 185 }; }
    'c185: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 3, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(24)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(25)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(23));
            ctx.direct_consume(Reg(24));
            ctx.direct_consume(Reg(25));
            if let Err(exit) = ctx.direct_result(185, Reg(21), value) { return exit; }
            break 'c185;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(185, FunctionId(13), (Reg(23), 3), (false, Reg(21)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 187 }; }
    if let Err(exit) = ctx.call_native_direct(187, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(188, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 190 }; }
    if let Err(exit) = ctx.load_const(190, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(191, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 193 }; }
    match ctx.new_object(193, SymbolId(38)) {
        Ok(194) => {}
        Ok(195) => { break 'b195; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(194, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(195, Reg(3), Reg(10)) { return exit; }
    match ctx.new_object(196, SymbolId(49)) {
        Ok(197) => {}
        Ok(198) => { break 'b198; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(197, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(198, Reg(4), Reg(10)) { return exit; }
    if let Err(exit) = ctx.load_const(199, Reg(10), ConstId(63)) { return exit; }
    match ctx.call_method_at(200, MethodSiteId(0), Reg(10)) {
        Ok(201) => {}
        Ok(204) => { break 'b204; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(201, Reg(3), NameId(42)) {
        Ok(202) => {}
        Ok(203) => { break 'b203; }
        Ok(204) => { break 'b204; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(202, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(203, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.echo(204, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 206 }; }
    if let Err(exit) = ctx.load_const(206, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(207, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 209 }; }
    if let Err(exit) = ctx.load_const(209, Reg(10), ConstId(58)) { return exit; }
    match ctx.call_method_at(210, MethodSiteId(1), Reg(10)) {
        Ok(211) => {}
        Ok(214) => { break 'b214; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(211, Reg(4), NameId(24)) {
        Ok(212) => {}
        Ok(213) => { break 'b213; }
        Ok(214) => { break 'b214; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(212, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(213, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.echo(214, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 216 }; }
    if let Err(exit) = ctx.load_const(216, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(217, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 219 }; }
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
            if let Err(exit) = ctx.direct_result(219, Reg(10), value) { return exit; }
            break 'b222;
        }
    }
    match ctx.call_method_known(219, MethodSiteId(2), Reg(10), phera_aot_u0_f39::<G>) {
        Ok(220) => {}
        Ok(222) => { break 'b222; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(220, Reg(4), NameId(43)) {
        Ok(221) => {}
        Ok(222) => { break 'b222; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(221, Reg(10), phera_aot_u0_f39::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(222, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 224 }; }
    if let Err(exit) = ctx.load_const(224, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(225, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 227 }; }
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 227, (0, phera_aot_u0_f25::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f25::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(227, Reg(10), value) { return exit; }
            break 'b229;
        }
    }
    match ctx.init_static_call(227, (SymbolId(38), SymbolId(36)), ClassBinding::Explicit) {
        Ok(228) => {}
        Ok(229) => { break 'b229; }
        Ok(230) => { break 'b230; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(228, Reg(10), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(229, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 231 }; }
    if let Err(exit) = ctx.load_const(231, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(232, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 234 }; }
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 234, (0, phera_aot_u0_f25::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f25::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(234, Reg(10), value) { return exit; }
            break 'b236;
        }
    }
    match ctx.init_static_call(234, (SymbolId(49), SymbolId(36)), ClassBinding::Explicit) {
        Ok(235) => {}
        Ok(236) => { break 'b236; }
        Ok(237) => { break 'b237; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(235, Reg(10), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(236, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 238 }; }
    if let Err(exit) = ctx.load_const(238, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(239, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 241 }; }
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 241, (0, phera_aot_u0_f26::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f26::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(241, Reg(10), value) { return exit; }
            break 'b243;
        }
    }
    match ctx.init_static_call(241, (SymbolId(38), SymbolId(58)), ClassBinding::Explicit) {
        Ok(242) => {}
        Ok(243) => { break 'b243; }
        Ok(244) => { break 'b244; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(242, Reg(10), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(243, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 245 }; }
    if let Err(exit) = ctx.load_const(245, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(246, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 248 }; }
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 248, (0, phera_aot_u0_f26::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f26::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(248, Reg(10), value) { return exit; }
            break 'b250;
        }
    }
    match ctx.init_static_call(248, (SymbolId(49), SymbolId(58)), ClassBinding::Explicit) {
        Ok(249) => {}
        Ok(250) => { break 'b250; }
        Ok(251) => { break 'b251; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(249, Reg(10), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(250, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 252 }; }
    if let Err(exit) = ctx.load_const(252, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(253, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 255 }; }
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 255, (1, phera_aot_u0_f27::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(49)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f27::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(255, Reg(10), value) { return exit; }
            break 'b258;
        }
    }
    match ctx.init_static_call(255, (SymbolId(38), SymbolId(59)), ClassBinding::Explicit) {
        Ok(256) => {}
        Ok(257) => { break 'b257; }
        Ok(258) => { break 'b258; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(256, ConstId(49)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(257, Reg(10), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(258, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 260 }; }
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 260, (1, phera_aot_u0_f27::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(20)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f27::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(260, Reg(10), value) { return exit; }
            break 'b263;
        }
    }
    match ctx.init_static_call(260, (SymbolId(38), SymbolId(59)), ClassBinding::Explicit) {
        Ok(261) => {}
        Ok(262) => { break 'b262; }
        Ok(263) => { break 'b263; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(261, ConstId(20)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(262, Reg(10), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(263, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 265 }; }
    if let Err(exit) = ctx.load_const(265, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(266, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 268 }; }
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 268, (1, phera_aot_u0_f28::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(64)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f28::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(268, Reg(21), value) { return exit; }
            break 'b271;
        }
    }
    match ctx.init_static_call(268, (SymbolId(38), SymbolId(60)), ClassBinding::Explicit) {
        Ok(269) => {}
        Ok(270) => { break 'b270; }
        Ok(271) => { break 'b271; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(269, ConstId(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(270, Reg(21), phera_aot_u0_f28::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 272 }; }
    if let Err(exit) = ctx.call_native_direct(272, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(273, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 275 }; }
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 275, (1, phera_aot_u0_f28::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(65)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f28::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(275, Reg(21), value) { return exit; }
            break 'b278;
        }
    }
    match ctx.init_static_call(275, (SymbolId(38), SymbolId(60)), ClassBinding::Explicit) {
        Ok(276) => {}
        Ok(277) => { break 'b277; }
        Ok(278) => { break 'b278; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(276, ConstId(65)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(277, Reg(21), phera_aot_u0_f28::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 279 }; }
    if let Err(exit) = ctx.call_native_direct(279, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(280, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 282 }; }
    if let Err(exit) = ctx.load_const(282, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(283, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 285 }; }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 285, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(285, Reg(10), value) { return exit; }
            break 'b287;
        }
    }
    match ctx.init_static_call(285, (SymbolId(38), SymbolId(61)), ClassBinding::Explicit) {
        Ok(286) => {}
        Ok(287) => { break 'b287; }
        Ok(288) => { break 'b288; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(286, Reg(10), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(287, BuiltinUnary::GetClass, Reg(11), Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 289 }; }
    if let Err(exit) = ctx.echo(289, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 291 }; }
    if let Err(exit) = ctx.load_const(291, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(292, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 294 }; }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 294, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(294, Reg(10), value) { return exit; }
            break 'b296;
        }
    }
    match ctx.init_static_call(294, (SymbolId(38), SymbolId(61)), ClassBinding::Explicit) {
        Ok(295) => {}
        Ok(296) => { break 'b296; }
        Ok(297) => { break 'b297; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(295, Reg(10), phera_aot_u0_f30::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 296, (0, phera_aot_u0_f30::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f30::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(296, Reg(11), value) { return exit; }
            break 'b298;
        }
    }
    match ctx.init_static_call(296, (SymbolId(38), SymbolId(61)), ClassBinding::Explicit) {
        Ok(297) => {}
        Ok(298) => { break 'b298; }
        Ok(299) => { break 'b299; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(297, Reg(11), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.identical(298, Reg(21), (Reg(10), Reg(11)), false) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 300 }; }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 301 }; }
    if let Err(exit) = ctx.call_native_direct(301, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(302, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 304 }; }
    if let Err(exit) = ctx.load_const(304, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(305, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 307 }; }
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
            if let Err(exit) = ctx.direct_result(307, Reg(10), value) { return exit; }
            break 'b310;
        }
    }
    match ctx.call_method_known(307, MethodSiteId(3), Reg(10), phera_aot_u0_f31::<G>) {
        Ok(308) => {}
        Ok(310) => { break 'b310; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(308, Reg(3), NameId(44)) {
        Ok(309) => {}
        Ok(310) => { break 'b310; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(309, Reg(10), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(310, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 312 }; }
    if let Err(exit) = ctx.load_const(312, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(313, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 315 }; }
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
            if let Err(exit) = ctx.direct_result(315, Reg(10), value) { return exit; }
            break 'b318;
        }
    }
    match ctx.call_method_known(315, MethodSiteId(4), Reg(10), phera_aot_u0_f31::<G>) {
        Ok(316) => {}
        Ok(318) => { break 'b318; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(316, Reg(4), NameId(44)) {
        Ok(317) => {}
        Ok(318) => { break 'b318; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(317, Reg(10), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(318, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 320 }; }
    if let Err(exit) = ctx.load_const(320, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(321, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 323 }; }
    if let Err(exit) = ctx.load_const(323, Reg(10), ConstId(66)) { return exit; }
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 1, phera_aot_u0_f32::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f32::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(324, Reg(21), value) { return exit; }
            break 'b328;
        }
    }
    match ctx.call_method_known(324, MethodSiteId(5), Reg(21), phera_aot_u0_f32::<G>) {
        Ok(325) => {}
        Ok(328) => { break 'b328; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(325, Reg(3), NameId(45)) {
        Ok(326) => {}
        Ok(327) => { break 'b327; }
        Ok(328) => { break 'b328; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(326, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(327, Reg(21), phera_aot_u0_f32::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 329 }; }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 330 }; }
    if let Err(exit) = ctx.call_native_direct(330, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(331, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 333 }; }
    if let Err(exit) = ctx.load_const(333, Reg(10), ConstId(56)) { return exit; }
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), &receiver, 1, phera_aot_u0_f32::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f32::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(334, Reg(21), value) { return exit; }
            break 'b338;
        }
    }
    match ctx.call_method_known(334, MethodSiteId(6), Reg(21), phera_aot_u0_f32::<G>) {
        Ok(335) => {}
        Ok(338) => { break 'b338; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(335, Reg(3), NameId(45)) {
        Ok(336) => {}
        Ok(337) => { break 'b337; }
        Ok(338) => { break 'b338; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(336, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(337, Reg(21), phera_aot_u0_f32::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 339 }; }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 340 }; }
    if let Err(exit) = ctx.call_native_direct(340, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(341, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 343 }; }
    if let Err(exit) = ctx.load_const(343, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(344, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 346 }; }
    if let Err(exit) = ctx.load_const(346, Reg(10), ConstId(66)) { return exit; }
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(7), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(347, Reg(10), value) { return exit; }
            break 'b351;
        }
    }
    match ctx.call_method_known(347, MethodSiteId(7), Reg(10), phera_aot_u0_f33::<G>) {
        Ok(348) => {}
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(348, Reg(3), NameId(46)) {
        Ok(349) => {}
        Ok(350) => { break 'b350; }
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(349, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(350, Reg(10), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(351, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 353 }; }
    if let Err(exit) = ctx.load_const(353, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(354, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 356 }; }
    if let Err(exit) = ctx.load_const(356, Reg(10), ConstId(56)) { return exit; }
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(357, Reg(10), value) { return exit; }
            break 'b361;
        }
    }
    match ctx.call_method_known(357, MethodSiteId(8), Reg(10), phera_aot_u0_f33::<G>) {
        Ok(358) => {}
        Ok(361) => { break 'b361; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(358, Reg(3), NameId(46)) {
        Ok(359) => {}
        Ok(360) => { break 'b360; }
        Ok(361) => { break 'b361; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(359, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(360, Reg(10), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(361, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 363 }; }
    if let Err(exit) = ctx.load_const(363, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(364, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 366 }; }
    if let Err(exit) = ctx.load_const(366, Reg(10), ConstId(65)) { return exit; }
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), &receiver, 1, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(367, Reg(10), value) { return exit; }
            break 'b371;
        }
    }
    match ctx.call_method_known(367, MethodSiteId(9), Reg(10), phera_aot_u0_f33::<G>) {
        Ok(368) => {}
        Ok(371) => { break 'b371; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(368, Reg(3), NameId(46)) {
        Ok(369) => {}
        Ok(370) => { break 'b370; }
        Ok(371) => { break 'b371; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(369, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(370, Reg(10), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(371, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 373 }; }
    if let Err(exit) = ctx.load_const(373, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(374, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 376 }; }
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
            if let Err(exit) = ctx.direct_result(376, Reg(10), value) { return exit; }
            break 'b379;
        }
    }
    match ctx.call_method_known(376, MethodSiteId(10), Reg(10), phera_aot_u0_f34::<G>) {
        Ok(377) => {}
        Ok(379) => { break 'b379; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(377, Reg(3), NameId(47)) {
        Ok(378) => {}
        Ok(379) => { break 'b379; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(378, Reg(10), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(379, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 381 }; }
    if let Err(exit) = ctx.load_const(381, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(382, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 384 }; }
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
            if let Err(exit) = ctx.direct_result(384, Reg(10), value) { return exit; }
            break 'b387;
        }
    }
    match ctx.call_method_known(384, MethodSiteId(11), Reg(10), phera_aot_u0_f34::<G>) {
        Ok(385) => {}
        Ok(387) => { break 'b387; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(385, Reg(4), NameId(47)) {
        Ok(386) => {}
        Ok(387) => { break 'b387; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(386, Reg(10), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(387, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 389 }; }
    if let Err(exit) = ctx.load_const(389, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(390, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 392 }; }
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
            if let Err(exit) = ctx.direct_result(392, Reg(10), value) { return exit; }
            break 'b395;
        }
    }
    match ctx.call_method_known(392, MethodSiteId(12), Reg(10), phera_aot_u0_f40::<G>) {
        Ok(393) => {}
        Ok(395) => { break 'b395; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(393, Reg(4), NameId(48)) {
        Ok(394) => {}
        Ok(395) => { break 'b395; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(394, Reg(10), phera_aot_u0_f40::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(395, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 397 }; }
    if let Err(exit) = ctx.load_const(397, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(398, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 400 }; }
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
            if let Err(exit) = ctx.direct_result(400, Reg(21), value) { return exit; }
            break 'b404;
        }
    }
    match ctx.call_method_known(400, MethodSiteId(13), Reg(21), phera_aot_u0_f35::<G>) {
        Ok(401) => {}
        Ok(404) => { break 'b404; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(401, Reg(3), NameId(49)) {
        Ok(402) => {}
        Ok(403) => { break 'b403; }
        Ok(404) => { break 'b404; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(402, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(403, Reg(21), phera_aot_u0_f35::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 405 }; }
    if let Err(exit) = ctx.call_native_direct(405, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(406, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 408 }; }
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
            if let Err(exit) = ctx.direct_result(408, Reg(21), value) { return exit; }
            break 'b412;
        }
    }
    match ctx.call_method_known(408, MethodSiteId(14), Reg(21), phera_aot_u0_f35::<G>) {
        Ok(409) => {}
        Ok(412) => { break 'b412; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(409, Reg(4), NameId(49)) {
        Ok(410) => {}
        Ok(411) => { break 'b411; }
        Ok(412) => { break 'b412; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(410, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(411, Reg(21), phera_aot_u0_f35::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 413 }; }
    if let Err(exit) = ctx.call_native_direct(413, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(414, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 416 }; }
    if let Err(exit) = ctx.load_const(416, Reg(10), ConstId(13)) { return exit; }
    if !G && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(15), &receiver, 1, phera_aot_u0_f35::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f35::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(417, Reg(21), value) { return exit; }
            break 'b421;
        }
    }
    match ctx.call_method_known(417, MethodSiteId(15), Reg(21), phera_aot_u0_f35::<G>) {
        Ok(418) => {}
        Ok(421) => { break 'b421; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(418, Reg(3), NameId(49)) {
        Ok(419) => {}
        Ok(420) => { break 'b420; }
        Ok(421) => { break 'b421; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(419, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(420, Reg(21), phera_aot_u0_f35::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 422 }; }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 423 }; }
    if let Err(exit) = ctx.call_native_direct(423, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(424, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 426 }; }
    if let Err(exit) = ctx.load_const(426, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(427, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 429 }; }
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
            if let Err(exit) = ctx.direct_result(429, Reg(10), value) { return exit; }
            break 'b433;
        }
    }
    match ctx.call_method_known(429, MethodSiteId(16), Reg(10), phera_aot_u0_f36::<G>) {
        Ok(430) => {}
        Ok(433) => { break 'b433; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(430, Reg(3), NameId(50)) {
        Ok(431) => {}
        Ok(432) => { break 'b432; }
        Ok(433) => { break 'b433; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(431, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(432, Reg(10), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(433, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 435 }; }
    if let Err(exit) = ctx.load_const(435, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(436, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 438 }; }
    match ctx.init_method_call(438, Reg(3), NameId(50)) {
        Ok(439) => {}
        Ok(440) => { break 'b440; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(439, SymbolId(3)) {
        Ok(440) => {}
        Ok(441) => { break 'b441; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(440, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(441, Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(442, Reg(10), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(443, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 445 }; }
    if let Err(exit) = ctx.load_const(445, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(446, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 448 }; }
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
            if let Err(exit) = ctx.direct_result(448, Reg(10), value) { return exit; }
            break 'b451;
        }
    }
    match ctx.call_method_known(448, MethodSiteId(17), Reg(10), phera_aot_u0_f22::<G>) {
        Ok(449) => {}
        Ok(451) => { break 'b451; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(449, Reg(3), NameId(51)) {
        Ok(450) => {}
        Ok(451) => { break 'b451; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(450, Reg(10), phera_aot_u0_f22::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(451, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 453 }; }
    if let Err(exit) = ctx.load_const(453, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(454, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 456 }; }
    if let Err(exit) = ctx.load_const(456, Reg(21), ConstId(67)) { return exit; }
    'c457: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(457, Reg(10), value) { return exit; }
            break 'c457;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(457, FunctionId(11), (Reg(21), 1), (false, Reg(10)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(458, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 460 }; }
    if let Err(exit) = ctx.load_const(460, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(461, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 463 }; }
    if let Err(exit) = ctx.load_const(463, Reg(21), ConstId(68)) { return exit; }
    'c464: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(464, Reg(10), value) { return exit; }
            break 'c464;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(464, FunctionId(11), (Reg(21), 1), (false, Reg(10)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(465, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 467 }; }
    if let Err(exit) = ctx.load_const(467, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(468, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 470 }; }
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
            if let Err(exit) = ctx.direct_result(470, Reg(21), value) { return exit; }
            break 'b473;
        }
    }
    match ctx.call_method_known(470, MethodSiteId(18), Reg(21), phera_aot_u0_f23::<G>) {
        Ok(471) => {}
        Ok(473) => { break 'b473; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(471, Reg(3), NameId(52)) {
        Ok(472) => {}
        Ok(473) => { break 'b473; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(472, Reg(21), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 474 }; }
    if let Err(exit) = ctx.call_native_direct(474, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(475, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 477 }; }
    if let Err(exit) = ctx.load_const(477, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(478, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 480 }; }
    'c480: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 1, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(480, Reg(10), value) { return exit; }
            break 'c480;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(480, FunctionId(12), (Reg(3), 1), (true, Reg(10)), phera_aot_u0_f13::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(481, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 483 }; }
    if let Err(exit) = ctx.load_const(483, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(484, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 486 }; }
    match ctx.new_object(486, SymbolId(63)) {
        Ok(487) => {}
        Ok(488) => { break 'b488; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(487, ConstId(69)) { return exit; }
    }
    match ctx.new_object(488, SymbolId(64)) {
        Ok(489) => {}
        Ok(490) => { break 'b490; }
        Ok(491) => { break 'b491; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(489, ConstId(70)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(490, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(491, Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(492, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(493, Reg(5), Reg(10)) { return exit; }
    if let Err(exit) = ctx.load_const(494, Reg(10), ConstId(71)) { return exit; }
    match ctx.call_method_at(495, MethodSiteId(19), Reg(10)) {
        Ok(496) => {}
        Ok(499) => { break 'b499; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(496, Reg(5), NameId(42)) {
        Ok(497) => {}
        Ok(498) => { break 'b498; }
        Ok(499) => { break 'b499; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(497, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(498, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.echo(499, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 501 }; }
    if let Err(exit) = ctx.load_const(501, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(502, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 504 }; }
    if let Err(exit) = ctx.load_const(504, Reg(10), ConstId(72)) { return exit; }
    match ctx.call_method_at(505, MethodSiteId(20), Reg(10)) {
        Ok(506) => {}
        Ok(509) => { break 'b509; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(506, Reg(5), NameId(24)) {
        Ok(507) => {}
        Ok(508) => { break 'b508; }
        Ok(509) => { break 'b509; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(507, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(508, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.echo(509, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 511 }; }
    if let Err(exit) = ctx.load_const(511, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(512, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 514 }; }
    match ctx.call_method_known(514, MethodSiteId(21), Reg(10), phera_aot_u0_f43::<G>) {
        Ok(515) => {}
        Ok(517) => { break 'b517; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(515, Reg(5), NameId(53)) {
        Ok(516) => {}
        Ok(517) => { break 'b517; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(516, Reg(10), phera_aot_u0_f43::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(517, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 519 }; }
    if let Err(exit) = ctx.load_const(519, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(520, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 522 }; }
    match ctx.new_object(522, SymbolId(65)) {
        Ok(523) => {}
        Ok(524) => { break 'b524; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(523, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(524, Reg(6), Reg(10)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(525, Reg(10), value) { return exit; }
            break 'b528;
        }
    }
    match ctx.call_method_known(525, MethodSiteId(22), Reg(10), phera_aot_u0_f48::<G>) {
        Ok(526) => {}
        Ok(528) => { break 'b528; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(526, Reg(6), NameId(8)) {
        Ok(527) => {}
        Ok(528) => { break 'b528; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(527, Reg(10), phera_aot_u0_f48::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(528, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 530 }; }
    if let Err(exit) = ctx.load_const(530, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(531, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 533 }; }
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
            if let Err(exit) = ctx.direct_result(533, Reg(21), value) { return exit; }
            break 'b536;
        }
    }
    match ctx.call_method_known(533, MethodSiteId(23), Reg(21), phera_aot_u0_f49::<G>) {
        Ok(534) => {}
        Ok(536) => { break 'b536; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(534, Reg(6), NameId(54)) {
        Ok(535) => {}
        Ok(536) => { break 'b536; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(535, Reg(21), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 537 }; }
    if let Err(exit) = ctx.call_native_direct(537, SymbolId(52), (Reg(21), 2), Reg(10), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(538, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 540 }; }
    if let Err(exit) = ctx.load_const(540, Reg(10), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(541, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 543 }; }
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
            if let Err(exit) = ctx.direct_result(543, Reg(10), value) { return exit; }
            break 'b546;
        }
    }
    match ctx.call_method_known(543, MethodSiteId(24), Reg(10), phera_aot_u0_f50::<G>) {
        Ok(544) => {}
        Ok(546) => { break 'b546; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(544, Reg(6), NameId(27)) {
        Ok(545) => {}
        Ok(546) => { break 'b546; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(545, Reg(10), phera_aot_u0_f50::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(546, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 548 }; }
    if let Err(exit) = ctx.load_const(548, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(549, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 551 }; }
    match ctx.new_object(551, SymbolId(66)) {
        Ok(552) => {}
        Ok(553) => { break 'b553; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(552, Reg(10)) { return exit; }
    }
    if !G && !RESTARTS_U0_F53.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(25), &receiver, 0, phera_aot_u0_f53::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f53::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(10));
            if let Err(exit) = ctx.direct_result(553, Reg(11), value) { return exit; }
            break 'b557;
        }
    }
    match ctx.call_method_known(553, MethodSiteId(25), Reg(11), phera_aot_u0_f53::<G>) {
        Ok(554) => {}
        Ok(557) => { break 'b557; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(554, Reg(10), NameId(29)) {
        Ok(555) => {}
        Ok(556) => { break 'b556; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 556 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(556, Reg(11), phera_aot_u0_f53::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(557, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 559 }; }
    if let Err(exit) = ctx.load_const(559, Reg(10), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(560, Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 562 }; }
    if let Err(exit) = ctx.inc_dec_local(562, IncDec::PostIncrement, Reg(13), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(563, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(12) { return exit; } state = 12; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(564, Reg(23), ConstId(73)) { return exit; }
    if let Err(exit) = ctx.load_const(565, Reg(24), ConstId(64)) { return exit; }
    'c566: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(24)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(23));
            ctx.direct_consume(Reg(24));
            if let Err(exit) = ctx.direct_result(566, Reg(21), value) { return exit; }
            break 'c566;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(566, FunctionId(6), (Reg(23), 2), (false, Reg(21)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 568 }; }
    if let Err(exit) = ctx.call_native_direct(568, SymbolId(52), (Reg(21), 2), Reg(14), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(569, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 571 }; }
    if let Err(exit) = ctx.load_const(571, Reg(14), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(572, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 574 }; }
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 574, (1, phera_aot_u0_f29::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let Some(a0) = ctx.direct_const(f, ConstId(74)) else { if let Some(this) = this { direct::discard(this); } break 'direct None };
            let value = fast_u0_f29::<G>(ctx, g, this.as_ref(), gc, depth, Some(&a0));
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(574, Reg(21), value) { return exit; }
            break 'b577;
        }
    }
    match ctx.init_static_call(574, (SymbolId(38), SymbolId(67)), ClassBinding::Explicit) {
        Ok(575) => {}
        Ok(576) => { break 'b576; }
        Ok(577) => { break 'b577; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(575, ConstId(74)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(576, Reg(21), phera_aot_u0_f29::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(22), true) { return CompiledExit::Destructors { ip: 578 }; }
    if let Err(exit) = ctx.call_native_direct(578, SymbolId(52), (Reg(21), 2), Reg(14), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(579, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 581 }; }
    if let Err(exit) = ctx.load_const(581, Reg(14), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(582, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 584 }; }
    'c584: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(584, Reg(15), value) { return exit; }
            break 'c584;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(584, FunctionId(8), (Reg(21), 0), (false, Reg(15)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(585, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 587 }; }
    if let Err(exit) = ctx.load_const(587, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(588, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 590 }; }
    break 'b611;
    }
    if let Err(exit) = ctx.instance_of(591, Reg(15), Reg(14), SymbolId(69)) { return exit; }
    match ctx.is_truthy(592, Reg(15)) {
        Ok(true) => { break 'b594; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b610;
    }
    if let Err(exit) = ctx.assign_take(594, Reg(7), Reg(14)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(595, BuiltinUnary::GetClass, Reg(16), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(596, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 598 }; }
    if let Err(exit) = ctx.load_const(598, Reg(16), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(599, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 601 }; }
    match ctx.call_method_at(601, MethodSiteId(26), Reg(16)) {
        Ok(602) => {}
        Ok(604) => { break 'b604; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(602, Reg(7), NameId(55)) {
        Ok(603) => {}
        Ok(604) => { break 'b604; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(603, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.echo(604, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 606 }; }
    if let Err(exit) = ctx.load_const(606, Reg(16), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(607, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 609 }; }
    break 'b611;
    }
    return ctx.interpret_at(610);
    }
    match ctx.init_call(611, SymbolId(70)) {
        Ok(612) => {}
        Ok(613) => { break 'b613; }
        Ok(615) => { break 'b615; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(612, ConstId(75)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(613, ConstId(76)) { return exit; }
    if let Err(exit) = ctx.call_prepared(614, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 616 }; }
    'c616: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(616, Reg(16), value) { return exit; }
            break 'c616;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(616, FunctionId(8), (Reg(21), 0), (false, Reg(16)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(617, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 619 }; }
    if let Err(exit) = ctx.load_const(619, Reg(16), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(620, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 622 }; }
    'c622: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(622, Reg(16), value) { return exit; }
            break 'c622;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(622, FunctionId(8), (Reg(21), 0), (false, Reg(16)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(623, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 625 }; }
    if let Err(exit) = ctx.load_const(625, Reg(16), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(626, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 628 }; }
    'c628: {
    if !G && !RESTARTS_U0_F54.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>) else { break 'direct None };
            fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(628, Reg(16), value) { return exit; }
            break 'c628;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(628, FunctionId(53), (Reg(21), 0), (false, Reg(16)), phera_aot_u0_f54::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(629, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 631 }; }
    if let Err(exit) = ctx.load_const(631, Reg(16), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(632, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 634 }; }
    'c634: {
    if !G && !RESTARTS_U0_F54.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(53), 0, phera_aot_u0_f54::<false>) else { break 'direct None };
            fast_u0_f54::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(634, Reg(16), value) { return exit; }
            break 'c634;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(634, FunctionId(53), (Reg(21), 0), (false, Reg(16)), phera_aot_u0_f54::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(635, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 637 }; }
    if let Err(exit) = ctx.load_const(637, Reg(16), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(638, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 640 }; }
    if let Err(exit) = ctx.assign_const(640, Reg(8), ConstId(59)) { return exit; }
    if ctx.load_int(Reg(17), 1i64) { return CompiledExit::Destructors { ip: 642 }; }
    if let Err(exit) = ctx.make_reference(642, Reg(20), PathId(0)) { return exit; }
    }
    return ctx.interpret_at(643);
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 645 }; }
    if let Err(exit) = ctx.move_reg(645, Reg(18), Reg(9)) { return exit; }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 647 }; }
    if ctx.load_int(Reg(17), 20i64) { return CompiledExit::Destructors { ip: 648 }; }
    if let Err(exit) = ctx.assign_reg(648, Reg(9), Reg(17)) { return exit; }
    'c649: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(649, Reg(17), value) { return exit; }
            break 'c649;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(649, FunctionId(9), (Reg(8), 1), (true, Reg(17)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(650, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 652 }; }
    if let Err(exit) = ctx.load_const(652, Reg(17), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.echo(653, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 655 }; }
    if let Err(exit) = ctx.move_reg(655, Reg(21), Reg(8)) { return exit; }
    if ctx.load_int(Reg(22), 20i64) { return CompiledExit::Destructors { ip: 657 }; }
    'c657: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            ctx.direct_consume(Reg(22));
            if let Err(exit) = ctx.direct_result(657, Reg(17), value) { return exit; }
            break 'c657;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(657, FunctionId(10), (Reg(21), 2), (false, Reg(17)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(658, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 660 }; }
    if let Err(exit) = ctx.load_const(660, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(661, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 663 }; }
    if let Err(exit) = ctx.load_const(663, Reg(21), ConstId(77)) { return exit; }
    'c664: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(664, Reg(17), value) { return exit; }
            break 'c664;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(664, FunctionId(9), (Reg(21), 1), (false, Reg(17)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(665, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 667 }; }
    if let Err(exit) = ctx.load_const(667, Reg(17), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(668, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 670 }; }
    if let Err(exit) = ctx.load_const(670, Reg(21), ConstId(78)) { return exit; }
    'c671: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(21)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(21));
            if let Err(exit) = ctx.direct_result(671, Reg(18), value) { return exit; }
            break 'c671;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(671, FunctionId(9), (Reg(21), 1), (false, Reg(18)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(672, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 674 }; }
    if let Err(exit) = ctx.load_const(674, Reg(18), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(675, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 677 }; }
    break 'b698;
    }
    if let Err(exit) = ctx.instance_of(678, Reg(18), Reg(17), SymbolId(72)) { return exit; }
    match ctx.is_truthy(679, Reg(18)) {
        Ok(true) => { break 'b681; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b697;
    }
    if let Err(exit) = ctx.assign_take(681, Reg(7), Reg(17)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(682, BuiltinUnary::GetClass, Reg(19), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(683, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 685 }; }
    if let Err(exit) = ctx.load_const(685, Reg(19), ConstId(44)) { return exit; }
    if let Err(exit) = ctx.echo(686, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 688 }; }
    match ctx.call_method_at(688, MethodSiteId(27), Reg(19)) {
        Ok(689) => {}
        Ok(691) => { break 'b691; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(689, Reg(7), NameId(55)) {
        Ok(690) => {}
        Ok(691) => { break 'b691; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(690, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.echo(691, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 693 }; }
    if let Err(exit) = ctx.load_const(693, Reg(19), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(694, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 696 }; }
    break 'b698;
    }
    return ctx.interpret_at(697);
    }
    if let Err(exit) = ctx.load_const(698, Reg(19), ConstId(79)) { return exit; }
    if let Err(exit) = ctx.echo(699, Reg(19)) { return exit; }
    }
    return ctx.return_at(700, None);
    }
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
        if let Some(value) = value { return ctx.direct_entered(18, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b18: {    'b15: {    'b14: {    'b13: {    'b12: {    'b8: {    'b4: {    'b0: {
    match state {
        0 => break 'b0,
        4 => break 'b4,
        8 => break 'b8,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        18 => break 'b18,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(6), ConstId(60)) { return exit; }
    if let Err(exit) = ctx.assign_reg(1, Reg(3), Reg(6)) { return exit; }
    if let Err(exit) = ctx.move_reg(2, Reg(7), Reg(2)) { return exit; }
    if let Err(exit) = ctx.iter_start(3, IterId(8), Reg(7)) { return exit; }
    }
    match ctx.iter_next_keyed(4, IterId(8), (Reg(5), Reg(4)), Target(15)) {
        Ok(5) => {}
        Ok(15) => { break 'b15; }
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
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.move_reg(9, Reg(11), Reg(3)) { return exit; }
    if let Err(exit) = ctx.move_reg(10, Reg(12), Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(11, SymbolId(73), (Reg(11), 2), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b14;
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 14 }; }
    }
    if let Some(exit) = ctx.check_yield(4) { return exit; } state = 4; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(15, IterId(8)) { return exit; }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 17 }; }
    return ctx.return_at(17, Some(Reg(3)));
    }
    return ctx.return_at(18, None);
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
    'b15: {
    'l4: loop {
    if !direct::iter_next_keyed(&mut it8, &mut r5, &mut r4)? { break 'b15; }
    'b8: {
    if direct::holds(BinaryOp::Identical, r5.as_ref()?, r0?)? { break 'b8; }
    return None;
    }
    direct::clear(&mut r9);
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r11, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r12, value); }
    { let value = ctx.direct_native(f, SymbolId(73), &[r11.take(), r12.take()])?; direct::set(&mut r3, value); }
    'b14: {
    break 'b14;
    }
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
    (15, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>)),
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
    (56, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f56::<false>, phera_aot_u0_f56::<true>)),
    (57, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f57::<false>, phera_aot_u0_f57::<true>)),
    (58, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f58::<false>, phera_aot_u0_f58::<true>)),
    (59, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f59::<false>, phera_aot_u0_f59::<true>, &RESTARTS_U0_F59)),
];
