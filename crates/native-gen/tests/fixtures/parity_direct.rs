//! Generated native AOT unit `parity_direct.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, TypeId, UnaryOp};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b10: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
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
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(34), (Reg(2), 0), (false, Reg(0)), phera_aot_u0_f35::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 11 }; }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 12 }; }
    return ctx.return_at(12, Some(Reg(0)));
}

// PHP: fib
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f1::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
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
    if let Err(exit) = ctx.binary_int(3, BinaryOp::Subtract, Reg(5), Reg(0), 1i32) { return exit; }
    'c4: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(4, Reg(1), value) { return exit; }
            break 'c4;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(4, FunctionId(0), (Reg(5), 1), (false, Reg(1)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_int(5, BinaryOp::Subtract, Reg(5), Reg(0), 2i32) { return exit; }
    'c6: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(6, Reg(2), value) { return exit; }
            break 'c6;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(6, FunctionId(0), (Reg(5), 1), (false, Reg(2)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(7, BinaryOp::Add, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(8, Some(Reg(1)));
    }
    return ctx.return_at(9, None);
}

static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: fib (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r5: Option<Value> = None;
    'b3: {
    if !direct::holds(BinaryOp::Less, r0.as_ref()?, &Value::Int(2i64))? { break 'b3; }
    return Some(direct::take(&mut r0)?);
    }
    { let value = direct::binary(BinaryOp::Subtract, r0.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r5, value); }
    { let g = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>)?; let value = fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r5)?))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0.as_ref()?, &Value::Int(2i64))?; direct::set(&mut r5, value); }
    { let g = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>)?; let value = fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r5)?))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: add
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f2::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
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
    if let Err(exit) = ctx.binary_op(0, BinaryOp::Add, Reg(2), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(1, Some(Reg(2)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: add (direct form)
pub fn fast_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F2.give_up(); return None; }
    let value = fast_u0_f2_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    { let value = direct::binary(BinaryOp::Add, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: half
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f3::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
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
    if let Err(exit) = ctx.binary_int(0, BinaryOp::Divide, Reg(1), Reg(0), 2i32) { return exit; }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: half (direct form)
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
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f4::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(1, value); }
    }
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

static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: widen (direct form)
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
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: label
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f5::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)), ctx.direct_copy(Reg(2)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(16, value); }
    }
    'b16: {    'b14: {    'b12: {    'b10: {    'b8: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        8 => break 'b8,
        10 => break 'b10,
        12 => break 'b12,
        14 => break 'b14,
        16 => break 'b16,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(1), Target(4)) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(3), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.assign_reg(2, Reg(1), Reg(3)) { return exit; }
    if let Err(exit) = ctx.check_type(3, Reg(1), TypeId(11)) { return exit; }
    }
    match ctx.receive_default(4, Reg(2), Target(8)) {
        Ok(5) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(4)) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.assign_reg(6, Reg(2), Reg(4)) { return exit; }
    if let Err(exit) = ctx.check_type(7, Reg(2), TypeId(12)) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(5), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_path(9, Reg(6), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(10, Reg(6)) {
        Ok(true) => { break 'b12; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b14;
    }
    if let Err(exit) = ctx.load_const(12, Reg(7), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(13, Reg(6), Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.concat(14, Reg(5), Reg(5), Reg(6)) { return exit; }
    return ctx.return_at(15, Some(Reg(5)));
    }
    return ctx.return_at(16, None);
}

static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: label (direct form)
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = a2;
    if let Some(value) = r2.as_mut() { if !ctx.direct_param(f, 2, value) { return None; } }
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    'b4: {
    if r1.is_some() { break 'b4; }
    { let value = ctx.direct_const(f, ConstId(0))?; direct::set(&mut r3, value); }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r1, value); }
    if !ctx.direct_check_type(f, TypeId(11), r1.as_mut()?) { return None; }
    }
    'b8: {
    if r2.is_some() { break 'b8; }
    { let value = Value::Null; direct::set(&mut r4, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r2, value); }
    if !ctx.direct_check_type(f, TypeId(12), r2.as_mut()?) { return None; }
    }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r5, value); }
    { let value = r2.as_ref().map_or(Value::Null, direct::copy); direct::set(&mut r6, value); }
    'b14: {
    'b12: {
    if direct::is_null(r6.as_ref()?) { break 'b12; }
    break 'b14;
    }
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set(&mut r7, value); }
    { let value = direct::copy(r7.as_ref()?); direct::set(&mut r6, value); }
    }
    { let value = direct::binary(BinaryOp::Concat, r5.as_ref()?, r6.as_ref()?)?; direct::set(&mut r5, value); }
    { let mut value = direct::take(&mut r5)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: divide
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f6::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(5), Reg(1)) { return exit; }
    'c2: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(4));
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'c2;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(6), (Reg(4), 2), (false, Reg(2)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    return ctx.return_at(3, Some(Reg(2)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: divide (direct form)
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
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r4, value); }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r5, value); }
    { let g = ctx.direct_function(f, FunctionId(6), 2, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r4)?), Some(direct::take(&mut r5)?))?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: intdiv_like
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f7::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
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
    if let Err(exit) = ctx.binary_op(0, BinaryOp::Modulo, Reg(2), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(1, Some(Reg(2)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: intdiv_like (direct form)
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
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    { let value = direct::binary(BinaryOp::Modulo, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: outer_divide
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f8::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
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
    if let Err(exit) = ctx.move_reg(0, Reg(5), Reg(0)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(6), Reg(1)) { return exit; }
    'c2: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(5));
            ctx.direct_consume(Reg(6));
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'c2;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(5), (Reg(5), 2), (false, Reg(2)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_int(3, BinaryOp::Add, Reg(2), Reg(2), 1i32) { return exit; }
    return ctx.return_at(4, Some(Reg(2)));
    }
    return ctx.return_at(5, None);
}

static RESTARTS_U0_F8: Restarts = Restarts::new();

// PHP: outer_divide (direct form)
pub fn fast_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F8.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F8.give_up(); return None; }
    let value = fast_u0_f8_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F8.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f8_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r5, value); }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r6, value); }
    { let g = ctx.direct_function(f, FunctionId(5), 2, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r5)?), Some(direct::take(&mut r6)?))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: depth
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f9::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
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
    if let Err(exit) = ctx.binary_int(5, BinaryOp::Subtract, Reg(6), Reg(0), 1i32) { return exit; }
    'c6: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 1, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            if let Err(exit) = ctx.direct_result(6, Reg(3), value) { return exit; }
            break 'c6;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(6, FunctionId(8), (Reg(6), 1), (false, Reg(3)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(7, BinaryOp::Add, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(8, Some(Reg(2)));
    }
    return ctx.return_at(9, None);
}

static RESTARTS_U0_F9: Restarts = Restarts::new();

// PHP: depth (direct form)
pub fn fast_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F9.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F9.give_up(); return None; }
    let value = fast_u0_f9_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F9.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f9_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r6: Option<Value> = None;
    'b4: {
    if !direct::holds(BinaryOp::Identical, r0.as_ref()?, &Value::Int(0i64))? { break 'b4; }
    { let mut value = Value::Int(0i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = Value::Int(1i64); direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r6, value); }
    { let g = ctx.direct_function(f, FunctionId(8), 1, phera_aot_u0_f9::<false>)?; let value = fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r6)?))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: overflow
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f10::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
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
    if let Err(exit) = ctx.binary_int(0, BinaryOp::Add, Reg(1), Reg(0), 1i32) { return exit; }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: overflow (direct form)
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
    { let value = direct::binary(BinaryOp::Add, r0.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r1, value); }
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
    if let Err(exit) = ctx.new_array(0, Reg(0), 0) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.new_array(2, Reg(2), 0) { return exit; }
    if let Err(exit) = ctx.load_const(3, Reg(3), ConstId(4)) { return exit; }
    if ctx.load_int(Reg(4), 1i64) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.array_set(5, Reg(2), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.array_set(6, Reg(0), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(7, Reg(1), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.load_const(8, Reg(2), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.array_set(9, Reg(0), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(10, Some(Reg(0)));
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

// PHP: Shape::name
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f14::<G>(ctx, f, this.as_ref(), called, depth);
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

static RESTARTS_U0_F14: Restarts = Restarts::new();

// PHP: Shape::name (direct form)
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
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f15::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(13, value); }
    }
    'b13: {    'b11: {    'b10: {    'b9: {    'b8: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(0), Target(4)) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.assign_reg(2, Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.check_type(3, Reg(0), TypeId(30)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(2), Reg(0), Reg(3)) { return exit; }
    if let Err(exit) = ctx.fetch_this(6, Reg(3)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f14::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f14::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            if let Err(exit) = ctx.direct_result(7, Reg(4), value) { return exit; }
            break 'b11;
        }
    }
    match ctx.call_method_known(7, MethodSiteId(0), Reg(4), phera_aot_u0_f14::<G>) {
        Ok(8) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(8, Reg(3), NameId(4)) {
        Ok(9) => {}
        Ok(10) => { break 'b10; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 10 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(10, Reg(4), phera_aot_u0_f14::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(11, Reg(2), Reg(2), Reg(4)) { return exit; }
    return ctx.return_at(12, Some(Reg(2)));
    }
    return ctx.return_at(13, None);
}

static RESTARTS_U0_F15: Restarts = Restarts::new();

// PHP: Shape::describe (direct form)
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
    let mut r4: Option<Value> = None;
    'b4: {
    if r0.is_some() { break 'b4; }
    { let value = ctx.direct_const(f, ConstId(7))?; direct::set(&mut r1, value); }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r0, value); }
    if !ctx.direct_check_type(f, TypeId(30), r0.as_mut()?) { return None; }
    }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::copy(this?); direct::set(&mut r3, value); }
    'b11: {
    { let receiver = r3.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f14::<false>)?; let value = fast_u0_f14::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b11;
    }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r4.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shape::has
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f16::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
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

static RESTARTS_U0_F16: Restarts = Restarts::new();

// PHP: Shape::has (direct form)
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

// PHP: Shape::get
pub fn phera_aot_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f17::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)), ctx.direct_copy(Reg(2)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    'b10: {    'b9: {    'b7: {    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        7 => break 'b7,
        9 => break 'b9,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(2), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.assign_const(1, Reg(2), ConstId(1)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(2, Reg(5), Reg(0)) { return exit; }
    if let Err(exit) = ctx.move_reg(3, Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_path(4, Reg(7), PathId(0), FetchMode::Quiet) { return exit; }
    }
    match ctx.is_null(5, Reg(7)) {
        Ok(true) => { break 'b7; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b9;
    }
    if let Err(exit) = ctx.move_reg(7, Reg(8), Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(8, Reg(7), Reg(8)) { return exit; }
    }
    return ctx.return_at(9, Some(Reg(7)));
    }
    return ctx.return_at(10, None);
}

static RESTARTS_U0_F17: Restarts = Restarts::new();

// PHP: Shape::get (direct form)
pub fn fast_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F17.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F17.give_up(); return None; }
    let value = fast_u0_f17_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F17.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f17_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>, a2: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = a2;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r8: Option<Value> = None;
    'b2: {
    if r2.is_some() { break 'b2; }
    { let value = Value::Null; direct::set(&mut r2, value); }
    }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r5, value); }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r6, value); }
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r5.as_ref()?, r6.as_ref()?], true)?; direct::set(&mut r7, value); }
    'b9: {
    'b7: {
    if direct::is_null(r7.as_ref()?) { break 'b7; }
    break 'b9;
    }
    { let value = direct::copy(r2.as_ref()?); direct::set(&mut r8, value); }
    { let value = direct::copy(r8.as_ref()?); direct::set(&mut r7, value); }
    }
    return Some(direct::take(&mut r7)?);
    return None;
}

// PHP: Shape::enabled
pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f18::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(14, value); }
    }
    'b14: {    'b12: {    'b9: {    'b6: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        9 => break 'b9,
        12 => break 'b12,
        14 => break 'b14,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_this(0, Reg(1)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f16::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f16::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(1, Reg(2), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(1, MethodSiteId(0), Reg(2), phera_aot_u0_f16::<G>) {
        Ok(2) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(2, Reg(1), NameId(12)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(3, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(2), phera_aot_u0_f16::<G>) { return exit; }
    }
    match ctx.is_truthy(6, Reg(2)) {
        Ok(false) => { break 'b12; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(7, Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_path(8, Reg(5), PathId(0), FetchMode::Empty) { return exit; }
    }
    if let Err(exit) = ctx.unary_op(9, UnaryOp::Not, Reg(6), Reg(5)) { return exit; }
    if let Err(exit) = ctx.unary_op(10, UnaryOp::Not, Reg(7), Reg(6)) { return exit; }
    if let Err(exit) = ctx.move_reg(11, Reg(2), Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.cast(12, CastKind::Bool, Reg(2), Reg(2)) { return exit; }
    return ctx.return_at(13, Some(Reg(2)));
    }
    return ctx.return_at(14, None);
}

static RESTARTS_U0_F18: Restarts = Restarts::new();

// PHP: Shape::enabled (direct form)
pub fn fast_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F18.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F18.give_up(); return None; }
    let value = fast_u0_f18_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F18.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f18_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    'b6: {
    { let receiver = r1.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f16::<false>)?; let value = fast_u0_f16::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(direct::copy(r0.as_ref()?)))?; direct::set(&mut r2, value); }
    break 'b6;
    }
    'b12: {
    if !(direct::truthy(r2.as_ref()?)) { break 'b12; }
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r4, value); }
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r4.as_ref()?], true)?; direct::set(&mut r5, value); }
    { let value = Value::Bool(!direct::truthy(r5.as_ref()?)); direct::set(&mut r6, value); }
    { let value = Value::Bool(!direct::truthy(r6.as_ref()?)); direct::set(&mut r7, value); }
    { let value = direct::copy(r7.as_ref()?); direct::set(&mut r2, value); }
    }
    { let value = direct::cast(CastKind::Bool, r2.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Shape::count
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f19::<G>(ctx, f, this.as_ref(), called, depth);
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

static RESTARTS_U0_F19: Restarts = Restarts::new();

// PHP: Shape::count (direct form)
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
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f20::<G>(ctx, f, this.as_ref(), called, depth);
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
    if ctx.load_int(Reg(0), 2i64) { return CompiledExit::Destructors { ip: 1 }; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F20: Restarts = Restarts::new();

// PHP: Shape::unit (direct form)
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
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f21::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    'b9: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G {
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
    match ctx.init_static_call(0, (SymbolId(5), SymbolId(6)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(1, Reg(0), phera_aot_u0_f20::<G>) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f19::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f19::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(3, Reg(2), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(0), Reg(2), phera_aot_u0_f19::<G>) {
        Ok(4) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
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

static RESTARTS_U0_F21: Restarts = Restarts::new();

// PHP: Shape::both (direct form)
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
    { let (g, how, gc) = ctx.direct_static(f, 0, (0, phera_aot_u0_f20::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f20::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    'b7: {
    { let receiver = r1.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f19::<false>)?; let value = fast_u0_f19::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b7;
    }
    { let value = direct::binary(BinaryOp::Add, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Square::name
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
    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F22: Restarts = Restarts::new();

// PHP: Square::name (direct form)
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
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Square::parentName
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
    if !G {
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
    match ctx.init_static_call(0, (SymbolId(7), SymbolId(8)), ClassBinding::Forward) {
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

static RESTARTS_U0_F23: Restarts = Restarts::new();

// PHP: Square::parentName (direct form)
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
    { let (g, how, gc) = ctx.direct_static(f, 0, (0, phera_aot_u0_f14::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f14::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Untyped::value
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f24::<G>(ctx, f, this.as_ref(), called, depth);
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

static RESTARTS_U0_F24: Restarts = Restarts::new();

// PHP: Untyped::value (direct form)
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

// PHP: Dies::tag
pub fn phera_aot_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f26::<G>(ctx, f, this.as_ref(), called, depth);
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

static RESTARTS_U0_F26: Restarts = Restarts::new();

// PHP: Dies::tag (direct form)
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(3, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(4, Reg(0), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(5, Reg(1), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.echo(7, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(8, &[Reg(0), Reg(1), Reg(2)]) { return exit; }
    return ctx.return_at(11, None);
}

// PHP: Named::label
pub fn phera_aot_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f28::<G>(ctx, f, this.as_ref(), called, depth);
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

static RESTARTS_U0_F28: Restarts = Restarts::new();

// PHP: Named::label (direct form)
pub fn fast_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F28.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F28.give_up(); return None; }
    let value = fast_u0_f28_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F28.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f28_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    { let mut value = Value::Null; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Named::title
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b8: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.fetch_this(1, Reg(1)) { return exit; }
    match ctx.call_method_at(2, MethodSiteId(0), Reg(2)) {
        Ok(3) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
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
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f30::<G>(ctx, f, this.as_ref(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(15)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F30: Restarts = Restarts::new();

// PHP: First::label (direct form)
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
    { let mut value = ctx.direct_const(f, ConstId(15))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Second::label
pub fn phera_aot_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f31::<G>(ctx, f, this.as_ref(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(16)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F31: Restarts = Restarts::new();

// PHP: Second::label (direct form)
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
    { let mut value = ctx.direct_const(f, ConstId(16))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(17)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Keyed::keyType
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f33::<G>(ctx, f, this.as_ref(), called, depth);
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

static RESTARTS_U0_F33: Restarts = Restarts::new();

// PHP: Keyed::keyType (direct form)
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(18)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: run
pub fn phera_aot_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b526: {    'b524: {    'b522: {    'b519: {    'b518: {    'b517: {    'b516: {    'b514: {    'b513: {    'b512: {    'b510: {    'b507: {    'b506: {    'b505: {    'b504: {    'b502: {    'b501: {    'b500: {    'b498: {    'b495: {    'b494: {    'b490: {    'b487: {    'b486: {    'b485: {    'b484: {    'b481: {    'b474: {    'b473: {    'b471: {    'b470: {    'b467: {    'b464: {    'b463: {    'b459: {    'b456: {    'b453: {    'b450: {    'b447: {    'b444: {    'b443: {    'b442: {    'b441: {    'b434: {    'b431: {    'b422: {    'b421: {    'b419: {    'b418: {    'b415: {    'b412: {    'b411: {    'b408: {    'b406: {    'b404: {    'b403: {    'b401: {    'b398: {    'b397: {    'b394: {    'b392: {    'b391: {    'b390: {    'b389: {    'b386: {    'b379: {    'b377: {    'b376: {    'b375: {    'b374: {    'b372: {    'b371: {    'b370: {    'b369: {    'b367: {    'b364: {    'b361: {    'b358: {    'b356: {    'b353: {    'b352: {    'b349: {    'b346: {    'b345: {    'b342: {    'b341: {    'b338: {    'b336: {    'b332: {    'b331: {    'b329: {    'b324: {    'b320: {    'b316: {    'b313: {    'b312: {    'b311: {    'b310: {    'b308: {    'b305: {    'b304: {    'b303: {    'b302: {    'b300: {    'b297: {    'b296: {    'b295: {    'b294: {    'b292: {    'b289: {    'b286: {    'b283: {    'b281: {    'b278: {    'b277: {    'b274: {    'b273: {    'b271: {    'b268: {    'b267: {    'b266: {    'b265: {    'b263: {    'b260: {    'b257: {    'b254: {    'b252: {    'b249: {    'b248: {    'b244: {    'b241: {    'b240: {    'b236: {    'b234: {    'b231: {    'b230: {    'b229: {    'b227: {    'b224: {    'b223: {    'b222: {    'b221: {    'b219: {    'b217: {    'b214: {    'b213: {    'b210: {    'b209: {    'b208: {    'b207: {    'b206: {    'b205: {    'b203: {    'b202: {    'b199: {    'b198: {    'b197: {    'b196: {    'b195: {    'b194: {    'b192: {    'b191: {    'b188: {    'b187: {    'b186: {    'b185: {    'b184: {    'b183: {    'b181: {    'b178: {    'b177: {    'b174: {    'b172: {    'b171: {    'b170: {    'b168: {    'b167: {    'b165: {    'b162: {    'b161: {    'b158: {    'b157: {    'b156: {    'b151: {    'b148: {    'b147: {    'b145: {    'b144: {    'b143: {    'b139: {    'b136: {    'b135: {    'b132: {    'b131: {    'b130: {    'b129: {    'b128: {    'b127: {    'b125: {    'b122: {    'b121: {    'b118: {    'b117: {    'b116: {    'b115: {    'b114: {    'b113: {    'b111: {    'b108: {    'b107: {    'b106: {    'b105: {    'b104: {    'b101: {    'b98: {    'b97: {    'b96: {    'b95: {    'b93: {    'b90: {    'b89: {    'b88: {    'b87: {    'b85: {    'b82: {    'b81: {    'b80: {    'b79: {    'b77: {    'b74: {    'b73: {    'b72: {    'b71: {    'b70: {    'b66: {    'b65: {    'b64: {    'b62: {    'b61: {    'b60: {    'b58: {    'b55: {    'b54: {    'b49: {    'b46: {    'b45: {    'b41: {    'b38: {    'b37: {    'b34: {    'b32: {    'b31: {    'b30: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b14: {    'b11: {    'b10: {    'b6: {    'b3: {    'b2: {    'b0: {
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
        113 => break 'b113,
        114 => break 'b114,
        115 => break 'b115,
        116 => break 'b116,
        117 => break 'b117,
        118 => break 'b118,
        121 => break 'b121,
        122 => break 'b122,
        125 => break 'b125,
        127 => break 'b127,
        128 => break 'b128,
        129 => break 'b129,
        130 => break 'b130,
        131 => break 'b131,
        132 => break 'b132,
        135 => break 'b135,
        136 => break 'b136,
        139 => break 'b139,
        143 => break 'b143,
        144 => break 'b144,
        145 => break 'b145,
        147 => break 'b147,
        148 => break 'b148,
        151 => break 'b151,
        156 => break 'b156,
        157 => break 'b157,
        158 => break 'b158,
        161 => break 'b161,
        162 => break 'b162,
        165 => break 'b165,
        167 => break 'b167,
        168 => break 'b168,
        170 => break 'b170,
        171 => break 'b171,
        172 => break 'b172,
        174 => break 'b174,
        177 => break 'b177,
        178 => break 'b178,
        181 => break 'b181,
        183 => break 'b183,
        184 => break 'b184,
        185 => break 'b185,
        186 => break 'b186,
        187 => break 'b187,
        188 => break 'b188,
        191 => break 'b191,
        192 => break 'b192,
        194 => break 'b194,
        195 => break 'b195,
        196 => break 'b196,
        197 => break 'b197,
        198 => break 'b198,
        199 => break 'b199,
        202 => break 'b202,
        203 => break 'b203,
        205 => break 'b205,
        206 => break 'b206,
        207 => break 'b207,
        208 => break 'b208,
        209 => break 'b209,
        210 => break 'b210,
        213 => break 'b213,
        214 => break 'b214,
        217 => break 'b217,
        219 => break 'b219,
        221 => break 'b221,
        222 => break 'b222,
        223 => break 'b223,
        224 => break 'b224,
        227 => break 'b227,
        229 => break 'b229,
        230 => break 'b230,
        231 => break 'b231,
        234 => break 'b234,
        236 => break 'b236,
        240 => break 'b240,
        241 => break 'b241,
        244 => break 'b244,
        248 => break 'b248,
        249 => break 'b249,
        252 => break 'b252,
        254 => break 'b254,
        257 => break 'b257,
        260 => break 'b260,
        263 => break 'b263,
        265 => break 'b265,
        266 => break 'b266,
        267 => break 'b267,
        268 => break 'b268,
        271 => break 'b271,
        273 => break 'b273,
        274 => break 'b274,
        277 => break 'b277,
        278 => break 'b278,
        281 => break 'b281,
        283 => break 'b283,
        286 => break 'b286,
        289 => break 'b289,
        292 => break 'b292,
        294 => break 'b294,
        295 => break 'b295,
        296 => break 'b296,
        297 => break 'b297,
        300 => break 'b300,
        302 => break 'b302,
        303 => break 'b303,
        304 => break 'b304,
        305 => break 'b305,
        308 => break 'b308,
        310 => break 'b310,
        311 => break 'b311,
        312 => break 'b312,
        313 => break 'b313,
        316 => break 'b316,
        320 => break 'b320,
        324 => break 'b324,
        329 => break 'b329,
        331 => break 'b331,
        332 => break 'b332,
        336 => break 'b336,
        338 => break 'b338,
        341 => break 'b341,
        342 => break 'b342,
        345 => break 'b345,
        346 => break 'b346,
        349 => break 'b349,
        352 => break 'b352,
        353 => break 'b353,
        356 => break 'b356,
        358 => break 'b358,
        361 => break 'b361,
        364 => break 'b364,
        367 => break 'b367,
        369 => break 'b369,
        370 => break 'b370,
        371 => break 'b371,
        372 => break 'b372,
        374 => break 'b374,
        375 => break 'b375,
        376 => break 'b376,
        377 => break 'b377,
        379 => break 'b379,
        386 => break 'b386,
        389 => break 'b389,
        390 => break 'b390,
        391 => break 'b391,
        392 => break 'b392,
        394 => break 'b394,
        397 => break 'b397,
        398 => break 'b398,
        401 => break 'b401,
        403 => break 'b403,
        404 => break 'b404,
        406 => break 'b406,
        408 => break 'b408,
        411 => break 'b411,
        412 => break 'b412,
        415 => break 'b415,
        418 => break 'b418,
        419 => break 'b419,
        421 => break 'b421,
        422 => break 'b422,
        431 => break 'b431,
        434 => break 'b434,
        441 => break 'b441,
        442 => break 'b442,
        443 => break 'b443,
        444 => break 'b444,
        447 => break 'b447,
        450 => break 'b450,
        453 => break 'b453,
        456 => break 'b456,
        459 => break 'b459,
        463 => break 'b463,
        464 => break 'b464,
        467 => break 'b467,
        470 => break 'b470,
        471 => break 'b471,
        473 => break 'b473,
        474 => break 'b474,
        481 => break 'b481,
        484 => break 'b484,
        485 => break 'b485,
        486 => break 'b486,
        487 => break 'b487,
        490 => break 'b490,
        494 => break 'b494,
        495 => break 'b495,
        498 => break 'b498,
        500 => break 'b500,
        501 => break 'b501,
        502 => break 'b502,
        504 => break 'b504,
        505 => break 'b505,
        506 => break 'b506,
        507 => break 'b507,
        510 => break 'b510,
        512 => break 'b512,
        513 => break 'b513,
        514 => break 'b514,
        516 => break 'b516,
        517 => break 'b517,
        518 => break 'b518,
        519 => break 'b519,
        522 => break 'b522,
        524 => break 'b524,
        526 => break 'b526,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(46), 20i64) { return CompiledExit::Destructors { ip: 1 }; }
    'c1: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(1, Reg(12), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(0), (Reg(46), 1), (false, Reg(12)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(2, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 4 }; }
    if let Err(exit) = ctx.load_const(4, Reg(12), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(5, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 7 }; }
    if ctx.load_int(Reg(46), 2i64) { return CompiledExit::Destructors { ip: 8 }; }
    if ctx.load_int(Reg(47), 3i64) { return CompiledExit::Destructors { ip: 9 }; }
    'c9: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(9, Reg(12), value) { return exit; }
            break 'c9;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(1), (Reg(46), 2), (false, Reg(12)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(10, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.load_const(12, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(13, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.load_const(15, Reg(46), ConstId(20)) { return exit; }
    'c16: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(16, Reg(12), value) { return exit; }
            break 'c16;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(16, FunctionId(2), (Reg(46), 1), (false, Reg(12)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(17, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 22 }; }
    if ctx.load_int(Reg(46), 7i64) { return CompiledExit::Destructors { ip: 23 }; }
    'c23: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(23, Reg(12), value) { return exit; }
            break 'c23;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(23, FunctionId(3), (Reg(46), 1), (false, Reg(12)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(24, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(12), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(27, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 29 }; }
    match ctx.init_call(29, SymbolId(12)) {
        Ok(30) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(46), 7i64) { return CompiledExit::Destructors { ip: 31 }; }
    }
    'c31: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(31, Reg(12), value) { return exit; }
            break 'c31;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(31, FunctionId(3), (Reg(46), 1), (false, Reg(12)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(32, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared(33, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 35 }; }
    if let Err(exit) = ctx.load_const(35, Reg(46), ConstId(3)) { return exit; }
    'c36: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), None, None)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(36, Reg(12), value) { return exit; }
            break 'c36;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(36, FunctionId(4), (Reg(46), 1), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(37, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 39 }; }
    if let Err(exit) = ctx.load_const(39, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(40, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 42 }; }
    if let Err(exit) = ctx.load_const(42, Reg(46), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.load_const(43, Reg(47), ConstId(21)) { return exit; }
    'c44: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 2, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1), None)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(44, Reg(12), value) { return exit; }
            break 'c44;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(44, FunctionId(4), (Reg(46), 2), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(45, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 47 }; }
    if let Err(exit) = ctx.load_const(47, Reg(12), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(48, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 50 }; }
    if let Err(exit) = ctx.load_const(50, Reg(46), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.load_const(51, Reg(47), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.load_const(52, Reg(48), ConstId(24)) { return exit; }
    'c53: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 3, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(48)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1), Some(a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            ctx.direct_consume(Reg(48));
            if let Err(exit) = ctx.direct_result(53, Reg(12), value) { return exit; }
            break 'c53;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(53, FunctionId(4), (Reg(46), 3), (false, Reg(12)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(54, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 56 }; }
    if let Err(exit) = ctx.load_const(56, Reg(12), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(57, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 59 }; }
    match ctx.new_object(59, SymbolId(14)) {
        Ok(60) => {}
        Ok(61) => { break 'b61; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(60, ConstId(25)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(61, Reg(12), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(62, Reg(0), Reg(12)) { return exit; }
    match ctx.new_object(63, SymbolId(15)) {
        Ok(64) => {}
        Ok(65) => { break 'b65; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(64, ConstId(26)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(65, Reg(13), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(66, Reg(1), Reg(13)) { return exit; }
    if ctx.load_int(Reg(14), 0i64) { return CompiledExit::Destructors { ip: 68 }; }
    if let Err(exit) = ctx.assign_reg(68, Reg(2), Reg(14)) { return exit; }
    break 'b236;
    }
    match ctx.call_method_at(70, MethodSiteId(0), Reg(15)) {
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
    if let Err(exit) = ctx.call_prepared(72, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(73, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 75 }; }
    if let Err(exit) = ctx.load_const(75, Reg(15), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(76, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 78 }; }
    match ctx.call_method_at(78, MethodSiteId(1), Reg(15)) {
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
    if let Err(exit) = ctx.call_prepared(80, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(81, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 83 }; }
    if let Err(exit) = ctx.load_const(83, Reg(15), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(84, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 86 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(86, Reg(15), value) { return exit; }
            break 'b89;
        }
    }
    match ctx.call_method_known(86, MethodSiteId(2), Reg(15), phera_aot_u0_f23::<G>) {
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
    if let Err(exit) = ctx.call_prepared_known(88, Reg(15), phera_aot_u0_f23::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(89, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 91 }; }
    if let Err(exit) = ctx.load_const(91, Reg(15), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(92, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 94 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f15::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f15::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, None);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(94, Reg(15), value) { return exit; }
            break 'b97;
        }
    }
    match ctx.call_method_known(94, MethodSiteId(3), Reg(15), phera_aot_u0_f15::<G>) {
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
    if let Err(exit) = ctx.call_prepared_known(96, Reg(15), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(97, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 99 }; }
    if let Err(exit) = ctx.load_const(99, Reg(15), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(100, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 102 }; }
    if let Err(exit) = ctx.load_const(102, Reg(15), ConstId(26)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 1, phera_aot_u0_f15::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f15::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(103, Reg(15), value) { return exit; }
            break 'b107;
        }
    }
    match ctx.call_method_known(103, MethodSiteId(4), Reg(15), phera_aot_u0_f15::<G>) {
        Ok(104) => {}
        Ok(107) => { break 'b107; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(104, Reg(1), NameId(31)) {
        Ok(105) => {}
        Ok(106) => { break 'b106; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(105, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(106, Reg(15), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(107, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 109 }; }
    if let Err(exit) = ctx.load_const(109, Reg(15), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(110, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 112 }; }
    match ctx.init_call(112, SymbolId(16)) {
        Ok(113) => {}
        Ok(114) => { break 'b114; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(113, Reg(15), ConstId(3)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 1, phera_aot_u0_f16::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f16::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(114, Reg(15), value) { return exit; }
            break 'b118;
        }
    }
    match ctx.call_method_known(114, MethodSiteId(5), Reg(15), phera_aot_u0_f16::<G>) {
        Ok(115) => {}
        Ok(118) => { break 'b118; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(115, Reg(0), NameId(12)) {
        Ok(116) => {}
        Ok(117) => { break 'b117; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(116, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(117, Reg(15), phera_aot_u0_f16::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(118, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(119, ConstId(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(120, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(121, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 123 }; }
    if let Err(exit) = ctx.load_const(123, Reg(15), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(124, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 126 }; }
    match ctx.init_call(126, SymbolId(16)) {
        Ok(127) => {}
        Ok(128) => { break 'b128; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(127, Reg(15), ConstId(27)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), &receiver, 1, phera_aot_u0_f16::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f16::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(128, Reg(15), value) { return exit; }
            break 'b132;
        }
    }
    match ctx.call_method_known(128, MethodSiteId(6), Reg(15), phera_aot_u0_f16::<G>) {
        Ok(129) => {}
        Ok(132) => { break 'b132; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(129, Reg(0), NameId(12)) {
        Ok(130) => {}
        Ok(131) => { break 'b131; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(130, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(131, Reg(15), phera_aot_u0_f16::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(132, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(133, ConstId(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(134, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(135, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 137 }; }
    if let Err(exit) = ctx.load_const(137, Reg(15), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(138, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 140 }; }
    if let Err(exit) = ctx.load_const(140, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.load_const(141, Reg(49), ConstId(4)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(7), &receiver, 2, phera_aot_u0_f17::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(49)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f17::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0), Some(a1), None);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(142, Reg(15), value) { return exit; }
            break 'b147;
        }
    }
    match ctx.call_method_known(142, MethodSiteId(7), Reg(15), phera_aot_u0_f17::<G>) {
        Ok(143) => {}
        Ok(147) => { break 'b147; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(143, Reg(0), NameId(32)) {
        Ok(144) => {}
        Ok(145) => { break 'b145; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(144, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(145, Reg(49)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(146, Reg(15), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(147, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 149 }; }
    if let Err(exit) = ctx.load_const(149, Reg(15), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(150, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 152 }; }
    if let Err(exit) = ctx.load_const(152, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.load_const(153, Reg(50), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(154, Reg(51), ConstId(29)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), &receiver, 3, phera_aot_u0_f17::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(50)) else { direct::discard(receiver); break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(51)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f17::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0), Some(a1), Some(a2));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(155, Reg(15), value) { return exit; }
            break 'b161;
        }
    }
    match ctx.call_method_known(155, MethodSiteId(8), Reg(15), phera_aot_u0_f17::<G>) {
        Ok(156) => {}
        Ok(161) => { break 'b161; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(156, Reg(0), NameId(32)) {
        Ok(157) => {}
        Ok(158) => { break 'b158; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(157, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(158, Reg(50)) { return exit; }
    if let Err(exit) = ctx.send_value(159, Reg(51)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(160, Reg(15), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(161, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 163 }; }
    if let Err(exit) = ctx.load_const(163, Reg(15), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(164, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 166 }; }
    match ctx.init_call(166, SymbolId(16)) {
        Ok(167) => {}
        Ok(168) => { break 'b168; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(167, Reg(15), ConstId(30)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(168, Reg(52), ConstId(28)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), &receiver, 2, phera_aot_u0_f17::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f17::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0), Some(a1), None);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(169, Reg(15), value) { return exit; }
            break 'b174;
        }
    }
    match ctx.call_method_known(169, MethodSiteId(9), Reg(15), phera_aot_u0_f17::<G>) {
        Ok(170) => {}
        Ok(174) => { break 'b174; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(170, Reg(0), NameId(32)) {
        Ok(171) => {}
        Ok(172) => { break 'b172; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(171, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(172, Reg(52)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(173, Reg(15), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(174, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(175, ConstId(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(176, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(177, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 179 }; }
    if let Err(exit) = ctx.load_const(179, Reg(15), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(180, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 182 }; }
    match ctx.init_call(182, SymbolId(16)) {
        Ok(183) => {}
        Ok(184) => { break 'b184; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(183, Reg(15), ConstId(3)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(10), &receiver, 1, phera_aot_u0_f18::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f18::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(184, Reg(15), value) { return exit; }
            break 'b188;
        }
    }
    match ctx.call_method_known(184, MethodSiteId(10), Reg(15), phera_aot_u0_f18::<G>) {
        Ok(185) => {}
        Ok(188) => { break 'b188; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(185, Reg(0), NameId(33)) {
        Ok(186) => {}
        Ok(187) => { break 'b187; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(186, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(187, Reg(15), phera_aot_u0_f18::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(188, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(189, ConstId(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(190, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(191, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 193 }; }
    match ctx.init_call(193, SymbolId(16)) {
        Ok(194) => {}
        Ok(195) => { break 'b195; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(194, Reg(15), ConstId(5)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(11), &receiver, 1, phera_aot_u0_f18::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f18::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(195, Reg(15), value) { return exit; }
            break 'b199;
        }
    }
    match ctx.call_method_known(195, MethodSiteId(11), Reg(15), phera_aot_u0_f18::<G>) {
        Ok(196) => {}
        Ok(199) => { break 'b199; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(196, Reg(0), NameId(33)) {
        Ok(197) => {}
        Ok(198) => { break 'b198; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(197, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(198, Reg(15), phera_aot_u0_f18::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(199, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(200, ConstId(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(201, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(202, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 204 }; }
    match ctx.init_call(204, SymbolId(16)) {
        Ok(205) => {}
        Ok(206) => { break 'b206; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(205, Reg(15), ConstId(22)) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(12), &receiver, 1, phera_aot_u0_f18::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(15)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f18::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(206, Reg(15), value) { return exit; }
            break 'b210;
        }
    }
    match ctx.call_method_known(206, MethodSiteId(12), Reg(15), phera_aot_u0_f18::<G>) {
        Ok(207) => {}
        Ok(210) => { break 'b210; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(207, Reg(0), NameId(33)) {
        Ok(208) => {}
        Ok(209) => { break 'b209; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(208, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(209, Reg(15), phera_aot_u0_f18::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(210, Reg(15)) { return exit; }
    if let Err(exit) = ctx.send_const(211, ConstId(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared(212, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.echo(213, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 215 }; }
    if let Err(exit) = ctx.load_const(215, Reg(15), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(216, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 218 }; }
    if let Err(exit) = ctx.assign_path_from_local(218, PathId(0), Reg(2), Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 220 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(13), &receiver, 0, phera_aot_u0_f21::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f21::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(220, Reg(15), value) { return exit; }
            break 'b223;
        }
    }
    match ctx.call_method_known(220, MethodSiteId(13), Reg(15), phera_aot_u0_f21::<G>) {
        Ok(221) => {}
        Ok(223) => { break 'b223; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(221, Reg(0), NameId(34)) {
        Ok(222) => {}
        Ok(223) => { break 'b223; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(222, Reg(15), phera_aot_u0_f21::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(223, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 225 }; }
    if let Err(exit) = ctx.load_const(225, Reg(15), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(226, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 228 }; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 228, (0, phera_aot_u0_f20::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f20::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(228, Reg(15), value) { return exit; }
            break 'b230;
        }
    }
    match ctx.init_static_call(228, (SymbolId(14), SymbolId(6)), ClassBinding::Explicit) {
        Ok(229) => {}
        Ok(230) => { break 'b230; }
        Ok(231) => { break 'b231; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(229, Reg(15), phera_aot_u0_f20::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(230, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 232 }; }
    if let Err(exit) = ctx.load_const(232, Reg(15), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(233, Reg(15)) { return exit; }
    }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 235 }; }
    if let Err(exit) = ctx.inc_dec_local(235, IncDec::PostIncrement, Reg(16), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(236, BinaryOp::Less, Reg(2), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(70) { return exit; } state = 70; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(237, Reg(46), ConstId(31)) { return exit; }
    if ctx.load_int(Reg(47), 5i64) { return CompiledExit::Destructors { ip: 239 }; }
    'c239: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(239, Reg(17), value) { return exit; }
            break 'c239;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(239, FunctionId(1), (Reg(46), 2), (false, Reg(17)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(240, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 242 }; }
    if let Err(exit) = ctx.load_const(242, Reg(17), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(243, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 245 }; }
    if let Err(exit) = ctx.load_const(245, Reg(46), ConstId(32)) { return exit; }
    if ctx.load_int(Reg(47), 5i64) { return CompiledExit::Destructors { ip: 247 }; }
    'c247: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(247, Reg(18), value) { return exit; }
            break 'c247;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(247, FunctionId(1), (Reg(46), 2), (false, Reg(18)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(248, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 250 }; }
    if let Err(exit) = ctx.load_const(250, Reg(18), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(251, Reg(18)) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 253 }; }
    break 'b274;
    }
    if let Err(exit) = ctx.instance_of(254, Reg(18), Reg(17), SymbolId(17)) { return exit; }
    match ctx.is_truthy(255, Reg(18)) {
        Ok(true) => { break 'b257; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b273;
    }
    if let Err(exit) = ctx.assign_take(257, Reg(3), Reg(17)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(258, BuiltinUnary::GetClass, Reg(19), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(259, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 261 }; }
    if let Err(exit) = ctx.load_const(261, Reg(19), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(262, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 264 }; }
    match ctx.call_method_at(264, MethodSiteId(14), Reg(19)) {
        Ok(265) => {}
        Ok(267) => { break 'b267; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(265, Reg(3), NameId(35)) {
        Ok(266) => {}
        Ok(267) => { break 'b267; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(266, Reg(19)) { return exit; }
    }
    if let Err(exit) = ctx.echo(267, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 269 }; }
    if let Err(exit) = ctx.load_const(269, Reg(19), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(270, Reg(19)) { return exit; }
    }
    if ctx.clear_reg(Reg(19)) { return CompiledExit::Destructors { ip: 272 }; }
    break 'b274;
    }
    return ctx.interpret_at(273);
    }
    if ctx.load_int(Reg(46), 7i64) { return CompiledExit::Destructors { ip: 275 }; }
    if ctx.load_int(Reg(47), 0i64) { return CompiledExit::Destructors { ip: 276 }; }
    'c276: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(276, Reg(20), value) { return exit; }
            break 'c276;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(276, FunctionId(7), (Reg(46), 2), (false, Reg(20)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(277, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 279 }; }
    if let Err(exit) = ctx.load_const(279, Reg(20), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(280, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 282 }; }
    break 'b342;
    }
    if let Err(exit) = ctx.instance_of(283, Reg(20), Reg(19), SymbolId(19)) { return exit; }
    match ctx.is_truthy(284, Reg(20)) {
        Ok(true) => { break 'b286; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b341;
    }
    if let Err(exit) = ctx.assign_take(286, Reg(3), Reg(19)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(287, BuiltinUnary::GetClass, Reg(21), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(288, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 290 }; }
    if let Err(exit) = ctx.load_const(290, Reg(21), ConstId(34)) { return exit; }
    if let Err(exit) = ctx.echo(291, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 293 }; }
    match ctx.call_method_at(293, MethodSiteId(15), Reg(21)) {
        Ok(294) => {}
        Ok(296) => { break 'b296; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(294, Reg(3), NameId(36)) {
        Ok(295) => {}
        Ok(296) => { break 'b296; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(295, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.echo(296, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 298 }; }
    if let Err(exit) = ctx.load_const(298, Reg(21), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.echo(299, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 301 }; }
    match ctx.call_method_at(301, MethodSiteId(16), Reg(21)) {
        Ok(302) => {}
        Ok(304) => { break 'b304; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(302, Reg(3), NameId(35)) {
        Ok(303) => {}
        Ok(304) => { break 'b304; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(303, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.echo(304, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 306 }; }
    if let Err(exit) = ctx.load_const(306, Reg(21), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(307, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 309 }; }
    match ctx.call_method_at(309, MethodSiteId(17), Reg(21)) {
        Ok(310) => {}
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(310, Reg(3), NameId(37)) {
        Ok(311) => {}
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(311, Reg(21)) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(312, IterId(22), Reg(21)) { return exit; }
    }
    match ctx.iter_next(313, IterId(22), Reg(4), Target(338)) {
        Ok(314) => {}
        Ok(338) => { break 'b338; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(314, Reg(23), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.echo(315, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 317 }; }
    if let Err(exit) = ctx.load_const(317, Reg(23), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(318, Reg(24), (Reg(4), Reg(23)), PathId(1), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(319, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(320, &[Reg(23), Reg(24)]) { return exit; }
    if let Err(exit) = ctx.load_const(322, Reg(23), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.echo(323, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 325 }; }
    if let Err(exit) = ctx.load_const(325, Reg(23), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(326, Reg(24), (Reg(4), Reg(23)), PathId(2), FetchMode::Quiet) { return exit; }
    match ctx.is_null(327, Reg(24)) {
        Ok(true) => { break 'b329; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b331;
    }
    if let Err(exit) = ctx.load_const(329, Reg(25), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.move_reg(330, Reg(24), Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.echo(331, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(332, &[Reg(23), Reg(24)]) { return exit; }
    if let Err(exit) = ctx.load_const(334, Reg(23), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(335, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 337 }; }
    if let Some(exit) = ctx.check_yield(313) { return exit; } state = 313; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(338, IterId(22)) { return exit; }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 340 }; }
    break 'b342;
    }
    return ctx.interpret_at(341);
    }
    if ctx.load_int(Reg(46), 7i64) { return CompiledExit::Destructors { ip: 343 }; }
    if ctx.load_int(Reg(47), 3i64) { return CompiledExit::Destructors { ip: 344 }; }
    'c344: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(344, Reg(23), value) { return exit; }
            break 'c344;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(344, FunctionId(7), (Reg(46), 2), (false, Reg(23)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(345, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 347 }; }
    if let Err(exit) = ctx.load_const(347, Reg(23), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(348, Reg(23)) { return exit; }
    }
    if ctx.clear_reg(Reg(23)) { return CompiledExit::Destructors { ip: 350 }; }
    if ctx.load_int(Reg(46), 1i64) { return CompiledExit::Destructors { ip: 351 }; }
    'c351: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), None)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(351, Reg(24), value) { return exit; }
            break 'c351;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(351, FunctionId(1), (Reg(46), 1), (false, Reg(24)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(352, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 354 }; }
    if let Err(exit) = ctx.load_const(354, Reg(24), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(355, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 357 }; }
    break 'b370;
    }
    if let Err(exit) = ctx.instance_of(358, Reg(24), Reg(23), SymbolId(20)) { return exit; }
    match ctx.is_truthy(359, Reg(24)) {
        Ok(true) => { break 'b361; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b369;
    }
    if let Err(exit) = ctx.assign_take(361, Reg(3), Reg(23)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(362, BuiltinUnary::GetClass, Reg(25), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(363, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 365 }; }
    if let Err(exit) = ctx.load_const(365, Reg(25), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(366, Reg(25)) { return exit; }
    }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 368 }; }
    break 'b370;
    }
    return ctx.interpret_at(369);
    }
    match ctx.new_object(370, SymbolId(21)) {
        Ok(371) => {}
        Ok(372) => { break 'b372; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(371, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(372, Reg(5), Reg(25)) { return exit; }
    match ctx.init_call(373, SymbolId(12)) {
        Ok(374) => {}
        Ok(375) => { break 'b375; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(18), &receiver, 0, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(374, Reg(26), value) { return exit; }
            break 'b377;
        }
    }
    match ctx.call_method_known(374, MethodSiteId(18), Reg(26), phera_aot_u0_f24::<G>) {
        Ok(375) => {}
        Ok(377) => { break 'b377; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(375, Reg(5), NameId(14)) {
        Ok(376) => {}
        Ok(377) => { break 'b377; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(376, Reg(26), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(377, Reg(26)) { return exit; }
    if let Err(exit) = ctx.call_prepared(378, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 380 }; }
    if let Err(exit) = ctx.new_array(380, Reg(26), 2) { return exit; }
    if ctx.load_int(Reg(27), 1i64) { return CompiledExit::Destructors { ip: 382 }; }
    if let Err(exit) = ctx.array_push(382, Reg(26), Reg(27)) { return exit; }
    if ctx.load_int(Reg(27), 2i64) { return CompiledExit::Destructors { ip: 384 }; }
    if let Err(exit) = ctx.array_push(384, Reg(26), Reg(27)) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(385, (Reg(5), Reg(26)), PathId(3), false) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(386, &[Reg(26), Reg(27)]) { return exit; }
    match ctx.init_call(388, SymbolId(12)) {
        Ok(389) => {}
        Ok(390) => { break 'b390; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(19), &receiver, 0, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(389, Reg(26), value) { return exit; }
            break 'b392;
        }
    }
    match ctx.call_method_known(389, MethodSiteId(19), Reg(26), phera_aot_u0_f24::<G>) {
        Ok(390) => {}
        Ok(392) => { break 'b392; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(390, Reg(5), NameId(14)) {
        Ok(391) => {}
        Ok(392) => { break 'b392; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(391, Reg(26), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(392, Reg(26)) { return exit; }
    if let Err(exit) = ctx.call_prepared(393, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 395 }; }
    if ctx.load_int(Reg(46), 300i64) { return CompiledExit::Destructors { ip: 396 }; }
    'c396: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 1, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(396, Reg(26), value) { return exit; }
            break 'c396;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(396, FunctionId(8), (Reg(46), 1), (false, Reg(26)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(397, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 399 }; }
    if let Err(exit) = ctx.load_const(399, Reg(26), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(400, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 402 }; }
    match ctx.init_call(402, SymbolId(12)) {
        Ok(403) => {}
        Ok(404) => { break 'b404; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_constant(403, Reg(26), SymbolId(23)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(404, Reg(46), Reg(26)) { return exit; }
    'c405: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(405, Reg(26), value) { return exit; }
            break 'c405;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(405, FunctionId(9), (Reg(46), 1), (false, Reg(26)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(406, Reg(26)) { return exit; }
    if let Err(exit) = ctx.call_prepared(407, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 409 }; }
    if ctx.load_int(Reg(46), 41i64) { return CompiledExit::Destructors { ip: 410 }; }
    'c410: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            if let Err(exit) = ctx.direct_result(410, Reg(26), value) { return exit; }
            break 'c410;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(410, FunctionId(9), (Reg(46), 1), (false, Reg(26)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(411, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 413 }; }
    if let Err(exit) = ctx.load_const(413, Reg(26), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(414, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 416 }; }
    if let Err(exit) = ctx.new_array(416, Reg(26), 2) { return exit; }
    match ctx.new_object(417, SymbolId(24)) {
        Ok(418) => {}
        Ok(419) => { break 'b419; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(418, Reg(27)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(419, Reg(26), Reg(27)) { return exit; }
    match ctx.new_object(420, SymbolId(25)) {
        Ok(421) => {}
        Ok(422) => { break 'b422; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(421, Reg(27)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(422, Reg(26), Reg(27)) { return exit; }
    if let Err(exit) = ctx.assign_take(423, Reg(6), Reg(26)) { return exit; }
    if ctx.clear_reg(Reg(27)) { return CompiledExit::Destructors { ip: 425 }; }
    if ctx.load_int(Reg(28), 0i64) { return CompiledExit::Destructors { ip: 426 }; }
    if let Err(exit) = ctx.assign_reg(426, Reg(7), Reg(28)) { return exit; }
    if let Err(exit) = ctx.assign_const(427, Reg(8), ConstId(2)) { return exit; }
    if ctx.load_int(Reg(30), 0i64) { return CompiledExit::Destructors { ip: 429 }; }
    if let Err(exit) = ctx.assign_reg(429, Reg(2), Reg(30)) { return exit; }
    break 'b447;
    }
    if let Err(exit) = ctx.load_const(431, Reg(46), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.move_reg(432, Reg(47), Reg(2)) { return exit; }
    'c433: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(433, Reg(31), value) { return exit; }
            break 'c433;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(433, FunctionId(1), (Reg(46), 2), (false, Reg(31)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_op(434, BinaryOp::Add, (Reg(7), Reg(31)), false) { return exit; }
    if let Err(exit) = ctx.move_reg(435, Reg(32), Reg(7)) { return exit; }
    if let Err(exit) = ctx.clear_regs(436, &[Reg(31), Reg(32)]) { return exit; }
    if let Err(exit) = ctx.binary_int(438, BinaryOp::Modulo, Reg(31), Reg(2), 2i32) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(439, Reg(32), (Reg(6), Reg(31)), PathId(4), FetchMode::Read) { return exit; }
    match ctx.call_method_known(440, MethodSiteId(20), Reg(33), phera_aot_u0_f29::<G>) {
        Ok(441) => {}
        Ok(444) => { break 'b444; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(441, Reg(32), NameId(38)) {
        Ok(442) => {}
        Ok(443) => { break 'b443; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 443 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(443, Reg(33), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(444, Reg(8), Reg(33)) { return exit; }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 446 }; }
    if let Err(exit) = ctx.inc_dec_local(446, IncDec::PostIncrement, Reg(34), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(447, BinaryOp::Less, Reg(2), 600i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(431) { return exit; } state = 431; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(448, Reg(35), Reg(7)) { return exit; }
    if let Err(exit) = ctx.echo(449, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 451 }; }
    if let Err(exit) = ctx.load_const(451, Reg(35), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(452, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 454 }; }
    if let Err(exit) = ctx.move_reg(454, Reg(35), Reg(8)) { return exit; }
    if let Err(exit) = ctx.echo(455, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 457 }; }
    if let Err(exit) = ctx.load_const(457, Reg(35), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(458, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 460 }; }
    if ctx.load_int(Reg(46), 1i64) { return CompiledExit::Destructors { ip: 461 }; }
    if ctx.load_int(Reg(47), 2i64) { return CompiledExit::Destructors { ip: 462 }; }
    'c462: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 2, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(46)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(46));
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(462, Reg(35), value) { return exit; }
            break 'c462;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(462, FunctionId(1), (Reg(46), 2), (false, Reg(35)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(463, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 465 }; }
    if let Err(exit) = ctx.load_const(465, Reg(35), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(466, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 468 }; }
    if let Err(exit) = ctx.new_array(468, Reg(35), 2) { return exit; }
    match ctx.new_object(469, SymbolId(26)) {
        Ok(470) => {}
        Ok(471) => { break 'b471; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(470, Reg(36)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(471, Reg(35), Reg(36)) { return exit; }
    match ctx.new_object(472, SymbolId(27)) {
        Ok(473) => {}
        Ok(474) => { break 'b474; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(473, Reg(36)) { return exit; }
    }
    if let Err(exit) = ctx.array_push(474, Reg(35), Reg(36)) { return exit; }
    if let Err(exit) = ctx.assign_take(475, Reg(9), Reg(35)) { return exit; }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 477 }; }
    if let Err(exit) = ctx.assign_const(477, Reg(10), ConstId(6)) { return exit; }
    if ctx.load_int(Reg(38), 0i64) { return CompiledExit::Destructors { ip: 479 }; }
    if let Err(exit) = ctx.assign_reg(479, Reg(2), Reg(38)) { return exit; }
    break 'b490;
    }
    if let Err(exit) = ctx.binary_int(481, BinaryOp::Modulo, Reg(39), Reg(2), 2i32) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(482, Reg(40), (Reg(9), Reg(39)), PathId(5), FetchMode::Read) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(40)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(21), &receiver, 0, phera_aot_u0_f33::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f33::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(40));
            if let Err(exit) = ctx.direct_result(483, Reg(41), value) { return exit; }
            break 'b487;
        }
    }
    match ctx.call_method_known(483, MethodSiteId(21), Reg(41), phera_aot_u0_f33::<G>) {
        Ok(484) => {}
        Ok(487) => { break 'b487; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(484, Reg(40), NameId(17)) {
        Ok(485) => {}
        Ok(486) => { break 'b486; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 486 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(486, Reg(41), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.append_local(487, Reg(10), Reg(41)) { return exit; }
    if ctx.clear_reg(Reg(41)) { return CompiledExit::Destructors { ip: 489 }; }
    if let Err(exit) = ctx.inc_dec_local(489, IncDec::PostIncrement, Reg(42), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(490, BinaryOp::Less, Reg(2), 6i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(481) { return exit; } state = 481; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(491, Reg(46), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.move_reg(492, Reg(47), Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(493, SymbolId(28), (Reg(46), 2), Reg(43), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(494, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 496 }; }
    if let Err(exit) = ctx.load_const(496, Reg(43), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(497, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 499 }; }
    match ctx.new_object(499, SymbolId(29)) {
        Ok(500) => {}
        Ok(501) => { break 'b501; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(500, ConstId(15)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(501, Reg(43), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(502, Reg(11), Reg(43)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(22), &receiver, 0, phera_aot_u0_f26::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f26::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(503, Reg(44), value) { return exit; }
            break 'b506;
        }
    }
    match ctx.call_method_known(503, MethodSiteId(22), Reg(44), phera_aot_u0_f26::<G>) {
        Ok(504) => {}
        Ok(506) => { break 'b506; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(504, Reg(11), NameId(15)) {
        Ok(505) => {}
        Ok(506) => { break 'b506; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(505, Reg(44), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(506, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 508 }; }
    if let Err(exit) = ctx.load_const(508, Reg(44), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(509, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 511 }; }
    match ctx.new_object(511, SymbolId(29)) {
        Ok(512) => {}
        Ok(513) => { break 'b513; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(512, ConstId(16)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(513, Reg(44), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(514, Reg(11), Reg(44)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(23), &receiver, 0, phera_aot_u0_f26::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f26::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(515, Reg(44), value) { return exit; }
            break 'b518;
        }
    }
    match ctx.call_method_known(515, MethodSiteId(23), Reg(44), phera_aot_u0_f26::<G>) {
        Ok(516) => {}
        Ok(518) => { break 'b518; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(516, Reg(11), NameId(15)) {
        Ok(517) => {}
        Ok(518) => { break 'b518; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(517, Reg(44), phera_aot_u0_f26::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(518, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 520 }; }
    if let Err(exit) = ctx.load_const(520, Reg(44), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.echo(521, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 523 }; }
    if let Err(exit) = ctx.unset_path(523, PathId(7)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(524, Reg(44), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.echo(525, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 527 }; }
    return ctx.return_at(527, None);
    }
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
];
