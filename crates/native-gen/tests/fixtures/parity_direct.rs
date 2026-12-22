//! Generated native AOT unit `parity_direct.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, UnaryOp};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b32: {    'b31: {    'b29: {    'b27: {    'b23: {    'b19: {    'b17: {    'b16: {    'b14: {    'b13: {    'b12: {    'b10: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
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
        19 => break 'b19,
        23 => break 'b23,
        27 => break 'b27,
        29 => break 'b29,
        31 => break 'b31,
        32 => break 'b32,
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
    'c18: {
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
            if let Err(exit) = ctx.direct_result(18, Reg(0), value) { return exit; }
            break 'c18;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(18, FunctionId(35), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f36::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(19, Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(20, Reg(0), SymbolId(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(21, Reg(1), Reg(0)) { return exit; }
    'c22: {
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
            if let Err(exit) = ctx.direct_result(22, Reg(0), value) { return exit; }
            break 'c22;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(22, FunctionId(36), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f37::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(23, Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(24, Reg(0), SymbolId(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(25, Reg(1), Reg(0)) { return exit; }
    'c26: {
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
            if let Err(exit) = ctx.direct_result(26, Reg(0), value) { return exit; }
            break 'c26;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(26, FunctionId(37), (Reg(1), 1), (false, Reg(0)), phera_aot_u0_f38::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(27, Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_prepared(28, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 30 }; }
    match ctx.init_call(30, SymbolId(7)) {
        Ok(31) => {}
        Ok(32) => { break 'b32; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(31, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 33 }; }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 34 }; }
    return ctx.return_at(34, Some(Reg(0)));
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
    'b502: {    'b500: {    'b498: {    'b495: {    'b494: {    'b493: {    'b492: {    'b490: {    'b489: {    'b488: {    'b486: {    'b483: {    'b482: {    'b481: {    'b480: {    'b478: {    'b477: {    'b476: {    'b474: {    'b471: {    'b470: {    'b466: {    'b463: {    'b462: {    'b461: {    'b460: {    'b457: {    'b450: {    'b449: {    'b447: {    'b446: {    'b443: {    'b440: {    'b439: {    'b435: {    'b432: {    'b429: {    'b426: {    'b423: {    'b421: {    'b420: {    'b419: {    'b418: {    'b414: {    'b411: {    'b402: {    'b401: {    'b399: {    'b398: {    'b395: {    'b392: {    'b391: {    'b388: {    'b386: {    'b384: {    'b383: {    'b381: {    'b378: {    'b377: {    'b374: {    'b372: {    'b371: {    'b370: {    'b369: {    'b367: {    'b364: {    'b362: {    'b361: {    'b360: {    'b359: {    'b357: {    'b356: {    'b355: {    'b354: {    'b352: {    'b349: {    'b346: {    'b343: {    'b341: {    'b338: {    'b337: {    'b334: {    'b331: {    'b330: {    'b327: {    'b326: {    'b323: {    'b321: {    'b319: {    'b318: {    'b317: {    'b311: {    'b309: {    'b308: {    'b304: {    'b301: {    'b300: {    'b299: {    'b298: {    'b296: {    'b293: {    'b292: {    'b291: {    'b290: {    'b288: {    'b285: {    'b284: {    'b283: {    'b282: {    'b280: {    'b277: {    'b274: {    'b271: {    'b269: {    'b266: {    'b265: {    'b262: {    'b261: {    'b259: {    'b256: {    'b255: {    'b254: {    'b253: {    'b251: {    'b248: {    'b245: {    'b242: {    'b240: {    'b237: {    'b236: {    'b232: {    'b229: {    'b228: {    'b224: {    'b222: {    'b219: {    'b218: {    'b217: {    'b215: {    'b212: {    'b211: {    'b210: {    'b209: {    'b207: {    'b205: {    'b202: {    'b201: {    'b199: {    'b198: {    'b197: {    'b196: {    'b193: {    'b192: {    'b190: {    'b189: {    'b188: {    'b187: {    'b184: {    'b183: {    'b181: {    'b180: {    'b179: {    'b178: {    'b175: {    'b172: {    'b171: {    'b169: {    'b167: {    'b166: {    'b165: {    'b161: {    'b158: {    'b157: {    'b154: {    'b153: {    'b152: {    'b147: {    'b144: {    'b143: {    'b141: {    'b140: {    'b139: {    'b135: {    'b132: {    'b131: {    'b129: {    'b128: {    'b127: {    'b126: {    'b123: {    'b120: {    'b119: {    'b117: {    'b116: {    'b115: {    'b114: {    'b111: {    'b108: {    'b107: {    'b106: {    'b105: {    'b104: {    'b101: {    'b98: {    'b97: {    'b96: {    'b95: {    'b93: {    'b90: {    'b89: {    'b88: {    'b87: {    'b85: {    'b82: {    'b81: {    'b80: {    'b79: {    'b77: {    'b74: {    'b73: {    'b72: {    'b71: {    'b70: {    'b66: {    'b65: {    'b64: {    'b62: {    'b61: {    'b60: {    'b58: {    'b55: {    'b54: {    'b49: {    'b46: {    'b45: {    'b41: {    'b38: {    'b37: {    'b34: {    'b32: {    'b31: {    'b30: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b14: {    'b11: {    'b10: {    'b6: {    'b3: {    'b2: {    'b0: {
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
        119 => break 'b119,
        120 => break 'b120,
        123 => break 'b123,
        126 => break 'b126,
        127 => break 'b127,
        128 => break 'b128,
        129 => break 'b129,
        131 => break 'b131,
        132 => break 'b132,
        135 => break 'b135,
        139 => break 'b139,
        140 => break 'b140,
        141 => break 'b141,
        143 => break 'b143,
        144 => break 'b144,
        147 => break 'b147,
        152 => break 'b152,
        153 => break 'b153,
        154 => break 'b154,
        157 => break 'b157,
        158 => break 'b158,
        161 => break 'b161,
        165 => break 'b165,
        166 => break 'b166,
        167 => break 'b167,
        169 => break 'b169,
        171 => break 'b171,
        172 => break 'b172,
        175 => break 'b175,
        178 => break 'b178,
        179 => break 'b179,
        180 => break 'b180,
        181 => break 'b181,
        183 => break 'b183,
        184 => break 'b184,
        187 => break 'b187,
        188 => break 'b188,
        189 => break 'b189,
        190 => break 'b190,
        192 => break 'b192,
        193 => break 'b193,
        196 => break 'b196,
        197 => break 'b197,
        198 => break 'b198,
        199 => break 'b199,
        201 => break 'b201,
        202 => break 'b202,
        205 => break 'b205,
        207 => break 'b207,
        209 => break 'b209,
        210 => break 'b210,
        211 => break 'b211,
        212 => break 'b212,
        215 => break 'b215,
        217 => break 'b217,
        218 => break 'b218,
        219 => break 'b219,
        222 => break 'b222,
        224 => break 'b224,
        228 => break 'b228,
        229 => break 'b229,
        232 => break 'b232,
        236 => break 'b236,
        237 => break 'b237,
        240 => break 'b240,
        242 => break 'b242,
        245 => break 'b245,
        248 => break 'b248,
        251 => break 'b251,
        253 => break 'b253,
        254 => break 'b254,
        255 => break 'b255,
        256 => break 'b256,
        259 => break 'b259,
        261 => break 'b261,
        262 => break 'b262,
        265 => break 'b265,
        266 => break 'b266,
        269 => break 'b269,
        271 => break 'b271,
        274 => break 'b274,
        277 => break 'b277,
        280 => break 'b280,
        282 => break 'b282,
        283 => break 'b283,
        284 => break 'b284,
        285 => break 'b285,
        288 => break 'b288,
        290 => break 'b290,
        291 => break 'b291,
        292 => break 'b292,
        293 => break 'b293,
        296 => break 'b296,
        298 => break 'b298,
        299 => break 'b299,
        300 => break 'b300,
        301 => break 'b301,
        304 => break 'b304,
        308 => break 'b308,
        309 => break 'b309,
        311 => break 'b311,
        317 => break 'b317,
        318 => break 'b318,
        319 => break 'b319,
        321 => break 'b321,
        323 => break 'b323,
        326 => break 'b326,
        327 => break 'b327,
        330 => break 'b330,
        331 => break 'b331,
        334 => break 'b334,
        337 => break 'b337,
        338 => break 'b338,
        341 => break 'b341,
        343 => break 'b343,
        346 => break 'b346,
        349 => break 'b349,
        352 => break 'b352,
        354 => break 'b354,
        355 => break 'b355,
        356 => break 'b356,
        357 => break 'b357,
        359 => break 'b359,
        360 => break 'b360,
        361 => break 'b361,
        362 => break 'b362,
        364 => break 'b364,
        367 => break 'b367,
        369 => break 'b369,
        370 => break 'b370,
        371 => break 'b371,
        372 => break 'b372,
        374 => break 'b374,
        377 => break 'b377,
        378 => break 'b378,
        381 => break 'b381,
        383 => break 'b383,
        384 => break 'b384,
        386 => break 'b386,
        388 => break 'b388,
        391 => break 'b391,
        392 => break 'b392,
        395 => break 'b395,
        398 => break 'b398,
        399 => break 'b399,
        401 => break 'b401,
        402 => break 'b402,
        411 => break 'b411,
        414 => break 'b414,
        418 => break 'b418,
        419 => break 'b419,
        420 => break 'b420,
        421 => break 'b421,
        423 => break 'b423,
        426 => break 'b426,
        429 => break 'b429,
        432 => break 'b432,
        435 => break 'b435,
        439 => break 'b439,
        440 => break 'b440,
        443 => break 'b443,
        446 => break 'b446,
        447 => break 'b447,
        449 => break 'b449,
        450 => break 'b450,
        457 => break 'b457,
        460 => break 'b460,
        461 => break 'b461,
        462 => break 'b462,
        463 => break 'b463,
        466 => break 'b466,
        470 => break 'b470,
        471 => break 'b471,
        474 => break 'b474,
        476 => break 'b476,
        477 => break 'b477,
        478 => break 'b478,
        480 => break 'b480,
        481 => break 'b481,
        482 => break 'b482,
        483 => break 'b483,
        486 => break 'b486,
        488 => break 'b488,
        489 => break 'b489,
        490 => break 'b490,
        492 => break 'b492,
        493 => break 'b493,
        494 => break 'b494,
        495 => break 'b495,
        498 => break 'b498,
        500 => break 'b500,
        502 => break 'b502,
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
    if let Err(exit) = ctx.send_value(32, Reg(12)) { return exit; }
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
    break 'b224;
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
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 118 }; }
    if let Err(exit) = ctx.call_native_direct(118, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(119, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 121 }; }
    if let Err(exit) = ctx.load_const(121, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(122, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 124 }; }
    if let Err(exit) = ctx.load_const(124, Reg(12), ConstId(27)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(125, Reg(33), value) { return exit; }
            break 'b129;
        }
    }
    match ctx.call_method_known(125, MethodSiteId(6), Reg(33), phera_aot_u0_f16::<G>) {
        Ok(126) => {}
        Ok(129) => { break 'b129; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(126, Reg(0), NameId(12)) {
        Ok(127) => {}
        Ok(128) => { break 'b128; }
        Ok(129) => { break 'b129; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(127, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(128, Reg(33), phera_aot_u0_f16::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 130 }; }
    if let Err(exit) = ctx.call_native_direct(130, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(131, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 133 }; }
    if let Err(exit) = ctx.load_const(133, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(134, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 136 }; }
    if let Err(exit) = ctx.load_const(136, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(137, Reg(36), ConstId(28)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(138, Reg(12), value) { return exit; }
            break 'b143;
        }
    }
    match ctx.call_method_known(138, MethodSiteId(7), Reg(12), phera_aot_u0_f17::<G>) {
        Ok(139) => {}
        Ok(143) => { break 'b143; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(139, Reg(0), NameId(32)) {
        Ok(140) => {}
        Ok(141) => { break 'b141; }
        Ok(143) => { break 'b143; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(140, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(141, Reg(36)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(142, Reg(12), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(143, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 145 }; }
    if let Err(exit) = ctx.load_const(145, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(146, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 148 }; }
    if let Err(exit) = ctx.load_const(148, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.load_const(149, Reg(37), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.load_const(150, Reg(38), ConstId(30)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(151, Reg(12), value) { return exit; }
            break 'b157;
        }
    }
    match ctx.call_method_known(151, MethodSiteId(8), Reg(12), phera_aot_u0_f17::<G>) {
        Ok(152) => {}
        Ok(157) => { break 'b157; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(152, Reg(0), NameId(32)) {
        Ok(153) => {}
        Ok(154) => { break 'b154; }
        Ok(157) => { break 'b157; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(153, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(154, Reg(37)) { return exit; }
    if let Err(exit) = ctx.send_value(155, Reg(38)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(156, Reg(12), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(157, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 159 }; }
    if let Err(exit) = ctx.load_const(159, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(160, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 162 }; }
    if let Err(exit) = ctx.load_const(162, Reg(12), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.load_const(163, Reg(39), ConstId(29)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(164, Reg(33), value) { return exit; }
            break 'b169;
        }
    }
    match ctx.call_method_known(164, MethodSiteId(9), Reg(33), phera_aot_u0_f17::<G>) {
        Ok(165) => {}
        Ok(169) => { break 'b169; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(165, Reg(0), NameId(32)) {
        Ok(166) => {}
        Ok(167) => { break 'b167; }
        Ok(169) => { break 'b169; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(166, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(167, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(168, Reg(33), phera_aot_u0_f17::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 170 }; }
    if let Err(exit) = ctx.call_native_direct(170, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(171, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 173 }; }
    if let Err(exit) = ctx.load_const(173, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(174, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 176 }; }
    if let Err(exit) = ctx.load_const(176, Reg(12), ConstId(19)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(177, Reg(33), value) { return exit; }
            break 'b181;
        }
    }
    match ctx.call_method_known(177, MethodSiteId(10), Reg(33), phera_aot_u0_f18::<G>) {
        Ok(178) => {}
        Ok(181) => { break 'b181; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(178, Reg(0), NameId(33)) {
        Ok(179) => {}
        Ok(180) => { break 'b180; }
        Ok(181) => { break 'b181; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(179, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(180, Reg(33), phera_aot_u0_f18::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 182 }; }
    if let Err(exit) = ctx.call_native_direct(182, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(183, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 185 }; }
    if let Err(exit) = ctx.load_const(185, Reg(12), ConstId(20)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(186, Reg(33), value) { return exit; }
            break 'b190;
        }
    }
    match ctx.call_method_known(186, MethodSiteId(11), Reg(33), phera_aot_u0_f18::<G>) {
        Ok(187) => {}
        Ok(190) => { break 'b190; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(187, Reg(0), NameId(33)) {
        Ok(188) => {}
        Ok(189) => { break 'b189; }
        Ok(190) => { break 'b190; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(188, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(189, Reg(33), phera_aot_u0_f18::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 191 }; }
    if let Err(exit) = ctx.call_native_direct(191, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(192, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 194 }; }
    if let Err(exit) = ctx.load_const(194, Reg(12), ConstId(22)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(195, Reg(33), value) { return exit; }
            break 'b199;
        }
    }
    match ctx.call_method_known(195, MethodSiteId(12), Reg(33), phera_aot_u0_f18::<G>) {
        Ok(196) => {}
        Ok(199) => { break 'b199; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(196, Reg(0), NameId(33)) {
        Ok(197) => {}
        Ok(198) => { break 'b198; }
        Ok(199) => { break 'b199; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(197, Reg(12)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(198, Reg(33), phera_aot_u0_f18::<G>) { return exit; }
    }
    if ctx.load_bool(Reg(34), true) { return CompiledExit::Destructors { ip: 200 }; }
    if let Err(exit) = ctx.call_native_direct(200, SymbolId(22), (Reg(33), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(201, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 203 }; }
    if let Err(exit) = ctx.load_const(203, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(204, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 206 }; }
    if let Err(exit) = ctx.assign_path_from_local(206, PathId(0), Reg(2), Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 208 }; }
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
            if let Err(exit) = ctx.direct_result(208, Reg(12), value) { return exit; }
            break 'b211;
        }
    }
    match ctx.call_method_known(208, MethodSiteId(13), Reg(12), phera_aot_u0_f21::<G>) {
        Ok(209) => {}
        Ok(211) => { break 'b211; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(209, Reg(0), NameId(34)) {
        Ok(210) => {}
        Ok(211) => { break 'b211; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(210, Reg(12), phera_aot_u0_f21::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(211, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 213 }; }
    if let Err(exit) = ctx.load_const(213, Reg(12), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(214, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 216 }; }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 216, (0, phera_aot_u0_f20::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f20::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(216, Reg(12), value) { return exit; }
            break 'b218;
        }
    }
    match ctx.init_static_call(216, (SymbolId(20), SymbolId(13)), ClassBinding::Explicit) {
        Ok(217) => {}
        Ok(218) => { break 'b218; }
        Ok(219) => { break 'b219; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(217, Reg(12), phera_aot_u0_f20::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(218, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 220 }; }
    if let Err(exit) = ctx.load_const(220, Reg(12), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(221, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 223 }; }
    if let Err(exit) = ctx.inc_dec_local(223, IncDec::PostIncrement, Reg(13), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(224, BinaryOp::Less, Reg(2), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(70) { return exit; } state = 70; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(225, Reg(33), ConstId(32)) { return exit; }
    if ctx.load_int(Reg(34), 5i64) { return CompiledExit::Destructors { ip: 227 }; }
    'c227: {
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
            if let Err(exit) = ctx.direct_result(227, Reg(14), value) { return exit; }
            break 'c227;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(227, FunctionId(1), (Reg(33), 2), (false, Reg(14)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(228, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 230 }; }
    if let Err(exit) = ctx.load_const(230, Reg(14), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(231, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 233 }; }
    if let Err(exit) = ctx.load_const(233, Reg(33), ConstId(33)) { return exit; }
    if ctx.load_int(Reg(34), 5i64) { return CompiledExit::Destructors { ip: 235 }; }
    'c235: {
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
            if let Err(exit) = ctx.direct_result(235, Reg(15), value) { return exit; }
            break 'c235;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(235, FunctionId(1), (Reg(33), 2), (false, Reg(15)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(236, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 238 }; }
    if let Err(exit) = ctx.load_const(238, Reg(15), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(239, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 241 }; }
    break 'b262;
    }
    if let Err(exit) = ctx.instance_of(242, Reg(15), Reg(14), SymbolId(23)) { return exit; }
    match ctx.is_truthy(243, Reg(15)) {
        Ok(true) => { break 'b245; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b261;
    }
    if let Err(exit) = ctx.assign_take(245, Reg(3), Reg(14)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(246, BuiltinUnary::GetClass, Reg(16), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(247, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 249 }; }
    if let Err(exit) = ctx.load_const(249, Reg(16), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(250, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 252 }; }
    match ctx.call_method_at(252, MethodSiteId(14), Reg(16)) {
        Ok(253) => {}
        Ok(255) => { break 'b255; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(253, Reg(3), NameId(35)) {
        Ok(254) => {}
        Ok(255) => { break 'b255; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(254, Reg(16)) { return exit; }
    }
    if let Err(exit) = ctx.echo(255, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 257 }; }
    if let Err(exit) = ctx.load_const(257, Reg(16), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(258, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 260 }; }
    break 'b262;
    }
    return ctx.interpret_at(261);
    }
    if ctx.load_int(Reg(33), 7i64) { return CompiledExit::Destructors { ip: 263 }; }
    if ctx.load_int(Reg(34), 0i64) { return CompiledExit::Destructors { ip: 264 }; }
    'c264: {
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
            if let Err(exit) = ctx.direct_result(264, Reg(17), value) { return exit; }
            break 'c264;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(264, FunctionId(7), (Reg(33), 2), (false, Reg(17)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(265, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 267 }; }
    if let Err(exit) = ctx.load_const(267, Reg(17), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(268, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 270 }; }
    break 'b327;
    }
    if let Err(exit) = ctx.instance_of(271, Reg(17), Reg(16), SymbolId(25)) { return exit; }
    match ctx.is_truthy(272, Reg(17)) {
        Ok(true) => { break 'b274; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b326;
    }
    if let Err(exit) = ctx.assign_take(274, Reg(3), Reg(16)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(275, BuiltinUnary::GetClass, Reg(18), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(276, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 278 }; }
    if let Err(exit) = ctx.load_const(278, Reg(18), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(279, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 281 }; }
    match ctx.call_method_at(281, MethodSiteId(15), Reg(18)) {
        Ok(282) => {}
        Ok(284) => { break 'b284; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(282, Reg(3), NameId(36)) {
        Ok(283) => {}
        Ok(284) => { break 'b284; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(283, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(284, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 286 }; }
    if let Err(exit) = ctx.load_const(286, Reg(18), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(287, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 289 }; }
    match ctx.call_method_at(289, MethodSiteId(16), Reg(18)) {
        Ok(290) => {}
        Ok(292) => { break 'b292; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(290, Reg(3), NameId(35)) {
        Ok(291) => {}
        Ok(292) => { break 'b292; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(291, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.echo(292, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 294 }; }
    if let Err(exit) = ctx.load_const(294, Reg(18), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(295, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 297 }; }
    match ctx.call_method_at(297, MethodSiteId(17), Reg(18)) {
        Ok(298) => {}
        Ok(300) => { break 'b300; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(298, Reg(3), NameId(37)) {
        Ok(299) => {}
        Ok(300) => { break 'b300; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(299, Reg(18)) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(300, IterId(19), Reg(18)) { return exit; }
    }
    match ctx.iter_next(301, IterId(19), Reg(4), Target(323)) {
        Ok(302) => {}
        Ok(323) => { break 'b323; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(302, Reg(20), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.echo(303, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 305 }; }
    if let Err(exit) = ctx.load_const(305, Reg(20), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(306, Reg(21), (Reg(4), Reg(20)), PathId(1), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(307, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(308, phera_bytecode::RegisterSet { first: Reg(20), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(309, Reg(20), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.echo(310, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 312 }; }
    if let Err(exit) = ctx.load_const(312, Reg(20), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(313, Reg(21), (Reg(4), Reg(20)), PathId(2), FetchMode::Quiet) { return exit; }
    match ctx.is_null(314, Reg(21)) {
        Ok(false) => { break 'b317; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(315, Reg(22), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.move_reg(316, Reg(21), Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(317, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(318, phera_bytecode::RegisterSet { first: Reg(20), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(319, Reg(20), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(320, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 322 }; }
    if let Some(exit) = ctx.check_yield(301) { return exit; } state = 301; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(323, IterId(19)) { return exit; }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 325 }; }
    break 'b327;
    }
    return ctx.interpret_at(326);
    }
    if ctx.load_int(Reg(33), 7i64) { return CompiledExit::Destructors { ip: 328 }; }
    if ctx.load_int(Reg(34), 3i64) { return CompiledExit::Destructors { ip: 329 }; }
    'c329: {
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
            if let Err(exit) = ctx.direct_result(329, Reg(20), value) { return exit; }
            break 'c329;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(329, FunctionId(7), (Reg(33), 2), (false, Reg(20)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(330, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 332 }; }
    if let Err(exit) = ctx.load_const(332, Reg(20), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(333, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 335 }; }
    if ctx.load_int(Reg(33), 1i64) { return CompiledExit::Destructors { ip: 336 }; }
    'c336: {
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
            if let Err(exit) = ctx.direct_result(336, Reg(21), value) { return exit; }
            break 'c336;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(336, FunctionId(1), (Reg(33), 1), (false, Reg(21)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(337, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 339 }; }
    if let Err(exit) = ctx.load_const(339, Reg(21), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(340, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 342 }; }
    break 'b355;
    }
    if let Err(exit) = ctx.instance_of(343, Reg(21), Reg(20), SymbolId(26)) { return exit; }
    match ctx.is_truthy(344, Reg(21)) {
        Ok(true) => { break 'b346; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b354;
    }
    if let Err(exit) = ctx.assign_take(346, Reg(3), Reg(20)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(347, BuiltinUnary::GetClass, Reg(22), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(348, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 350 }; }
    if let Err(exit) = ctx.load_const(350, Reg(22), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(351, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 353 }; }
    break 'b355;
    }
    return ctx.interpret_at(354);
    }
    match ctx.new_object(355, SymbolId(27)) {
        Ok(356) => {}
        Ok(357) => { break 'b357; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(356, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(357, Reg(5), Reg(22)) { return exit; }
    match ctx.init_call(358, SymbolId(2)) {
        Ok(359) => {}
        Ok(360) => { break 'b360; }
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
            if let Err(exit) = ctx.direct_result(359, Reg(23), value) { return exit; }
            break 'b362;
        }
    }
    match ctx.call_method_known(359, MethodSiteId(18), Reg(23), phera_aot_u0_f24::<G>) {
        Ok(360) => {}
        Ok(362) => { break 'b362; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(360, Reg(5), NameId(14)) {
        Ok(361) => {}
        Ok(362) => { break 'b362; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(361, Reg(23), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(362, Reg(23)) { return exit; }
    if let Err(exit) = ctx.call_prepared(363, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 365 }; }
    if let Err(exit) = ctx.load_const(365, Reg(23), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(366, (Reg(5), Reg(23)), PathId(3), false) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 368 }; }
    match ctx.init_call(368, SymbolId(2)) {
        Ok(369) => {}
        Ok(370) => { break 'b370; }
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
            if let Err(exit) = ctx.direct_result(369, Reg(23), value) { return exit; }
            break 'b372;
        }
    }
    match ctx.call_method_known(369, MethodSiteId(19), Reg(23), phera_aot_u0_f24::<G>) {
        Ok(370) => {}
        Ok(372) => { break 'b372; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(370, Reg(5), NameId(14)) {
        Ok(371) => {}
        Ok(372) => { break 'b372; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(371, Reg(23), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(372, Reg(23)) { return exit; }
    if let Err(exit) = ctx.call_prepared(373, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 375 }; }
    if ctx.load_int(Reg(33), 300i64) { return CompiledExit::Destructors { ip: 376 }; }
    'c376: {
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
            if let Err(exit) = ctx.direct_result(376, Reg(23), value) { return exit; }
            break 'c376;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(376, FunctionId(8), (Reg(33), 1), (false, Reg(23)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(377, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 379 }; }
    if let Err(exit) = ctx.load_const(379, Reg(23), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(380, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 382 }; }
    match ctx.init_call(382, SymbolId(2)) {
        Ok(383) => {}
        Ok(384) => { break 'b384; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_constant(383, Reg(23), SymbolId(29)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(384, Reg(33), Reg(23)) { return exit; }
    'c385: {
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
            if let Err(exit) = ctx.direct_result(385, Reg(23), value) { return exit; }
            break 'c385;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(385, FunctionId(9), (Reg(33), 1), (false, Reg(23)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(386, Reg(23)) { return exit; }
    if let Err(exit) = ctx.call_prepared(387, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 389 }; }
    if ctx.load_int(Reg(33), 41i64) { return CompiledExit::Destructors { ip: 390 }; }
    'c390: {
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
            if let Err(exit) = ctx.direct_result(390, Reg(23), value) { return exit; }
            break 'c390;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(390, FunctionId(9), (Reg(33), 1), (false, Reg(23)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(391, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 393 }; }
    if let Err(exit) = ctx.load_const(393, Reg(23), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(394, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 396 }; }
    if let Err(exit) = ctx.new_array(396, Reg(23), 2) { return exit; }
    match ctx.new_object(397, SymbolId(30)) {
        Ok(398) => {}
        Ok(399) => { break 'b399; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(398, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(399, Reg(23), Reg(24)) { return exit; }
    match ctx.new_object(400, SymbolId(31)) {
        Ok(401) => {}
        Ok(402) => { break 'b402; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(401, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(402, Reg(23), Reg(24)) { return exit; }
    if let Err(exit) = ctx.assign_take(403, Reg(6), Reg(23)) { return exit; }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 405 }; }
    if ctx.load_int(Reg(23), 0i64) { return CompiledExit::Destructors { ip: 406 }; }
    if let Err(exit) = ctx.assign_reg(406, Reg(7), Reg(23)) { return exit; }
    if let Err(exit) = ctx.assign_const(407, Reg(8), ConstId(3)) { return exit; }
    if ctx.load_int(Reg(23), 0i64) { return CompiledExit::Destructors { ip: 409 }; }
    if let Err(exit) = ctx.assign_reg(409, Reg(2), Reg(23)) { return exit; }
    break 'b423;
    }
    if let Err(exit) = ctx.load_const(411, Reg(33), ConstId(32)) { return exit; }
    if let Err(exit) = ctx.move_reg(412, Reg(34), Reg(2)) { return exit; }
    'c413: {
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
            if let Err(exit) = ctx.direct_result(413, Reg(23), value) { return exit; }
            break 'c413;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(413, FunctionId(1), (Reg(33), 2), (false, Reg(23)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_op(414, BinaryOp::Add, (Reg(7), Reg(23)), true) { return exit; }
    if let Err(exit) = ctx.binary_int(415, BinaryOp::Modulo, Reg(23), Reg(2), 2i32) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(416, Reg(24), (Reg(6), Reg(23)), PathId(4), FetchMode::Read) { return exit; }
    match ctx.call_method_known(417, MethodSiteId(20), Reg(25), phera_aot_u0_f29::<G>) {
        Ok(418) => {}
        Ok(421) => { break 'b421; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(418, Reg(24), NameId(38)) {
        Ok(419) => {}
        Ok(420) => { break 'b420; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 420 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(420, Reg(25), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(421, Reg(8), Reg(25)) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(422, IncDec::PostIncrement, Reg(26), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(423, BinaryOp::Less, Reg(2), 600i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(411) { return exit; } state = 411; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(424, Reg(27), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(425, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 427 }; }
    if let Err(exit) = ctx.load_const(427, Reg(27), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(428, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 430 }; }
    if let Err(exit) = ctx.move_reg(430, Reg(27), Reg(8)) { return exit; }
    if let Err(exit) = ctx.echo(431, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 433 }; }
    if let Err(exit) = ctx.load_const(433, Reg(27), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.echo(434, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 436 }; }
    if ctx.load_int(Reg(33), 1i64) { return CompiledExit::Destructors { ip: 437 }; }
    if ctx.load_int(Reg(34), 2i64) { return CompiledExit::Destructors { ip: 438 }; }
    'c438: {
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
            if let Err(exit) = ctx.direct_result(438, Reg(27), value) { return exit; }
            break 'c438;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(438, FunctionId(1), (Reg(33), 2), (false, Reg(27)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(439, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 441 }; }
    if let Err(exit) = ctx.load_const(441, Reg(27), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(442, Reg(27)) { return exit; }
    }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 444 }; }
    if let Err(exit) = ctx.new_array(444, Reg(27), 2) { return exit; }
    match ctx.new_object(445, SymbolId(32)) {
        Ok(446) => {}
        Ok(447) => { break 'b447; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(446, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(447, Reg(27), Reg(28)) { return exit; }
    match ctx.new_object(448, SymbolId(33)) {
        Ok(449) => {}
        Ok(450) => { break 'b450; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(449, Reg(28)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(450, Reg(27), Reg(28)) { return exit; }
    if let Err(exit) = ctx.assign_take(451, Reg(9), Reg(27)) { return exit; }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 453 }; }
    if let Err(exit) = ctx.assign_const(453, Reg(10), ConstId(40)) { return exit; }
    if ctx.load_int(Reg(27), 0i64) { return CompiledExit::Destructors { ip: 455 }; }
    if let Err(exit) = ctx.assign_reg(455, Reg(2), Reg(27)) { return exit; }
    break 'b466;
    }
    if let Err(exit) = ctx.binary_int(457, BinaryOp::Modulo, Reg(27), Reg(2), 2i32) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(458, Reg(28), (Reg(9), Reg(27)), PathId(5), FetchMode::Read) { return exit; }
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
            if let Err(exit) = ctx.direct_result(459, Reg(29), value) { return exit; }
            break 'b463;
        }
    }
    match ctx.call_method_known(459, MethodSiteId(21), Reg(29), phera_aot_u0_f33::<G>) {
        Ok(460) => {}
        Ok(463) => { break 'b463; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(460, Reg(28), NameId(17)) {
        Ok(461) => {}
        Ok(462) => { break 'b462; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(28)) { return CompiledExit::Destructors { ip: 462 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(462, Reg(29), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.append_local(463, Reg(10), Reg(29)) { return exit; }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 465 }; }
    if let Err(exit) = ctx.inc_dec_local(465, IncDec::PostIncrement, Reg(30), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(466, BinaryOp::Less, Reg(2), 6i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(457) { return exit; } state = 457; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(467, Reg(33), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.move_reg(468, Reg(34), Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(469, SymbolId(34), (Reg(33), 2), Reg(31), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(470, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 472 }; }
    if let Err(exit) = ctx.load_const(472, Reg(31), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(473, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 475 }; }
    match ctx.new_object(475, SymbolId(35)) {
        Ok(476) => {}
        Ok(477) => { break 'b477; }
        Ok(478) => { break 'b478; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(476, ConstId(13)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(477, Reg(31), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(478, Reg(11), Reg(31)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(479, Reg(31), value) { return exit; }
            break 'b482;
        }
    }
    match ctx.call_method_known(479, MethodSiteId(22), Reg(31), phera_aot_u0_f26::<G>) {
        Ok(480) => {}
        Ok(482) => { break 'b482; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(480, Reg(11), NameId(15)) {
        Ok(481) => {}
        Ok(482) => { break 'b482; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(481, Reg(31), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(482, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 484 }; }
    if let Err(exit) = ctx.load_const(484, Reg(31), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(485, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 487 }; }
    match ctx.new_object(487, SymbolId(35)) {
        Ok(488) => {}
        Ok(489) => { break 'b489; }
        Ok(490) => { break 'b490; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(488, ConstId(14)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(489, Reg(31), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(490, Reg(11), Reg(31)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(491, Reg(31), value) { return exit; }
            break 'b494;
        }
    }
    match ctx.call_method_known(491, MethodSiteId(23), Reg(31), phera_aot_u0_f26::<G>) {
        Ok(492) => {}
        Ok(494) => { break 'b494; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(492, Reg(11), NameId(15)) {
        Ok(493) => {}
        Ok(494) => { break 'b494; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(493, Reg(31), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(494, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 496 }; }
    if let Err(exit) = ctx.load_const(496, Reg(31), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(497, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 499 }; }
    if let Err(exit) = ctx.unset_path(499, PathId(7)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(500, Reg(31), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.echo(501, Reg(31)) { return exit; }
    }
    return ctx.return_at(502, None);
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
