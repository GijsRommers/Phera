//! Generated native AOT unit `parity_direct.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, UnaryOp};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b35: {    'b34: {    'b32: {    'b30: {    'b25: {    'b20: {    'b17: {    'b16: {    'b14: {    'b13: {    'b12: {    'b10: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        16 => break 'b16,
        17 => break 'b17,
        20 => break 'b20,
        25 => break 'b25,
        30 => break 'b30,
        32 => break 'b32,
        34 => break 'b34,
        35 => break 'b35,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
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
    return ctx.interpret_at(8);
    }
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(34), (Reg(1), 0), (false, Reg(0)), phera_aot_u0_f35::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 11 }; }
    match ctx.init_call(11, SymbolId(1)) {
        Ok(12) => {}
        Ok(13) => { break 'b13; }
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(12, ConstId(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(13, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 15 }; }
    match ctx.init_call(15, SymbolId(2)) {
        Ok(16) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_constant(16, Reg(0), SymbolId(4)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(17, Reg(1), Reg(0)) { return exit; }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 19 }; }
    'c19: {
    if !G && !RESTARTS_U0_F36.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(35), 1, phera_aot_u0_f36::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f36::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(19, Reg(0), value) { return exit; }
            break 'c19;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(19, FunctionId(35), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f36::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(20, Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(21, Reg(0), SymbolId(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(22, Reg(1), Reg(0)) { return exit; }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 24 }; }
    'c24: {
    if !G && !RESTARTS_U0_F37.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(36), 1, phera_aot_u0_f37::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f37::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(24, Reg(0), value) { return exit; }
            break 'c24;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(24, FunctionId(36), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f37::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(25, Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(26, Reg(0), SymbolId(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(27, Reg(1), Reg(0)) { return exit; }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 29 }; }
    'c29: {
    if !G && !RESTARTS_U0_F38.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(37), 1, phera_aot_u0_f38::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            fast_u0_f38::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(29, Reg(0), value) { return exit; }
            break 'c29;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(29, FunctionId(37), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f38::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(30, Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_prepared(31, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 33 }; }
    match ctx.init_call(33, SymbolId(7)) {
        Ok(34) => {}
        Ok(35) => { break 'b35; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(34, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 36 }; }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 37 }; }
    return ctx.return_at(37, Some(Reg(0)));
}

// PHP: fib
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F1.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(9, &RESTARTS_U0_F1, fast_u0_f1_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f1::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b9: {    'b7: {    'b5: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.compare_int_branch(0, BinaryOp::Less, Reg(0), 2i32) {
        Ok(false) => { break 'b3; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(1, Some(Reg(0)));
    }
    break 'b3;
    }
    if let Err(exit) = ctx.binary_int(3, BinaryOp::Subtract, Reg(4), Reg(0), 1i32) { return exit; }
    'c4: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(4));
            if let Err(exit) = ctx.direct_result(4, Reg(1), value) { return exit; }
            break 'c4;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(4, FunctionId(0), (Reg(4), 1), (false, Reg(1)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_int(5, BinaryOp::Subtract, Reg(4), Reg(0), 2i32) { return exit; }
    'c6: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(4));
            if let Err(exit) = ctx.direct_result(6, Reg(2), value) { return exit; }
            break 'c6;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(6, FunctionId(0), (Reg(4), 1), (false, Reg(2)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(7, BinaryOp::Add, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(8, Some(Reg(1)));
    }
    return ctx.return_at(9, None);
}

pub(crate) static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: fib (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r4: Option<Value> = None;
    'b3: {
    if !direct::holds(BinaryOp::Less, r0?, &Value::Int(2i64))? { break 'b3; }
    return Some(direct::copy(r0?));
    }
    { let value = direct::binary(BinaryOp::Subtract, r0?, &Value::Int(1i64))?; direct::set(&mut r4, value); }
    if RESTARTS_U0_F1.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>)?; let value = fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r4.as_ref()?))?; direct::clear(&mut r4); direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0?, &Value::Int(2i64))?; direct::set(&mut r4, value); }
    if RESTARTS_U0_F1.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>)?; let value = fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r4.as_ref()?))?; direct::clear(&mut r4); direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: add
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F2.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(2, &RESTARTS_U0_F2, fast_u0_f2_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f2::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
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
    if let Err(exit) = ctx.binary_op(0, BinaryOp::Add, Reg(2), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(1, Some(Reg(2)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: add (direct form)
#[inline]
pub fn fast_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F2.give_up(); return None; }
    let value = fast_u0_f2_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    { let value = direct::binary(BinaryOp::Add, r0?, r1?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: half
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f3::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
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
    if let Err(exit) = ctx.binary_int(0, BinaryOp::Divide, Reg(1), Reg(0), 2i32) { return exit; }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: half (direct form)
#[inline]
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
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    { let value = direct::binary(BinaryOp::Divide, r0.as_ref()?, &Value::Int(2i64))?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: widen
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(1, &RESTARTS_U0_F4, fast_u0_f4_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f4::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(1, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.return_at(0, Some(Reg(0)));
    }
    return ctx.return_at(1, None);
}

pub(crate) static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: widen (direct form)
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
    { let mut value = direct::copy(r0?); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: label
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f5::<G>(ctx, f, this.get(), called, depth, l0.get(), ctx.direct_copy(Reg(1)), ctx.direct_copy(Reg(2)));
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b10: {    'b8: {    'b6: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        6 => break 'b6,
        8 => break 'b8,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(1), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(1)) { return exit; }
    }
    match ctx.receive_default(2, Reg(2), Target(4)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(2)) { return CompiledExit::Destructors { ip: 4 }; }
    }
    if let Err(exit) = ctx.concat(4, Reg(3), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_path(5, Reg(4), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(6, Reg(4)) {
        Ok(false) => { break 'b8; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(7, Reg(4), ConstId(3)) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(3), Reg(3), Reg(4)) { return exit; }
    return ctx.return_at(9, Some(Reg(3)));
    }
    return ctx.return_at(10, None);
}

pub(crate) static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: label (direct form)
#[inline]
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = a2;
    if let Some(value) = r2.as_mut() { if !ctx.direct_param(f, 2, value) { return None; } }
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    'b2: {
    if r1.is_some() { break 'b2; }
    { let value = ctx.direct_const(f, ConstId(1))?; direct::set(&mut r1, value); }
    }
    'b4: {
    if r2.is_some() { break 'b4; }
    { let value = Value::Null; direct::set(&mut r2, value); }
    }
    { let value = direct::binary(BinaryOp::Concat, r0?, r1.as_ref()?)?; direct::set(&mut r3, value); }
    { let value = r2.as_ref().map_or(Value::Null, direct::copy); direct::set(&mut r4, value); }
    'b8: {
    if !direct::is_null(r4.as_ref()?) { break 'b8; }
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r4, value); }
    }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: divide
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(4, &RESTARTS_U0_F6, fast_u0_f6_body::<G>); }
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
    if let Err(exit) = ctx.move_reg(0, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(4), Reg(1)) { return exit; }
    'c2: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            ctx.direct_consume(Reg(4));
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'c2;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(6), (Reg(3), 2), (false, Reg(2)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    return ctx.return_at(3, Some(Reg(2)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: divide (direct form)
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
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = direct::copy(r0?); direct::set(&mut r3, value); }
    { let value = direct::copy(r1?); direct::set(&mut r4, value); }
    if RESTARTS_U0_F7.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r3.as_ref()?), Some(r4.as_ref()?))?; direct::clear(&mut r3); direct::clear(&mut r4); direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: intdiv_like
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
    if let Err(exit) = ctx.binary_op(0, BinaryOp::Modulo, Reg(2), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(1, Some(Reg(2)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: intdiv_like (direct form)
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
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    { let value = direct::binary(BinaryOp::Modulo, r0?, r1?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: outer_divide
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F8.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(5, &RESTARTS_U0_F8, fast_u0_f8_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f8::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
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
    if let Err(exit) = ctx.move_reg(0, Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(5), Reg(1)) { return exit; }
    'c2: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(4));
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'c2;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(5), (Reg(4), 2), (false, Reg(2)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_int(3, BinaryOp::Add, Reg(2), Reg(2), 1i32) { return exit; }
    return ctx.return_at(4, Some(Reg(2)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F8: Restarts = Restarts::new();

// PHP: outer_divide (direct form)
#[inline]
pub fn fast_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F8.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F8.give_up(); return None; }
    let value = fast_u0_f8_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F8.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f8_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    { let value = direct::copy(r0?); direct::set(&mut r4, value); }
    { let value = direct::copy(r1?); direct::set(&mut r5, value); }
    if RESTARTS_U0_F6.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r4.as_ref()?), Some(r5.as_ref()?))?; direct::clear(&mut r4); direct::clear(&mut r5); direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: depth
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F9.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(9, &RESTARTS_U0_F9, fast_u0_f9_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f9::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b9: {    'b7: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.compare_int_branch(0, BinaryOp::Identical, Reg(0), 0i32) {
        Ok(false) => { break 'b4; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.return_at(2, Some(Reg(1)));
    }
    break 'b4;
    }
    if ctx.load_int(Reg(2), 1i64) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.binary_int(5, BinaryOp::Subtract, Reg(5), Reg(0), 1i32) { return exit; }
    'c6: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 1, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(6, Reg(3), value) { return exit; }
            break 'c6;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(6, FunctionId(8), (Reg(5), 1), (false, Reg(3)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(7, BinaryOp::Add, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(8, Some(Reg(2)));
    }
    return ctx.return_at(9, None);
}

pub(crate) static RESTARTS_U0_F9: Restarts = Restarts::new();

// PHP: depth (direct form)
#[inline]
pub fn fast_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F9.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F9.give_up(); return None; }
    let value = fast_u0_f9_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F9.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f9_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r5: Option<Value> = None;
    'b4: {
    if !direct::holds(BinaryOp::Identical, r0?, &Value::Int(0i64))? { break 'b4; }
    { let mut value = Value::Int(0i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = Value::Int(1i64); direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0?, &Value::Int(1i64))?; direct::set(&mut r5, value); }
    if RESTARTS_U0_F9.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(8), 1, phera_aot_u0_f9::<false>)?; let value = fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r5.as_ref()?))?; direct::clear(&mut r5); direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: overflow
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F10.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(2, &RESTARTS_U0_F10, fast_u0_f10_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f10::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if let Err(exit) = ctx.binary_int(0, BinaryOp::Add, Reg(1), Reg(0), 1i32) { return exit; }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: overflow (direct form)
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
    { let value = direct::binary(BinaryOp::Add, r0?, &Value::Int(1i64))?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(4)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: {initializer}
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_int(Reg(0), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Shape::__construct
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F13.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(1, &RESTARTS_U0_F13, fast_u0_f13_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f13::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(1, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    return ctx.return_at(1, None);
}

pub(crate) static RESTARTS_U0_F13: Restarts = Restarts::new();

// PHP: Shape::__construct (direct form)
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
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    return Some(Value::Null);
    return None;
}

// PHP: Shape::name
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F14.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F14, fast_u0_f14_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f14::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F14: Restarts = Restarts::new();

// PHP: Shape::name (direct form)
#[inline]
pub fn fast_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F14.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F14.give_up(); return None; }
    let value = fast_u0_f14_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F14.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f14_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shape::describe
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f15::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(11, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b11: {    'b9: {    'b8: {    'b7: {    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(0), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(0), ConstId(5)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(2, Reg(2), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(1), Reg(0), Reg(2)) { return exit; }
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f14::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f14::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(4, Reg(3), value) { return exit; }
            break 'b9;
        }
    }
    match ctx.call_method_known(4, MethodSiteId(0), Reg(3), phera_aot_u0_f14::<G>) {
        Ok(5) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(5, Reg(2)) { return exit; }
    match ctx.init_method_call(6, Reg(2), NameId(4)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 8 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(3), phera_aot_u0_f14::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(9, Reg(1), Reg(1), Reg(3)) { return exit; }
    return ctx.return_at(10, Some(Reg(1)));
    }
    return ctx.return_at(11, None);
}

pub(crate) static RESTARTS_U0_F15: Restarts = Restarts::new();

// PHP: Shape::describe (direct form)
#[inline]
pub fn fast_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F15.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F15.give_up(); return None; }
    let value = fast_u0_f15_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F15.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f15_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    'b2: {
    if r0.is_some() { break 'b2; }
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set(&mut r0, value); }
    }
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    'b9: {
    if RESTARTS_U0_F14.off() { return None; }
    { let receiver = r2.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f14::<false>)?; let value = fast_u0_f14::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b9;
    }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r3.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shape::has
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F16.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(5, &RESTARTS_U0_F16, fast_u0_f16_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f16::<G>(ctx, f, this.get(), called, depth, l0.get());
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

pub(crate) static RESTARTS_U0_F16: Restarts = Restarts::new();

// PHP: Shape::has (direct form)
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

// PHP: Shape::get
pub fn phera_aot_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f17::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get(), ctx.direct_copy(Reg(2)));
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b5: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(2), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(2)) { return CompiledExit::Destructors { ip: 2 }; }
    }
    if let Err(exit) = ctx.fetch_path(2, Reg(6), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(3, Reg(6)) {
        Ok(false) => { break 'b5; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(4, Reg(6), Reg(2)) { return exit; }
    }
    return ctx.return_at(5, Some(Reg(6)));
    }
    return ctx.return_at(6, None);
}

pub(crate) static RESTARTS_U0_F17: Restarts = Restarts::new();

// PHP: Shape::get (direct form)
#[inline]
pub fn fast_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F17.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F17.give_up(); return None; }
    let value = fast_u0_f17_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F17.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f17_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = a2;
    let mut r6: Option<Value> = None;
    'b2: {
    if r2.is_some() { break 'b2; }
    { let value = Value::Null; direct::set(&mut r2, value); }
    }
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r0?, r1?], true)?; direct::set(&mut r6, value); }
    'b5: {
    if !direct::is_null(r6.as_ref()?) { break 'b5; }
    { let value = direct::copy(r2.as_ref()?); direct::set(&mut r6, value); }
    }
    return Some(direct::take(&mut r6)?);
    return None;
}

// PHP: Shape::enabled
pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F18.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(15, &RESTARTS_U0_F18, fast_u0_f18_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f18::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(15, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b15: {    'b14: {    'b11: {    'b7: {    'b5: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        7 => break 'b7,
        11 => break 'b11,
        14 => break 'b14,
        15 => break 'b15,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_bool(Reg(1), false) { return CompiledExit::Destructors { ip: 1 }; }
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f16::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f16::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(1, Reg(3), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(1, MethodSiteId(0), Reg(3), phera_aot_u0_f16::<G>) {
        Ok(2) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(2)) { return exit; }
    match ctx.init_method_call(3, Reg(2), NameId(12)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(3), phera_aot_u0_f16::<G>) { return exit; }
    }
    if let Err(exit) = ctx.cast(7, CastKind::Bool, Reg(3), Reg(3)) { return exit; }
    match ctx.is_truthy(8, Reg(3)) {
        Ok(false) => { break 'b14; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(9, Reg(5), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(10, Reg(6), PathId(0), FetchMode::Empty) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 12 }; }
    match ctx.is_truthy(12, Reg(6)) {
        Ok(false) => { break 'b14; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(1), true) { return CompiledExit::Destructors { ip: 14 }; }
    }
    return ctx.return_at(14, Some(Reg(1)));
    }
    return ctx.return_at(15, None);
}

pub(crate) static RESTARTS_U0_F18: Restarts = Restarts::new();

// PHP: Shape::enabled (direct form)
#[inline]
pub fn fast_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F18.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F18.give_up(); return None; }
    let value = fast_u0_f18_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F18.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f18_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    { let value = Value::Bool(false); direct::set(&mut r1, value); }
    'b7: {
    if RESTARTS_U0_F16.off() { return None; }
    { let receiver = r2.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f16::<false>)?; let value = fast_u0_f16::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r0?))?; direct::set(&mut r3, value); }
    break 'b7;
    }
    { let value = direct::cast(CastKind::Bool, r3.as_ref()?)?; direct::set(&mut r3, value); }
    'b14: {
    if !(direct::condition(r3.as_ref()?)?) { break 'b14; }
    { let value = direct::copy(r0?); direct::set(&mut r5, value); }
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r5.as_ref()?], true)?; direct::set(&mut r6, value); }
    direct::clear(&mut r5);
    if !(direct::condition(r6.as_ref()?)?) { break 'b14; }
    { let value = Value::Bool(true); direct::set(&mut r1, value); }
    }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shape::count
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F19.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F19, fast_u0_f19_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f19::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F19: Restarts = Restarts::new();

// PHP: Shape::count (direct form)
#[inline]
pub fn fast_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F19.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F19.give_up(); return None; }
    let value = fast_u0_f19_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F19.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f19_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shape::unit
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F20.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F20, fast_u0_f20_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f20::<G>(ctx, f, this.get(), called, depth);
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
    if ctx.load_int(Reg(0), 2i64) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F20: Restarts = Restarts::new();

// PHP: Shape::unit (direct form)
#[inline]
pub fn fast_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F20.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F20.give_up(); return None; }
    let value = fast_u0_f20_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F20.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f20_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    { let mut value = Value::Int(2i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shape::both
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F21.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(9, &RESTARTS_U0_F21, fast_u0_f21_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f21::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b9: {    'b7: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 0, (0, phera_aot_u0_f20::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f20::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(0), value) { return exit; }
            break 'b2;
        }
    }
    match ctx.init_static_call(0, (SymbolId(12), SymbolId(13)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(1, Reg(0), phera_aot_u0_f20::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f19::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f19::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(2, MethodSiteId(0), Reg(2), phera_aot_u0_f19::<G>) {
        Ok(3) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(3, Reg(1)) { return exit; }
    match ctx.init_method_call(4, Reg(1), NameId(13)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 6 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(2), phera_aot_u0_f19::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(7, BinaryOp::Add, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(8, Some(Reg(0)));
    }
    return ctx.return_at(9, None);
}

pub(crate) static RESTARTS_U0_F21: Restarts = Restarts::new();

// PHP: Shape::both (direct form)
#[inline]
pub fn fast_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F21.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F21.give_up(); return None; }
    let value = fast_u0_f21_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F21.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f21_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    if RESTARTS_U0_F20.off() { return None; }
    { let (g, how, gc) = ctx.direct_static(f, 0, (0, phera_aot_u0_f20::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f20::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    'b7: {
    if RESTARTS_U0_F19.off() { return None; }
    { let receiver = r1.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f19::<false>)?; let value = fast_u0_f19::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b7;
    }
    { let value = direct::binary(BinaryOp::Add, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Square::name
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
    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F22: Restarts = Restarts::new();

// PHP: Square::name (direct form)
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
    let mut r0: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(9))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Square::parentName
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
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 0, (0, phera_aot_u0_f14::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f14::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(0), value) { return exit; }
            break 'b2;
        }
    }
    match ctx.init_static_call(0, (SymbolId(14), SymbolId(15)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(1, Reg(0), phera_aot_u0_f14::<G>) { return exit; }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F23: Restarts = Restarts::new();

// PHP: Square::parentName (direct form)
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
    if RESTARTS_U0_F14.off() { return None; }
    { let (g, how, gc) = ctx.direct_static(f, 0, (0, phera_aot_u0_f14::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f14::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Untyped::value
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F24.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F24, fast_u0_f24_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f24::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F24: Restarts = Restarts::new();

// PHP: Untyped::value (direct form)
#[inline]
pub fn fast_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F24.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F24.give_up(); return None; }
    let value = fast_u0_f24_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F24.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f24_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: Dies::__construct
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F25.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(1, &RESTARTS_U0_F25, fast_u0_f25_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f25::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(1, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    return ctx.return_at(1, None);
}

pub(crate) static RESTARTS_U0_F25: Restarts = Restarts::new();

// PHP: Dies::__construct (direct form)
#[inline]
pub fn fast_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F25.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F25.give_up(); return None; }
    let value = fast_u0_f25_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F25.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f25_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    return Some(Value::Null);
    return None;
}

// PHP: Dies::tag
pub fn phera_aot_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F26.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F26, fast_u0_f26_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f26::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F26: Restarts = Restarts::new();

// PHP: Dies::tag (direct form)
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
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Dies::__destruct
pub fn phera_aot_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b8: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(10)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(3, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(4, Reg(0), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(5, Reg(1), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.echo(7, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 9 }; }
    return ctx.return_at(9, None);
}

// PHP: Named::label
pub fn phera_aot_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
}

// PHP: Named::title
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b8: {    'b6: {    'b5: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(12)) { return exit; }
    match ctx.call_method_at(1, MethodSiteId(0), Reg(2)) {
        Ok(2) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    match ctx.init_method_call(3, Reg(1), NameId(16)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 5 }; }
    }
    if let Err(exit) = ctx.call_prepared(5, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.concat(6, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(7, Some(Reg(0)));
    }
    return ctx.return_at(8, None);
}

// PHP: First::label
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F30.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F30, fast_u0_f30_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f30::<G>(ctx, f, this.get(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(13)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F30: Restarts = Restarts::new();

// PHP: First::label (direct form)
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
    { let mut value = ctx.direct_const(f, ConstId(13))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Second::label
pub fn phera_aot_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F31.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F31, fast_u0_f31_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f31::<G>(ctx, f, this.get(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(14)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F31: Restarts = Restarts::new();

// PHP: Second::label (direct form)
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
    { let mut value = ctx.direct_const(f, ConstId(14))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(15)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Keyed::keyType
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F33.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F33, fast_u0_f33_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f33::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F33: Restarts = Restarts::new();

// PHP: Keyed::keyType (direct form)
#[inline]
pub fn fast_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F33.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F33.give_up(); return None; }
    let value = fast_u0_f33_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F33.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f33_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(16)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: run
pub fn phera_aot_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b511: {    'b509: {    'b507: {    'b504: {    'b503: {    'b502: {    'b501: {    'b499: {    'b498: {    'b497: {    'b495: {    'b492: {    'b491: {    'b490: {    'b489: {    'b487: {    'b486: {    'b485: {    'b483: {    'b480: {    'b479: {    'b475: {    'b472: {    'b471: {    'b470: {    'b469: {    'b466: {    'b459: {    'b458: {    'b455: {    'b454: {    'b451: {    'b448: {    'b447: {    'b443: {    'b440: {    'b437: {    'b434: {    'b431: {    'b429: {    'b428: {    'b427: {    'b426: {    'b422: {    'b419: {    'b410: {    'b409: {    'b406: {    'b405: {    'b402: {    'b399: {    'b398: {    'b395: {    'b393: {    'b390: {    'b389: {    'b387: {    'b384: {    'b383: {    'b380: {    'b378: {    'b377: {    'b376: {    'b375: {    'b373: {    'b370: {    'b368: {    'b367: {    'b366: {    'b365: {    'b363: {    'b362: {    'b361: {    'b360: {    'b358: {    'b355: {    'b352: {    'b349: {    'b347: {    'b344: {    'b343: {    'b340: {    'b337: {    'b336: {    'b333: {    'b332: {    'b329: {    'b327: {    'b325: {    'b324: {    'b323: {    'b317: {    'b315: {    'b314: {    'b310: {    'b307: {    'b306: {    'b305: {    'b304: {    'b302: {    'b299: {    'b298: {    'b297: {    'b296: {    'b294: {    'b291: {    'b290: {    'b289: {    'b288: {    'b286: {    'b283: {    'b280: {    'b277: {    'b275: {    'b272: {    'b271: {    'b268: {    'b267: {    'b265: {    'b262: {    'b261: {    'b260: {    'b259: {    'b257: {    'b254: {    'b251: {    'b248: {    'b246: {    'b243: {    'b242: {    'b238: {    'b235: {    'b234: {    'b230: {    'b228: {    'b225: {    'b224: {    'b223: {    'b221: {    'b218: {    'b217: {    'b216: {    'b215: {    'b213: {    'b211: {    'b208: {    'b207: {    'b204: {    'b203: {    'b202: {    'b201: {    'b198: {    'b197: {    'b194: {    'b193: {    'b192: {    'b191: {    'b188: {    'b187: {    'b184: {    'b183: {    'b182: {    'b181: {    'b178: {    'b175: {    'b174: {    'b171: {    'b169: {    'b168: {    'b167: {    'b163: {    'b160: {    'b159: {    'b156: {    'b155: {    'b154: {    'b149: {    'b146: {    'b145: {    'b143: {    'b142: {    'b141: {    'b137: {    'b134: {    'b133: {    'b130: {    'b129: {    'b128: {    'b127: {    'b124: {    'b121: {    'b120: {    'b117: {    'b116: {    'b115: {    'b114: {    'b111: {    'b108: {    'b107: {    'b106: {    'b105: {    'b104: {    'b101: {    'b98: {    'b97: {    'b96: {    'b95: {    'b93: {    'b90: {    'b89: {    'b88: {    'b87: {    'b85: {    'b82: {    'b81: {    'b80: {    'b79: {    'b77: {    'b74: {    'b73: {    'b72: {    'b71: {    'b70: {    'b66: {    'b65: {    'b64: {    'b62: {    'b61: {    'b60: {    'b58: {    'b55: {    'b54: {    'b49: {    'b46: {    'b45: {    'b41: {    'b38: {    'b37: {    'b34: {    'b32: {    'b31: {    'b30: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b14: {    'b11: {    'b10: {    'b6: {    'b3: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        14 => break 'b14,
        17 => break 'b17,
        18 => break 'b18,
        21 => break 'b21,
        24 => break 'b24,
        25 => break 'b25,
        28 => break 'b28,
        30 => break 'b30,
        31 => break 'b31,
        32 => break 'b32,
        34 => break 'b34,
        37 => break 'b37,
        38 => break 'b38,
        41 => break 'b41,
        45 => break 'b45,
        46 => break 'b46,
        49 => break 'b49,
        54 => break 'b54,
        55 => break 'b55,
        58 => break 'b58,
        60 => break 'b60,
        61 => break 'b61,
        62 => break 'b62,
        64 => break 'b64,
        65 => break 'b65,
        66 => break 'b66,
        70 => break 'b70,
        71 => break 'b71,
        72 => break 'b72,
        73 => break 'b73,
        74 => break 'b74,
        77 => break 'b77,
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
        104 => break 'b104,
        105 => break 'b105,
        106 => break 'b106,
        107 => break 'b107,
        108 => break 'b108,
        111 => break 'b111,
        114 => break 'b114,
        115 => break 'b115,
        116 => break 'b116,
        117 => break 'b117,
        120 => break 'b120,
        121 => break 'b121,
        124 => break 'b124,
        127 => break 'b127,
        128 => break 'b128,
        129 => break 'b129,
        130 => break 'b130,
        133 => break 'b133,
        134 => break 'b134,
        137 => break 'b137,
        141 => break 'b141,
        142 => break 'b142,
        143 => break 'b143,
        145 => break 'b145,
        146 => break 'b146,
        149 => break 'b149,
        154 => break 'b154,
        155 => break 'b155,
        156 => break 'b156,
        159 => break 'b159,
        160 => break 'b160,
        163 => break 'b163,
        167 => break 'b167,
        168 => break 'b168,
        169 => break 'b169,
        171 => break 'b171,
        174 => break 'b174,
        175 => break 'b175,
        178 => break 'b178,
        181 => break 'b181,
        182 => break 'b182,
        183 => break 'b183,
        184 => break 'b184,
        187 => break 'b187,
        188 => break 'b188,
        191 => break 'b191,
        192 => break 'b192,
        193 => break 'b193,
        194 => break 'b194,
        197 => break 'b197,
        198 => break 'b198,
        201 => break 'b201,
        202 => break 'b202,
        203 => break 'b203,
        204 => break 'b204,
        207 => break 'b207,
        208 => break 'b208,
        211 => break 'b211,
        213 => break 'b213,
        215 => break 'b215,
        216 => break 'b216,
        217 => break 'b217,
        218 => break 'b218,
        221 => break 'b221,
        223 => break 'b223,
        224 => break 'b224,
        225 => break 'b225,
        228 => break 'b228,
        230 => break 'b230,
        234 => break 'b234,
        235 => break 'b235,
        238 => break 'b238,
        242 => break 'b242,
        243 => break 'b243,
        246 => break 'b246,
        248 => break 'b248,
        251 => break 'b251,
        254 => break 'b254,
        257 => break 'b257,
        259 => break 'b259,
        260 => break 'b260,
        261 => break 'b261,
        262 => break 'b262,
        265 => break 'b265,
        267 => break 'b267,
        268 => break 'b268,
        271 => break 'b271,
        272 => break 'b272,
        275 => break 'b275,
        277 => break 'b277,
        280 => break 'b280,
        283 => break 'b283,
        286 => break 'b286,
        288 => break 'b288,
        289 => break 'b289,
        290 => break 'b290,
        291 => break 'b291,
        294 => break 'b294,
        296 => break 'b296,
        297 => break 'b297,
        298 => break 'b298,
        299 => break 'b299,
        302 => break 'b302,
        304 => break 'b304,
        305 => break 'b305,
        306 => break 'b306,
        307 => break 'b307,
        310 => break 'b310,
        314 => break 'b314,
        315 => break 'b315,
        317 => break 'b317,
        323 => break 'b323,
        324 => break 'b324,
        325 => break 'b325,
        327 => break 'b327,
        329 => break 'b329,
        332 => break 'b332,
        333 => break 'b333,
        336 => break 'b336,
        337 => break 'b337,
        340 => break 'b340,
        343 => break 'b343,
        344 => break 'b344,
        347 => break 'b347,
        349 => break 'b349,
        352 => break 'b352,
        355 => break 'b355,
        358 => break 'b358,
        360 => break 'b360,
        361 => break 'b361,
        362 => break 'b362,
        363 => break 'b363,
        365 => break 'b365,
        366 => break 'b366,
        367 => break 'b367,
        368 => break 'b368,
        370 => break 'b370,
        373 => break 'b373,
        375 => break 'b375,
        376 => break 'b376,
        377 => break 'b377,
        378 => break 'b378,
        380 => break 'b380,
        383 => break 'b383,
        384 => break 'b384,
        387 => break 'b387,
        389 => break 'b389,
        390 => break 'b390,
        393 => break 'b393,
        395 => break 'b395,
        398 => break 'b398,
        399 => break 'b399,
        402 => break 'b402,
        405 => break 'b405,
        406 => break 'b406,
        409 => break 'b409,
        410 => break 'b410,
        419 => break 'b419,
        422 => break 'b422,
        426 => break 'b426,
        427 => break 'b427,
        428 => break 'b428,
        429 => break 'b429,
        431 => break 'b431,
        434 => break 'b434,
        437 => break 'b437,
        440 => break 'b440,
        443 => break 'b443,
        447 => break 'b447,
        448 => break 'b448,
        451 => break 'b451,
        454 => break 'b454,
        455 => break 'b455,
        458 => break 'b458,
        459 => break 'b459,
        466 => break 'b466,
        469 => break 'b469,
        470 => break 'b470,
        471 => break 'b471,
        472 => break 'b472,
        475 => break 'b475,
        479 => break 'b479,
        480 => break 'b480,
        483 => break 'b483,
        485 => break 'b485,
        486 => break 'b486,
        487 => break 'b487,
        489 => break 'b489,
        490 => break 'b490,
        491 => break 'b491,
        492 => break 'b492,
        495 => break 'b495,
        497 => break 'b497,
        498 => break 'b498,
        499 => break 'b499,
        501 => break 'b501,
        502 => break 'b502,
        503 => break 'b503,
        504 => break 'b504,
        507 => break 'b507,
        509 => break 'b509,
        511 => break 'b511,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(33), 20i64) { return CompiledExit::Destructors { ip: 1 }; }
    'c1: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(1, Reg(12), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(0), (Reg(33), 1), (false, Reg(12)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(2, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 4 }; }
    if let Err(exit) = ctx.load_const(4, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(5, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 7 }; }
    if ctx.load_int(Reg(33), 2i64) { return CompiledExit::Destructors { ip: 8 }; }
    if ctx.load_int(Reg(34), 3i64) { return CompiledExit::Destructors { ip: 9 }; }
    'c9: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(9, Reg(12), value) { return exit; }
            break 'c9;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(1), (Reg(33), 2), (false, Reg(12)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(10, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.load_const(12, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(13, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.load_const(15, Reg(33), ConstId(18)) { return exit; }
    'c16: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(16, Reg(12), value) { return exit; }
            break 'c16;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(16, FunctionId(2), (Reg(33), 1), (false, Reg(12)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(17, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 22 }; }
    if ctx.load_int(Reg(33), 7i64) { return CompiledExit::Destructors { ip: 23 }; }
    'c23: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(23, Reg(12), value) { return exit; }
            break 'c23;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(23, FunctionId(3), (Reg(33), 1), (false, Reg(12)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(24, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(27, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 29 }; }
    match ctx.init_call(29, SymbolId(2)) {
        Ok(30) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(33), 7i64) { return CompiledExit::Destructors { ip: 31 }; }
    }
    'c31: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(31, Reg(12), value) { return exit; }
            break 'c31;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(31, FunctionId(3), (Reg(33), 1), (false, Reg(12)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(32, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared(33, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 35 }; }
    if let Err(exit) = ctx.load_const(35, Reg(33), ConstId(19)) { return exit; }
    'c36: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), None, None)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(36, Reg(12), value) { return exit; }
            break 'c36;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(36, FunctionId(4), (Reg(33), 1), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(37, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 39 }; }
    if let Err(exit) = ctx.load_const(39, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(40, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 42 }; }
    if let Err(exit) = ctx.load_const(42, Reg(33), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.load_const(43, Reg(34), ConstId(21)) { return exit; }
    'c44: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 2, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(a1), None)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(44, Reg(12), value) { return exit; }
            break 'c44;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(44, FunctionId(4), (Reg(33), 2), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(45, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 47 }; }
    if let Err(exit) = ctx.load_const(47, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(48, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 50 }; }
    if let Err(exit) = ctx.load_const(50, Reg(33), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.load_const(51, Reg(34), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.load_const(52, Reg(35), ConstId(24)) { return exit; }
    'c53: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 3, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(35)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(a1), Some(a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            ctx.direct_consume(Reg(35));
            if let Err(exit) = ctx.direct_result(53, Reg(12), value) { return exit; }
            break 'c53;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(53, FunctionId(4), (Reg(33), 3), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(54, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 56 }; }
    if let Err(exit) = ctx.load_const(56, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(57, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 59 }; }
    match ctx.new_object(59, SymbolId(20)) {
        Ok(60) => {}
        Ok(61) => { break 'b61; }
        Ok(62) => { break 'b62; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(60, ConstId(25)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(61, Reg(12), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(62, Reg(0), Reg(12)) { return exit; }
    match ctx.new_object(63, SymbolId(21)) {
        Ok(64) => {}
        Ok(65) => { break 'b65; }
        Ok(66) => { break 'b66; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(64, ConstId(26)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(65, Reg(12), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(66, Reg(1), Reg(12)) { return exit; }
    if ctx.load_int(Reg(12), 0i64) { return CompiledExit::Destructors { ip: 68 }; }
    if let Err(exit) = ctx.assign_reg(68, Reg(2), Reg(12)) { return exit; }
    break 'b230;
    }
    match ctx.call_method_at(70, MethodSiteId(0), Reg(12)) {
        Ok(71) => {}
        Ok(73) => { break 'b73; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(71, Reg(0), NameId(4)) {
        Ok(72) => {}
        Ok(73) => { break 'b73; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(72, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.echo(73, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 75 }; }
    if let Err(exit) = ctx.load_const(75, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(76, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 78 }; }
    match ctx.call_method_at(78, MethodSiteId(1), Reg(12)) {
        Ok(79) => {}
        Ok(81) => { break 'b81; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(79, Reg(1), NameId(4)) {
        Ok(80) => {}
        Ok(81) => { break 'b81; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(80, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.echo(81, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 83 }; }
    if let Err(exit) = ctx.load_const(83, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(84, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 86 }; }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(86, Reg(12), value) { return exit; }
            break 'b89;
        }
    }
    match ctx.call_method_known(86, MethodSiteId(2), Reg(12), phera_aot_u0_f23::<G>) {
        Ok(87) => {}
        Ok(89) => { break 'b89; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(87, Reg(1), NameId(30)) {
        Ok(88) => {}
        Ok(89) => { break 'b89; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(88, Reg(12), phera_aot_u0_f23::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(89, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 91 }; }
    if let Err(exit) = ctx.load_const(91, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(92, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 94 }; }
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f15::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f15::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, None);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(94, Reg(12), value) { return exit; }
            break 'b97;
        }
    }
    match ctx.call_method_known(94, MethodSiteId(3), Reg(12), phera_aot_u0_f15::<G>) {
        Ok(95) => {}
        Ok(97) => { break 'b97; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(95, Reg(0), NameId(31)) {
        Ok(96) => {}
        Ok(97) => { break 'b97; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(96, Reg(12), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(97, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 99 }; }
    if let Err(exit) = ctx.load_const(99, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(100, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 102 }; }
    if let Err(exit) = ctx.load_const(102, Reg(12), ConstId(26)) { return exit; }
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 1, phera_aot_u0_f15::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f15::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(103, Reg(12), value) { return exit; }
            break 'b107;
        }
    }
    match ctx.call_method_known(103, MethodSiteId(4), Reg(12), phera_aot_u0_f15::<G>) {
        Ok(104) => {}
        Ok(107) => { break 'b107; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(104, Reg(1), NameId(31)) {
        Ok(105) => {}
        Ok(106) => { break 'b106; }
        Ok(107) => { break 'b107; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(105, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(106, Reg(12), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(107, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 109 }; }
    if let Err(exit) = ctx.load_const(109, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(110, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 112 }; }
    if let Err(exit) = ctx.load_const(112, Reg(12), ConstId(19)) { return exit; }
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 1, phera_aot_u0_f16::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f16::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(113, Reg(33), value) { return exit; }
            break 'b117;
        }
    }
    match ctx.call_method_known(113, MethodSiteId(5), Reg(33), phera_aot_u0_f16::<G>) {
        Ok(114) => {}
        Ok(117) => { break 'b117; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(114, Reg(0), NameId(12)) {
        Ok(115) => {}
        Ok(116) => { break 'b116; }
        Ok(117) => { break 'b117; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(115, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(116, Reg(33), phera_aot_u0_f16::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 118 }; }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 119 }; }
    if let Err(exit) = ctx.call_native_direct(119, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(120, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 122 }; }
    if let Err(exit) = ctx.load_const(122, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(123, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 125 }; }
    if let Err(exit) = ctx.load_const(125, Reg(12), ConstId(27)) { return exit; }
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), &receiver, 1, phera_aot_u0_f16::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f16::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(126, Reg(33), value) { return exit; }
            break 'b130;
        }
    }
    match ctx.call_method_known(126, MethodSiteId(6), Reg(33), phera_aot_u0_f16::<G>) {
        Ok(127) => {}
        Ok(130) => { break 'b130; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(127, Reg(0), NameId(12)) {
        Ok(128) => {}
        Ok(129) => { break 'b129; }
        Ok(130) => { break 'b130; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(128, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(129, Reg(33), phera_aot_u0_f16::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 131 }; }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 132 }; }
    if let Err(exit) = ctx.call_native_direct(132, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(133, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 135 }; }
    if let Err(exit) = ctx.load_const(135, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(136, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 138 }; }
    if let Err(exit) = ctx.load_const(138, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(139, Reg(36), ConstId(28)) { return exit; }
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(7), &receiver, 2, phera_aot_u0_f17::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(36)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f17::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1), None);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(140, Reg(12), value) { return exit; }
            break 'b145;
        }
    }
    match ctx.call_method_known(140, MethodSiteId(7), Reg(12), phera_aot_u0_f17::<G>) {
        Ok(141) => {}
        Ok(145) => { break 'b145; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(141, Reg(0), NameId(32)) {
        Ok(142) => {}
        Ok(143) => { break 'b143; }
        Ok(145) => { break 'b145; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(142, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(143, Reg(36)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(144, Reg(12), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(145, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 147 }; }
    if let Err(exit) = ctx.load_const(147, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(148, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 150 }; }
    if let Err(exit) = ctx.load_const(150, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(151, Reg(37), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.load_const(152, Reg(38), ConstId(30)) { return exit; }
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), &receiver, 3, phera_aot_u0_f17::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(37)) else { direct::discard(receiver); break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(38)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f17::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(a2));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(153, Reg(12), value) { return exit; }
            break 'b159;
        }
    }
    match ctx.call_method_known(153, MethodSiteId(8), Reg(12), phera_aot_u0_f17::<G>) {
        Ok(154) => {}
        Ok(159) => { break 'b159; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(154, Reg(0), NameId(32)) {
        Ok(155) => {}
        Ok(156) => { break 'b156; }
        Ok(159) => { break 'b159; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(155, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(156, Reg(37)) { return exit; }
    if let Err(exit) = ctx.send_value(157, Reg(38)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(158, Reg(12), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(159, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 161 }; }
    if let Err(exit) = ctx.load_const(161, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(162, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 164 }; }
    if let Err(exit) = ctx.load_const(164, Reg(12), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.load_const(165, Reg(39), ConstId(29)) { return exit; }
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), &receiver, 2, phera_aot_u0_f17::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(39)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f17::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1), None);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(166, Reg(33), value) { return exit; }
            break 'b171;
        }
    }
    match ctx.call_method_known(166, MethodSiteId(9), Reg(33), phera_aot_u0_f17::<G>) {
        Ok(167) => {}
        Ok(171) => { break 'b171; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(167, Reg(0), NameId(32)) {
        Ok(168) => {}
        Ok(169) => { break 'b169; }
        Ok(171) => { break 'b171; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(168, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(169, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(170, Reg(33), phera_aot_u0_f17::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 172 }; }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 173 }; }
    if let Err(exit) = ctx.call_native_direct(173, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(174, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 176 }; }
    if let Err(exit) = ctx.load_const(176, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(177, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 179 }; }
    if let Err(exit) = ctx.load_const(179, Reg(12), ConstId(19)) { return exit; }
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(10), &receiver, 1, phera_aot_u0_f18::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f18::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(180, Reg(33), value) { return exit; }
            break 'b184;
        }
    }
    match ctx.call_method_known(180, MethodSiteId(10), Reg(33), phera_aot_u0_f18::<G>) {
        Ok(181) => {}
        Ok(184) => { break 'b184; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(181, Reg(0), NameId(33)) {
        Ok(182) => {}
        Ok(183) => { break 'b183; }
        Ok(184) => { break 'b184; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(182, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(183, Reg(33), phera_aot_u0_f18::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 185 }; }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 186 }; }
    if let Err(exit) = ctx.call_native_direct(186, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(187, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 189 }; }
    if let Err(exit) = ctx.load_const(189, Reg(12), ConstId(20)) { return exit; }
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(11), &receiver, 1, phera_aot_u0_f18::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f18::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(190, Reg(33), value) { return exit; }
            break 'b194;
        }
    }
    match ctx.call_method_known(190, MethodSiteId(11), Reg(33), phera_aot_u0_f18::<G>) {
        Ok(191) => {}
        Ok(194) => { break 'b194; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(191, Reg(0), NameId(33)) {
        Ok(192) => {}
        Ok(193) => { break 'b193; }
        Ok(194) => { break 'b194; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(192, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(193, Reg(33), phera_aot_u0_f18::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 195 }; }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 196 }; }
    if let Err(exit) = ctx.call_native_direct(196, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(197, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 199 }; }
    if let Err(exit) = ctx.load_const(199, Reg(12), ConstId(22)) { return exit; }
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(12), &receiver, 1, phera_aot_u0_f18::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f18::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(200, Reg(33), value) { return exit; }
            break 'b204;
        }
    }
    match ctx.call_method_known(200, MethodSiteId(12), Reg(33), phera_aot_u0_f18::<G>) {
        Ok(201) => {}
        Ok(204) => { break 'b204; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(201, Reg(0), NameId(33)) {
        Ok(202) => {}
        Ok(203) => { break 'b203; }
        Ok(204) => { break 'b204; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(202, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(203, Reg(33), phera_aot_u0_f18::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 205 }; }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 206 }; }
    if let Err(exit) = ctx.call_native_direct(206, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(207, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 209 }; }
    if let Err(exit) = ctx.load_const(209, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(210, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 212 }; }
    if let Err(exit) = ctx.assign_path_from_local(212, PathId(0), Reg(2), Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 214 }; }
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(13), &receiver, 0, phera_aot_u0_f21::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f21::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(214, Reg(12), value) { return exit; }
            break 'b217;
        }
    }
    match ctx.call_method_known(214, MethodSiteId(13), Reg(12), phera_aot_u0_f21::<G>) {
        Ok(215) => {}
        Ok(217) => { break 'b217; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(215, Reg(0), NameId(34)) {
        Ok(216) => {}
        Ok(217) => { break 'b217; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(216, Reg(12), phera_aot_u0_f21::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(217, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 219 }; }
    if let Err(exit) = ctx.load_const(219, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(220, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 222 }; }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 222, (0, phera_aot_u0_f20::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f20::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(222, Reg(12), value) { return exit; }
            break 'b224;
        }
    }
    match ctx.init_static_call(222, (SymbolId(20), SymbolId(13)), ClassBinding::Explicit) {
        Ok(223) => {}
        Ok(224) => { break 'b224; }
        Ok(225) => { break 'b225; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(223, Reg(12), phera_aot_u0_f20::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(224, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 226 }; }
    if let Err(exit) = ctx.load_const(226, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(227, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 229 }; }
    if let Err(exit) = ctx.inc_dec_local(229, IncDec::PostIncrement, Reg(13), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(230, BinaryOp::Less, Reg(2), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(70) { return exit; } state = 70; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(231, Reg(33), ConstId(32)) { return exit; }
    if ctx.load_int(Reg(34), 5i64) { return CompiledExit::Destructors { ip: 233 }; }
    'c233: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(233, Reg(14), value) { return exit; }
            break 'c233;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(233, FunctionId(1), (Reg(33), 2), (false, Reg(14)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(234, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 236 }; }
    if let Err(exit) = ctx.load_const(236, Reg(14), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(237, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 239 }; }
    if let Err(exit) = ctx.load_const(239, Reg(33), ConstId(33)) { return exit; }
    if ctx.load_int(Reg(34), 5i64) { return CompiledExit::Destructors { ip: 241 }; }
    'c241: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(241, Reg(15), value) { return exit; }
            break 'c241;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(241, FunctionId(1), (Reg(33), 2), (false, Reg(15)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(242, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 244 }; }
    if let Err(exit) = ctx.load_const(244, Reg(15), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(245, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 247 }; }
    break 'b268;
    }
    if let Err(exit) = ctx.instance_of(248, Reg(15), Reg(14), SymbolId(23)) { return exit; }
    match ctx.is_truthy(249, Reg(15)) {
        Ok(true) => { break 'b251; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b267;
    }
    if let Err(exit) = ctx.assign_take(251, Reg(3), Reg(14)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(252, BuiltinUnary::GetClass, Reg(16), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(253, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 255 }; }
    if let Err(exit) = ctx.load_const(255, Reg(16), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(256, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 258 }; }
    match ctx.call_method_at(258, MethodSiteId(14), Reg(16)) {
        Ok(259) => {}
        Ok(261) => { break 'b261; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(259, Reg(3), NameId(35)) {
        Ok(260) => {}
        Ok(261) => { break 'b261; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(260, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.echo(261, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 263 }; }
    if let Err(exit) = ctx.load_const(263, Reg(16), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(264, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 266 }; }
    break 'b268;
    }
    return ctx.interpret_at(267);
    }
    if ctx.load_int(Reg(33), 7i64) { return CompiledExit::Destructors { ip: 269 }; }
    if ctx.load_int(Reg(34), 0i64) { return CompiledExit::Destructors { ip: 270 }; }
    'c270: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(270, Reg(17), value) { return exit; }
            break 'c270;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(270, FunctionId(7), (Reg(33), 2), (false, Reg(17)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(271, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 273 }; }
    if let Err(exit) = ctx.load_const(273, Reg(17), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(274, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 276 }; }
    break 'b333;
    }
    if let Err(exit) = ctx.instance_of(277, Reg(17), Reg(16), SymbolId(25)) { return exit; }
    match ctx.is_truthy(278, Reg(17)) {
        Ok(true) => { break 'b280; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b332;
    }
    if let Err(exit) = ctx.assign_take(280, Reg(3), Reg(16)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(281, BuiltinUnary::GetClass, Reg(18), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(282, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 284 }; }
    if let Err(exit) = ctx.load_const(284, Reg(18), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(285, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 287 }; }
    match ctx.call_method_at(287, MethodSiteId(15), Reg(18)) {
        Ok(288) => {}
        Ok(290) => { break 'b290; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(288, Reg(3), NameId(36)) {
        Ok(289) => {}
        Ok(290) => { break 'b290; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(289, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(290, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 292 }; }
    if let Err(exit) = ctx.load_const(292, Reg(18), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(293, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 295 }; }
    match ctx.call_method_at(295, MethodSiteId(16), Reg(18)) {
        Ok(296) => {}
        Ok(298) => { break 'b298; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(296, Reg(3), NameId(35)) {
        Ok(297) => {}
        Ok(298) => { break 'b298; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(297, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(298, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 300 }; }
    if let Err(exit) = ctx.load_const(300, Reg(18), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(301, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 303 }; }
    match ctx.call_method_at(303, MethodSiteId(17), Reg(18)) {
        Ok(304) => {}
        Ok(306) => { break 'b306; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(304, Reg(3), NameId(37)) {
        Ok(305) => {}
        Ok(306) => { break 'b306; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(305, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(306, IterId(19), Reg(18)) { return exit; }
    }
    match ctx.iter_next(307, IterId(19), Reg(4), Target(329)) {
        Ok(308) => {}
        Ok(329) => { break 'b329; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(308, Reg(20), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(309, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 311 }; }
    if let Err(exit) = ctx.load_const(311, Reg(20), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(312, Reg(21), (Reg(4), Reg(20)), PathId(1), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(313, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(314, phera_bytecode::RegisterSet { first: Reg(20), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(315, Reg(20), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.echo(316, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 318 }; }
    if let Err(exit) = ctx.load_const(318, Reg(20), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(319, Reg(21), (Reg(4), Reg(20)), PathId(2), FetchMode::Quiet) { return exit; }
    match ctx.is_null(320, Reg(21)) {
        Ok(false) => { break 'b323; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(321, Reg(22), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.move_reg(322, Reg(21), Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(323, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(324, phera_bytecode::RegisterSet { first: Reg(20), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(325, Reg(20), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(326, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 328 }; }
    if let Some(exit) = ctx.check_yield(307) { return exit; } state = 307; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(329, IterId(19)) { return exit; }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 331 }; }
    break 'b333;
    }
    return ctx.interpret_at(332);
    }
    if ctx.load_int(Reg(33), 7i64) { return CompiledExit::Destructors { ip: 334 }; }
    if ctx.load_int(Reg(34), 3i64) { return CompiledExit::Destructors { ip: 335 }; }
    'c335: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(335, Reg(20), value) { return exit; }
            break 'c335;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(335, FunctionId(7), (Reg(33), 2), (false, Reg(20)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(336, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 338 }; }
    if let Err(exit) = ctx.load_const(338, Reg(20), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(339, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 341 }; }
    if ctx.load_int(Reg(33), 1i64) { return CompiledExit::Destructors { ip: 342 }; }
    'c342: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), None)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(342, Reg(21), value) { return exit; }
            break 'c342;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(342, FunctionId(1), (Reg(33), 1), (false, Reg(21)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(343, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 345 }; }
    if let Err(exit) = ctx.load_const(345, Reg(21), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(346, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 348 }; }
    break 'b361;
    }
    if let Err(exit) = ctx.instance_of(349, Reg(21), Reg(20), SymbolId(26)) { return exit; }
    match ctx.is_truthy(350, Reg(21)) {
        Ok(true) => { break 'b352; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b360;
    }
    if let Err(exit) = ctx.assign_take(352, Reg(3), Reg(20)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(353, BuiltinUnary::GetClass, Reg(22), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(354, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 356 }; }
    if let Err(exit) = ctx.load_const(356, Reg(22), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(357, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 359 }; }
    break 'b361;
    }
    return ctx.interpret_at(360);
    }
    match ctx.new_object(361, SymbolId(27)) {
        Ok(362) => {}
        Ok(363) => { break 'b363; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(362, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(363, Reg(5), Reg(22)) { return exit; }
    match ctx.init_call(364, SymbolId(2)) {
        Ok(365) => {}
        Ok(366) => { break 'b366; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(18), &receiver, 0, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(365, Reg(23), value) { return exit; }
            break 'b368;
        }
    }
    match ctx.call_method_known(365, MethodSiteId(18), Reg(23), phera_aot_u0_f24::<G>) {
        Ok(366) => {}
        Ok(368) => { break 'b368; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(366, Reg(5), NameId(14)) {
        Ok(367) => {}
        Ok(368) => { break 'b368; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(367, Reg(23), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(368, Reg(23)) { return exit; }
    if let Err(exit) = ctx.call_prepared(369, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 371 }; }
    if let Err(exit) = ctx.load_const(371, Reg(23), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(372, (Reg(5), Reg(23)), PathId(3), false) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 374 }; }
    match ctx.init_call(374, SymbolId(2)) {
        Ok(375) => {}
        Ok(376) => { break 'b376; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(19), &receiver, 0, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(375, Reg(23), value) { return exit; }
            break 'b378;
        }
    }
    match ctx.call_method_known(375, MethodSiteId(19), Reg(23), phera_aot_u0_f24::<G>) {
        Ok(376) => {}
        Ok(378) => { break 'b378; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(376, Reg(5), NameId(14)) {
        Ok(377) => {}
        Ok(378) => { break 'b378; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(377, Reg(23), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(378, Reg(23)) { return exit; }
    if let Err(exit) = ctx.call_prepared(379, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 381 }; }
    if ctx.load_int(Reg(33), 300i64) { return CompiledExit::Destructors { ip: 382 }; }
    'c382: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 1, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(382, Reg(23), value) { return exit; }
            break 'c382;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(382, FunctionId(8), (Reg(33), 1), (false, Reg(23)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(383, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 385 }; }
    if let Err(exit) = ctx.load_const(385, Reg(23), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(386, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 388 }; }
    match ctx.init_call(388, SymbolId(2)) {
        Ok(389) => {}
        Ok(390) => { break 'b390; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_constant(389, Reg(23), SymbolId(29)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(390, Reg(33), Reg(23)) { return exit; }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 392 }; }
    'c392: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(392, Reg(23), value) { return exit; }
            break 'c392;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(392, FunctionId(9), (Reg(33), 1), (false, Reg(23)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(393, Reg(23)) { return exit; }
    if let Err(exit) = ctx.call_prepared(394, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 396 }; }
    if ctx.load_int(Reg(33), 41i64) { return CompiledExit::Destructors { ip: 397 }; }
    'c397: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            if let Err(exit) = ctx.direct_result(397, Reg(23), value) { return exit; }
            break 'c397;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(397, FunctionId(9), (Reg(33), 1), (false, Reg(23)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(398, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 400 }; }
    if let Err(exit) = ctx.load_const(400, Reg(23), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(401, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 403 }; }
    if let Err(exit) = ctx.new_array(403, Reg(23), 2) { return exit; }
    match ctx.new_object(404, SymbolId(30)) {
        Ok(405) => {}
        Ok(406) => { break 'b406; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(405, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(406, Reg(23), Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 408 }; }
    match ctx.new_object(408, SymbolId(31)) {
        Ok(409) => {}
        Ok(410) => { break 'b410; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(409, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(410, Reg(23), Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 412 }; }
    if let Err(exit) = ctx.assign_take(412, Reg(6), Reg(23)) { return exit; }
    if ctx.load_int(Reg(23), 0i64) { return CompiledExit::Destructors { ip: 414 }; }
    if let Err(exit) = ctx.assign_reg(414, Reg(7), Reg(23)) { return exit; }
    if let Err(exit) = ctx.assign_const(415, Reg(8), ConstId(3)) { return exit; }
    if ctx.load_int(Reg(23), 0i64) { return CompiledExit::Destructors { ip: 417 }; }
    if let Err(exit) = ctx.assign_reg(417, Reg(2), Reg(23)) { return exit; }
    break 'b431;
    }
    if let Err(exit) = ctx.load_const(419, Reg(33), ConstId(32)) { return exit; }
    if let Err(exit) = ctx.move_reg(420, Reg(34), Reg(2)) { return exit; }
    'c421: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(421, Reg(23), value) { return exit; }
            break 'c421;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(421, FunctionId(1), (Reg(33), 2), (false, Reg(23)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_op(422, BinaryOp::Add, (Reg(7), Reg(23)), true) { return exit; }
    if let Err(exit) = ctx.binary_int(423, BinaryOp::Modulo, Reg(23), Reg(2), 2i32) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(424, Reg(24), (Reg(6), Reg(23)), PathId(4), FetchMode::Read) { return exit; }
    match ctx.call_method_known(425, MethodSiteId(20), Reg(25), phera_aot_u0_f29::<G>) {
        Ok(426) => {}
        Ok(429) => { break 'b429; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(426, Reg(24), NameId(38)) {
        Ok(427) => {}
        Ok(428) => { break 'b428; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 428 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(428, Reg(25), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(429, Reg(8), Reg(25)) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(430, IncDec::PostIncrement, Reg(26), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(431, BinaryOp::Less, Reg(2), 600i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(419) { return exit; } state = 419; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(432, Reg(27), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(433, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 435 }; }
    if let Err(exit) = ctx.load_const(435, Reg(27), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(436, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 438 }; }
    if let Err(exit) = ctx.move_reg(438, Reg(27), Reg(8)) { return exit; }
    if let Err(exit) = ctx.echo(439, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 441 }; }
    if let Err(exit) = ctx.load_const(441, Reg(27), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(442, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 444 }; }
    if ctx.load_int(Reg(33), 1i64) { return CompiledExit::Destructors { ip: 445 }; }
    if ctx.load_int(Reg(34), 2i64) { return CompiledExit::Destructors { ip: 446 }; }
    'c446: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(33)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(34)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(33));
            ctx.direct_consume(Reg(34));
            if let Err(exit) = ctx.direct_result(446, Reg(27), value) { return exit; }
            break 'c446;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(446, FunctionId(1), (Reg(33), 2), (false, Reg(27)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(447, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 449 }; }
    if let Err(exit) = ctx.load_const(449, Reg(27), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(450, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 452 }; }
    if let Err(exit) = ctx.new_array(452, Reg(27), 2) { return exit; }
    match ctx.new_object(453, SymbolId(32)) {
        Ok(454) => {}
        Ok(455) => { break 'b455; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(454, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(455, Reg(27), Reg(28)) { return exit; }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 457 }; }
    match ctx.new_object(457, SymbolId(33)) {
        Ok(458) => {}
        Ok(459) => { break 'b459; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(458, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(459, Reg(27), Reg(28)) { return exit; }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 461 }; }
    if let Err(exit) = ctx.assign_take(461, Reg(9), Reg(27)) { return exit; }
    if let Err(exit) = ctx.assign_const(462, Reg(10), ConstId(40)) { return exit; }
    if ctx.load_int(Reg(27), 0i64) { return CompiledExit::Destructors { ip: 464 }; }
    if let Err(exit) = ctx.assign_reg(464, Reg(2), Reg(27)) { return exit; }
    break 'b475;
    }
    if let Err(exit) = ctx.binary_int(466, BinaryOp::Modulo, Reg(27), Reg(2), 2i32) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(467, Reg(28), (Reg(9), Reg(27)), PathId(5), FetchMode::Read) { return exit; }
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(28)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(21), &receiver, 0, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(28));
            if let Err(exit) = ctx.direct_result(468, Reg(29), value) { return exit; }
            break 'b472;
        }
    }
    match ctx.call_method_known(468, MethodSiteId(21), Reg(29), phera_aot_u0_f33::<G>) {
        Ok(469) => {}
        Ok(472) => { break 'b472; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(469, Reg(28), NameId(17)) {
        Ok(470) => {}
        Ok(471) => { break 'b471; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 471 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(471, Reg(29), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.append_local(472, Reg(10), Reg(29)) { return exit; }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 474 }; }
    if let Err(exit) = ctx.inc_dec_local(474, IncDec::PostIncrement, Reg(30), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(475, BinaryOp::Less, Reg(2), 6i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(466) { return exit; } state = 466; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(476, Reg(33), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.move_reg(477, Reg(34), Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(478, SymbolId(34), (Reg(33), 2), Reg(31), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(479, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 481 }; }
    if let Err(exit) = ctx.load_const(481, Reg(31), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(482, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 484 }; }
    match ctx.new_object(484, SymbolId(35)) {
        Ok(485) => {}
        Ok(486) => { break 'b486; }
        Ok(487) => { break 'b487; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(485, ConstId(13)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(486, Reg(31), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(487, Reg(11), Reg(31)) { return exit; }
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(22), &receiver, 0, phera_aot_u0_f26::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f26::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(488, Reg(31), value) { return exit; }
            break 'b491;
        }
    }
    match ctx.call_method_known(488, MethodSiteId(22), Reg(31), phera_aot_u0_f26::<G>) {
        Ok(489) => {}
        Ok(491) => { break 'b491; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(489, Reg(11), NameId(15)) {
        Ok(490) => {}
        Ok(491) => { break 'b491; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(490, Reg(31), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(491, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 493 }; }
    if let Err(exit) = ctx.load_const(493, Reg(31), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(494, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 496 }; }
    match ctx.new_object(496, SymbolId(35)) {
        Ok(497) => {}
        Ok(498) => { break 'b498; }
        Ok(499) => { break 'b499; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(497, ConstId(14)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(498, Reg(31), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(499, Reg(11), Reg(31)) { return exit; }
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(23), &receiver, 0, phera_aot_u0_f26::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f26::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(500, Reg(31), value) { return exit; }
            break 'b503;
        }
    }
    match ctx.call_method_known(500, MethodSiteId(23), Reg(31), phera_aot_u0_f26::<G>) {
        Ok(501) => {}
        Ok(503) => { break 'b503; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(501, Reg(11), NameId(15)) {
        Ok(502) => {}
        Ok(503) => { break 'b503; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(502, Reg(31), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(503, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 505 }; }
    if let Err(exit) = ctx.load_const(505, Reg(31), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(506, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 508 }; }
    if let Err(exit) = ctx.unset_path(508, PathId(7)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(509, Reg(31), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.echo(510, Reg(31)) { return exit; }
    }
    return ctx.return_at(511, None);
    }
}

// PHP: conditionBranch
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
    match ctx.is_truthy(0, Reg(0)) {
        Ok(false) => { break 'b3; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(1), 1i64) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.return_at(2, Some(Reg(1)));
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 4 }; }
    return ctx.return_at(4, Some(Reg(2)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F36: Restarts = Restarts::new();

// PHP: conditionBranch (direct form)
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
    if !(direct::condition(r0?)?) { break 'b3; }
    return Some(Value::Int(1i64));
    }
    return Some(Value::Int(0i64));
    return None;
}

// PHP: conditionNot
pub fn phera_aot_u0_f37<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F37.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(3, &RESTARTS_U0_F37, fast_u0_f37_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f37::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if let Err(exit) = ctx.unary_op(1, UnaryOp::Not, Reg(2), Reg(1)) { return exit; }
    return ctx.return_at(2, Some(Reg(2)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F37: Restarts = Restarts::new();

// PHP: conditionNot (direct form)
#[inline]
pub fn fast_u0_f37<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F37.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F37.give_up(); return None; }
    let value = fast_u0_f37_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F37.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f37_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(r0?); direct::set(&mut r1, value); }
    { let value = Value::Bool(!direct::condition(r1.as_ref()?)?); direct::set(&mut r2, value); }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: conditionCast
pub fn phera_aot_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F38.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(3, &RESTARTS_U0_F38, fast_u0_f38_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f38::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if let Err(exit) = ctx.cast(1, CastKind::Bool, Reg(2), Reg(1)) { return exit; }
    return ctx.return_at(2, Some(Reg(2)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F38: Restarts = Restarts::new();

// PHP: conditionCast (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(r0?); direct::set(&mut r1, value); }
    { let value = direct::cast(CastKind::Bool, r1.as_ref()?)?; direct::set(&mut r2, value); }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: conditionWarning
pub fn phera_aot_u0_f39<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b11: {    'b9: {    'b8: {    'b0: {
    match resume {
        0 => break 'b0,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(4), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.concat(1, Reg(4), Reg(4), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(5), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(4), Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(5, Reg(5), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.echo(7, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(8, phera_bytecode::RegisterSet { first: Reg(4), others: 1 }) { return exit; }
    }
    if ctx.load_bool(Reg(4), true) { return CompiledExit::Destructors { ip: 10 }; }
    return ctx.return_at(10, Some(Reg(4)));
    }
    return ctx.return_at(11, None);
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>, &RESTARTS_U0_F1)),
    (2, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>, &RESTARTS_U0_F2).leaf()),
    (3, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>, &RESTARTS_U0_F3).leaf()),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>, &RESTARTS_U0_F4).leaf()),
    (5, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>, &RESTARTS_U0_F5).leaf()),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6)),
    (7, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>, &RESTARTS_U0_F7).leaf()),
    (8, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>, &RESTARTS_U0_F8)),
    (9, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>, &RESTARTS_U0_F9)),
    (10, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>, &RESTARTS_U0_F10).leaf()),
    (11, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>)),
    (12, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>)),
    (13, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>, &RESTARTS_U0_F13).leaf()),
    (14, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>, &RESTARTS_U0_F14).leaf()),
    (15, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>, &RESTARTS_U0_F15)),
    (16, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f16::<false>, phera_aot_u0_f16::<true>, &RESTARTS_U0_F16).leaf()),
    (17, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f17::<false>, phera_aot_u0_f17::<true>, &RESTARTS_U0_F17).leaf()),
    (18, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f18::<false>, phera_aot_u0_f18::<true>, &RESTARTS_U0_F18)),
    (19, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>, &RESTARTS_U0_F19).leaf()),
    (20, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>, &RESTARTS_U0_F20).leaf()),
    (21, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>, &RESTARTS_U0_F21)),
    (22, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>, &RESTARTS_U0_F22).leaf()),
    (23, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>, &RESTARTS_U0_F23)),
    (24, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>, &RESTARTS_U0_F24).leaf()),
    (25, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f25::<false>, phera_aot_u0_f25::<true>, &RESTARTS_U0_F25).leaf()),
    (26, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f26::<false>, phera_aot_u0_f26::<true>, &RESTARTS_U0_F26).leaf()),
    (27, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f27::<false>, phera_aot_u0_f27::<true>)),
    (28, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f28::<false>, phera_aot_u0_f28::<true>)),
    (29, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f29::<false>, phera_aot_u0_f29::<true>)),
    (30, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f30::<false>, phera_aot_u0_f30::<true>, &RESTARTS_U0_F30).leaf()),
    (31, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f31::<false>, phera_aot_u0_f31::<true>, &RESTARTS_U0_F31).leaf()),
    (32, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f32::<false>, phera_aot_u0_f32::<true>)),
    (33, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f33::<false>, phera_aot_u0_f33::<true>, &RESTARTS_U0_F33).leaf()),
    (34, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f34::<false>, phera_aot_u0_f34::<true>)),
    (35, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f35::<false>, phera_aot_u0_f35::<true>)),
    (36, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f36::<false>, phera_aot_u0_f36::<true>, &RESTARTS_U0_F36).leaf()),
    (37, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f37::<false>, phera_aot_u0_f37::<true>, &RESTARTS_U0_F37).leaf()),
    (38, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f38::<false>, phera_aot_u0_f38::<true>, &RESTARTS_U0_F38).leaf()),
    (39, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f39::<false>, phera_aot_u0_f39::<true>)),
];
