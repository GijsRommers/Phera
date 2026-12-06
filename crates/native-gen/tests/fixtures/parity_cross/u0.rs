//! Generated native AOT unit `parity_cross.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, ClassBinding, ConstId, FunctionId, MethodSiteId, NameId, Reg, SymbolId};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b32: {    'b29: {    'b28: {    'b26: {    'b23: {    'b22: {    'b19: {    'b16: {    'b15: {    'b12: {    'b9: {    'b8: {    'b6: {    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        9 => break 'b9,
        12 => break 'b12,
        15 => break 'b15,
        16 => break 'b16,
        19 => break 'b19,
        22 => break 'b22,
        23 => break 'b23,
        26 => break 'b26,
        28 => break 'b28,
        29 => break 'b29,
        32 => break 'b32,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.interpret_at(3);
    }
    if let Err(exit) = ctx.clear_set(4, phera_bytecode::RegisterSet { first: Reg(0), others: 1 }) { return exit; }
    }
    return ctx.interpret_at(5);
    }
    if ctx.load_int(Reg(3), 21i64) { return CompiledExit::Destructors { ip: 7 }; }
    'c7: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            if let Err(exit) = ctx.direct_result(7, Reg(0), value) { return exit; }
            break 'c7;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(7, FunctionId(2), (Reg(3), 1), (false, Reg(0)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(8, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.load_const(10, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.echo(11, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 13 }; }
    if ctx.load_int(Reg(3), 3i64) { return CompiledExit::Destructors { ip: 14 }; }
    'c14: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            if let Err(exit) = ctx.direct_result(14, Reg(0), value) { return exit; }
            break 'c14;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(14, FunctionId(3), (Reg(3), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(15, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 17 }; }
    if let Err(exit) = ctx.load_const(17, Reg(0), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(18, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 20 }; }
    if ctx.load_int(Reg(3), -1i64) { return CompiledExit::Destructors { ip: 21 }; }
    'c21: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            if let Err(exit) = ctx.direct_result(21, Reg(0), value) { return exit; }
            break 'c21;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(21, FunctionId(3), (Reg(3), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(22, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 24 }; }
    if let Err(exit) = ctx.load_const(24, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.echo(25, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 27 }; }
    if let Err(exit) = ctx.call_direct_compiled(27, FunctionId(4), (Reg(3), 0), (false, Reg(0)), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(28, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 30 }; }
    if let Err(exit) = ctx.load_const(30, Reg(0), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.echo(31, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 33 }; }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 34 }; }
    return ctx.return_at(34, Some(Reg(0)));
}

// PHP: Local::name
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f1::<G>(ctx, f, this.as_ref(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(4)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: Local::name (direct form)
pub fn fast_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F1.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F1.give_up(); return None; }
    let value = fast_u0_f1_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F1.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f1_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    { let mut value = ctx.direct_const(f, ConstId(4))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Local::both
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f2::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(11, value); }
    }
    'b11: {    'b9: {    'b8: {    'b7: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 0, (0, super::u1::phera_aot_u1_f5::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = super::u1::fast_u1_f5::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(0), value) { return exit; }
            break 'b2;
        }
    }
    match ctx.init_static_call(0, (SymbolId(3), SymbolId(4)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(1, Reg(0), super::u1::phera_aot_u1_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(2, Reg(1), ConstId(5)) { return exit; }
    }
    if let Err(exit) = ctx.concat(3, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_this(4, Reg(1)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f1::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f1::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(5, Reg(2), value) { return exit; }
            break 'b9;
        }
    }
    match ctx.call_method_known(5, MethodSiteId(0), Reg(2), phera_aot_u0_f1::<G>) {
        Ok(6) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(6, Reg(1), NameId(0)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 8 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(2), phera_aot_u0_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(9, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(10, Some(Reg(0)));
    }
    return ctx.return_at(11, None);
}

static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: Local::both (direct form)
pub fn fast_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F2.give_up(); return None; }
    let value = fast_u0_f2_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let (g, how, gc) = ctx.direct_static(f, 0, (0, super::u1::phera_aot_u1_f5::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = super::u1::fast_u1_f5::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    'b9: {
    { let receiver = r1.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f1::<false>)?; let value = fast_u0_f1::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b9;
    }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: use_lib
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
    'b9: {    'b7: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_call(0, SymbolId(5)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), super::u1::phera_aot_u1_f1::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(1), Reg(1), Reg(2)) { return exit; }
    match ctx.init_call(5, SymbolId(6)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(2), super::u1::phera_aot_u1_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(7, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(8, Some(Reg(1)));
    }
    return ctx.return_at(9, None);
}

static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: use_lib (direct form)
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
    let mut r2: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0.as_ref()?));
    { let g = ctx.direct_named(f, (SymbolId(5), 0), (1, super::u1::phera_aot_u1_f1::<false>))?; let value = super::u1::fast_u1_f1::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(s0_0.take()?))?; direct::set(&mut r1, value); }
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    { let g = ctx.direct_named(f, (SymbolId(6), 5), (0, super::u1::phera_aot_u1_f3::<false>))?; let value = super::u1::fast_u1_f3::<G>(ctx, g, None, DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: guarded
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f4::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(25, value); }
    }
    'b25: {    'b24: {    'b23: {    'b21: {    'b20: {    'b19: {    'b15: {    'b14: {    'b13: {    'b10: {    'b7: {    'b6: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        10 => break 'b10,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(7)) { return exit; }
    match ctx.init_call(1, SymbolId(7)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(2, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(3, Reg(4), super::u1::phera_aot_u1_f2::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(4, Reg(3), Reg(3), Reg(4)) { return exit; }
    return ctx.return_at(5, Some(Reg(3)));
    }
    break 'b25;
    }
    if let Err(exit) = ctx.instance_of(7, Reg(4), Reg(2), SymbolId(8)) { return exit; }
    match ctx.is_truthy(8, Reg(4)) {
        Ok(true) => { break 'b10; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b24;
    }
    if let Err(exit) = ctx.assign_take(10, Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(5), ConstId(8)) { return exit; }
    match ctx.call_method_at(12, MethodSiteId(0), Reg(6)) {
        Ok(13) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(13, Reg(1), NameId(3)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(14, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.concat(15, Reg(5), Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.load_const(16, Reg(6), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.concat(17, Reg(5), Reg(5), Reg(6)) { return exit; }
    match ctx.call_method_at(18, MethodSiteId(1), Reg(6)) {
        Ok(19) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(19, Reg(1), NameId(4)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(20, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.concat(21, Reg(5), Reg(5), Reg(6)) { return exit; }
    return ctx.return_at(22, Some(Reg(5)));
    }
    break 'b25;
    }
    return ctx.interpret_at(24);
    }
    return ctx.return_at(25, None);
}

static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: guarded (direct form)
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
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut s1_0: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(7))?; direct::set(&mut r3, value); }
    s1_0 = Some(direct::copy(r0.as_ref()?));
    { let g = ctx.direct_named(f, (SymbolId(7), 1), (1, super::u1::phera_aot_u1_f2::<false>))?; let value = super::u1::fast_u1_f2::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(s1_0.take()?))?; direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: objects
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b33: {    'b31: {    'b30: {    'b29: {    'b28: {    'b27: {    'b26: {    'b22: {    'b21: {    'b20: {    'b16: {    'b15: {    'b14: {    'b11: {    'b10: {    'b9: {    'b7: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        20 => break 'b20,
        21 => break 'b21,
        22 => break 'b22,
        26 => break 'b26,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        31 => break 'b31,
        33 => break 'b33,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_static_call(0, (SymbolId(9), SymbolId(10)), ClassBinding::Explicit) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(1, ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(2), super::u1::phera_aot_u1_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(3, Reg(0), Reg(2)) { return exit; }
    match ctx.init_static_call(4, (SymbolId(11), SymbolId(10)), ClassBinding::Explicit) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(5, ConstId(11)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(3), super::u1::phera_aot_u1_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(3)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, super::u1::phera_aot_u1_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = super::u1::fast_u1_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(8, Reg(4), value) { return exit; }
            break 'b11;
        }
    }
    match ctx.call_method_known(8, MethodSiteId(0), Reg(4), super::u1::phera_aot_u1_f8::<G>) {
        Ok(9) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(9, Reg(0), NameId(7)) {
        Ok(10) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(10, Reg(4), super::u1::phera_aot_u1_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(11, Reg(5), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(12, Reg(4), Reg(4), Reg(5)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, super::u1::phera_aot_u1_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = super::u1::fast_u1_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(13, Reg(5), value) { return exit; }
            break 'b16;
        }
    }
    match ctx.call_method_known(13, MethodSiteId(1), Reg(5), super::u1::phera_aot_u1_f8::<G>) {
        Ok(14) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(14, Reg(1), NameId(7)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(5), super::u1::phera_aot_u1_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(16, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(17, Reg(5), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(18, Reg(4), Reg(4), Reg(5)) { return exit; }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f2::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f2::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(19, Reg(5), value) { return exit; }
            break 'b22;
        }
    }
    match ctx.call_method_known(19, MethodSiteId(2), Reg(5), phera_aot_u0_f2::<G>) {
        Ok(20) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(20, Reg(1), NameId(8)) {
        Ok(21) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(21, Reg(5), phera_aot_u0_f2::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(22, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(23, Reg(5), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.concat(24, Reg(4), Reg(4), Reg(5)) { return exit; }
    match ctx.new_object(25, SymbolId(11)) {
        Ok(26) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(26, Reg(5), super::u1::phera_aot_u1_f4::<G>) { return exit; }
    }
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, super::u1::phera_aot_u1_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = super::u1::fast_u1_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(27, Reg(6), value) { return exit; }
            break 'b31;
        }
    }
    match ctx.call_method_known(27, MethodSiteId(3), Reg(6), super::u1::phera_aot_u1_f6::<G>) {
        Ok(28) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(28, Reg(5), NameId(9)) {
        Ok(29) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 30 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(30, Reg(6), super::u1::phera_aot_u1_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(31, Reg(4), Reg(4), Reg(6)) { return exit; }
    return ctx.return_at(32, Some(Reg(4)));
    }
    return ctx.return_at(33, None);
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
];
