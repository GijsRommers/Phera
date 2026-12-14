//! Generated native AOT unit `parity_direct_a11.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, NativeSiteId, PathId, Reg, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, Iter, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: A11\first_key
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
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b9: {    'b5: {    'b4: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.iter_start(1, IterId(4), Reg(3)) { return exit; }
    }
    match ctx.iter_next_keyed(2, IterId(4), (Reg(2), Reg(1)), Target(5)) {
        Ok(3) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    return ctx.return_at(3, Some(Reg(2)));
    }
    if let Some(exit) = ctx.check_yield(2) { return exit; } state = 2; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(5, IterId(4)) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 7 }; }
    if ctx.load_null(Reg(5)) { return CompiledExit::Destructors { ip: 8 }; }
    return ctx.return_at(8, Some(Reg(5)));
    }
    return ctx.return_at(9, None);
    }
}

pub(crate) static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: A11\first_key (direct form)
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
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut it4 = Iter::new();
    { let value = direct::copy(r0?); direct::set(&mut r3, value); }
    direct::iter_start(&mut it4, r3.as_ref()?)?;
    'b5: {
    if !direct::iter_next_keyed(&mut it4, &mut r2, &mut r1)? { break 'b5; }
    return Some(direct::take(&mut r2)?);
    }
    direct::iter_end(&mut it4);
    direct::clear(&mut r3);
    return Some(Value::Null);
    return None;
}

// PHP: A11\same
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

pub(crate) static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: A11\same (direct form)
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
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    return Some(direct::copy(r0?));
    return None;
}

// PHP: A11\pick
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f3::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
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
    if let Err(exit) = ctx.fetch_index_at(0, Reg(3), (Reg(0), Reg(1)), PathId(0), FetchMode::Quiet) { return exit; }
    match ctx.is_null(1, Reg(3)) {
        Ok(false) => { break 'b3; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(2)) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(3)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: A11\pick (direct form)
#[inline]
pub fn fast_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F3.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F3.give_up(); return None; }
    let value = fast_u0_f3_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F3.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f3_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r3: Option<Value> = None;
    { let value = direct::index(r0?, r1?, FetchMode::Quiet)?; direct::set(&mut r3, value); }
    'b3: {
    if !direct::is_null(r3.as_ref()?) { break 'b3; }
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: A11\chain
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f4::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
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
    'c0: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(3), value) { return exit; }
            break 'c0;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(0, FunctionId(1), (Reg(0), 1), (true, Reg(3)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.move_reg(1, Reg(4), Reg(1)) { return exit; }
    'c2: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 2, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            ctx.direct_consume(Reg(4));
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'c2;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(2), (Reg(3), 2), (false, Reg(2)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    return ctx.return_at(3, Some(Reg(2)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: A11\chain (direct form)
#[inline]
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    if RESTARTS_U0_F2.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>)?; let value = fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r0?))?; direct::set(&mut r3, value); }
    { let value = direct::copy(r1?); direct::set(&mut r4, value); }
    if RESTARTS_U0_F3.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(2), 2, phera_aot_u0_f3::<false>)?; let value = fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r3.as_ref()?), Some(r4.as_ref()?))?; direct::clear(&mut r3); direct::clear(&mut r4); direct::set(&mut r2, value); }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A11\halve
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f5::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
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

pub(crate) static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: A11\halve (direct form)
#[inline]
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
    { let value = direct::binary(BinaryOp::Divide, r0.as_ref()?, &Value::Int(2i64))?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\name_of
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
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, false) { return exit; }
    }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: A11\name_of (direct form)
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
    { let value = ctx.direct_prop(f, PathId(0), r0?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\with_default
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f7::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(0), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(1, Reg(0), ConstId(3)) { return exit; }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: A11\with_default (direct form)
#[inline]
pub fn fast_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F7.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F7.give_up(); return None; }
    let value = fast_u0_f7_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F7.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f7_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    'b2: {
    if r0.is_some() { break 'b2; }
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r0, value); }
    }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: A11\twice
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F8.off() {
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
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.concat(1, Reg(2), Reg(0), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(2), Reg(2), Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(2)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F8: Restarts = Restarts::new();

// PHP: A11\twice (direct form)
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
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(4))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r0?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r1?)?; direct::set(&mut r2, value); }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A11\build
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f9::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(2), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.assign_path(2, PathId(0), Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(3, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.append_local(4, Reg(2), Reg(1)) { return exit; }
    return ctx.return_at(5, Some(Reg(2)));
    }
    return ctx.return_at(6, None);
}

pub(crate) static RESTARTS_U0_F9: Restarts = Restarts::new();

// PHP: A11\build (direct form)
#[inline]
pub fn fast_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F9.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F9.give_up(); return None; }
    let value = fast_u0_f9_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F9.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f9_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set(&mut r2, value); }
    { let value = direct::copy(r1?); direct::set(&mut r4, value); }
    { direct::assign_index(&mut r2, r0?, r4.as_ref()?)?; }
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    { direct::append(&mut r2, r1?)?; }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A11\literal
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f10::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b10: {    'b0: {
    match resume {
        0 => break 'b0,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.new_array(0, Reg(2), 65535) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(3), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.move_reg(2, Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.array_set(3, Reg(2), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.array_set(4, Reg(2), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.move_reg(5, Reg(3), Reg(1)) { return exit; }
    if let Err(exit) = ctx.array_push(6, Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(7, Reg(3), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.array_push(8, Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(9, Some(Reg(2)));
    }
    return ctx.return_at(10, None);
}

pub(crate) static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: A11\literal (direct form)
#[inline]
pub fn fast_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F10.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F10.give_up(); return None; }
    let value = fast_u0_f10_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F10.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f10_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let value = direct::new_array(65535); direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set(&mut r3, value); }
    { let value = direct::copy(r1?); direct::set(&mut r4, value); }
    { direct::array_set(&mut r2, r3.as_ref()?, r4.as_ref()?)?; }
    { direct::array_set(&mut r2, r0?, r1?)?; }
    { let value = direct::copy(r1?); direct::set(&mut r3, value); }
    { direct::array_push(&mut r2, r3.as_ref()?)?; }
    { let value = ctx.direct_const(f, ConstId(7))?; direct::set(&mut r3, value); }
    { direct::array_push(&mut r2, r3.as_ref()?)?; }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A11\grow
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f11::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)), l1.get());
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
    if let Err(exit) = ctx.append_local(0, Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.assign_path(2, PathId(1), Reg(1)) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F11: Restarts = Restarts::new();

// PHP: A11\grow (direct form)
#[inline]
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    { direct::append(&mut r0, r1?)?; }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r2, value); }
    { direct::assign_index(&mut r0, r2.as_ref()?, r1?)?; }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: A11\self_append
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f12::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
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
    if let Err(exit) = ctx.append_local(0, Reg(0), Reg(0)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::Count, Reg(1), Reg(0)) { return exit; }
    return ctx.return_at(2, Some(Reg(1)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F12: Restarts = Restarts::new();

// PHP: A11\self_append (direct form)
#[inline]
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
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    { let v0 = direct::copy(r0.as_ref()?); direct::append(&mut r0, &v0)?; }
    { let value = direct::builtin(BuiltinUnary::Count, r0.as_ref()?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\overwrite
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f13::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)), l1.get());
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.assign_path(1, PathId(0), Reg(3)) { return exit; }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F13: Restarts = Restarts::new();

// PHP: A11\overwrite (direct form)
#[inline]
pub fn fast_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F13.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F13.give_up(); return None; }
    let value = fast_u0_f13_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F13.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f13_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(9))?; direct::set(&mut r3, value); }
    { direct::assign_index(&mut r0, r1?, r3.as_ref()?)?; }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: A11\Box::setName
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f19::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F19: Restarts = Restarts::new();

// PHP: A11\Box::setName (direct form)
#[inline]
pub fn fast_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F19.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F19.give_up(); return None; }
    let value = fast_u0_f19_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F19.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f19_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Box::setRatio
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f20::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F20: Restarts = Restarts::new();

// PHP: A11\Box::setRatio (direct form)
#[inline]
pub fn fast_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F20.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F20.give_up(); return None; }
    let value = fast_u0_f20_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F20.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f20_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let mut value = Value::Null; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A11\Box::setNext
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f21::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F21: Restarts = Restarts::new();

// PHP: A11\Box::setNext (direct form)
#[inline]
pub fn fast_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F21.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F21.give_up(); return None; }
    let value = fast_u0_f21_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F21.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f21_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Box::setLabel
pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f22::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F22: Restarts = Restarts::new();

// PHP: A11\Box::setLabel (direct form)
#[inline]
pub fn fast_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F22.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F22.give_up(); return None; }
    let value = fast_u0_f22_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F22.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f22_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Box::bump
pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f23::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(1, BinaryOp::Add, Reg(2), Reg(2), 1i32) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(2, (Reg(0), Reg(2)), PathId(1), true) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(3, phera_bytecode::RegisterSet { first: Reg(0), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(4, Reg(0)) { return exit; }
    return ctx.return_at(5, Some(Reg(0)));
    }
    return ctx.return_at(6, None);
}

pub(crate) static RESTARTS_U0_F23: Restarts = Restarts::new();

// PHP: A11\Box::bump (direct form)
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
    if this.is_none() { return None; }
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r2, value); }
    { let object = this?; let v0 = r2.as_ref()?; ctx.direct_assign_prop(f, PathId(1), object, v0)?;
    }
    direct::clear(&mut r0);
    direct::clear(&mut r1);
    { let value = direct::copy(this?); direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: A11\Box::setAll
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let l2 = ctx.direct_lend(Reg(2));
        let value = fast_u0_f24::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get(), l2.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend(Reg(2), l2);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.assign_path_from_local(2, PathId(1), Reg(1), Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(3, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.assign_path_from_local(4, PathId(2), Reg(2), Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(5, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(6, Reg(3)) { return exit; }
    return ctx.return_at(7, Some(Reg(3)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F24: Restarts = Restarts::new();

// PHP: A11\Box::setAll (direct form)
#[inline]
pub fn fast_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F24.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F24.give_up(); return None; }
    let value = fast_u0_f24_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F24.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f24_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<&Value> = a2;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    { let object = this?; let v0 = r0?; let v1 = r1?; let v2 = r2?; let w0 = ctx.direct_prop_write(f, PathId(0), object, v0)?; let w1 = ctx.direct_prop_write(f, PathId(1), object, v1)?; let w2 = ctx.direct_prop_write(f, PathId(2), object, v2)?; direct::commit_prop(object, w0); direct::commit_prop(object, w1); direct::commit_prop(object, w2);
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    }
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    { let value = direct::copy(this?); direct::set(&mut r3, value); }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: A11\Box::bumpTwice
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f25::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_this() else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(1), value) { return exit; }
            break 'b5;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(1), phera_aot_u0_f23::<G>) {
        Ok(1) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(1, Reg(0)) { return exit; }
    match ctx.init_method_call(2, Reg(0), NameId(16)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 4 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(4, Reg(1), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.fetch_this(6, Reg(0)) { return exit; }
    return ctx.return_at(7, Some(Reg(0)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F25: Restarts = Restarts::new();

// PHP: A11\Box::bumpTwice (direct form)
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
    if this.is_none() { return None; }
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    'b5: {
    if RESTARTS_U0_F23.off() { return None; }
    { let receiver = this?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f23::<false>)?; let value = fast_u0_f23::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r1, value); }
    break 'b5;
    }
    direct::clear(&mut r1);
    { let value = direct::copy(this?); direct::set(&mut r0, value); }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: A11\Box::bumpThenNew
pub fn phera_aot_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b11: {    'b8: {    'b7: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        7 => break 'b7,
        8 => break 'b8,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_this() else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(2), value) { return exit; }
            break 'b5;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(2), phera_aot_u0_f23::<G>) {
        Ok(1) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(1, Reg(1)) { return exit; }
    match ctx.init_method_call(2, Reg(1), NameId(16)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 4 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(4, Reg(2), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 6 }; }
    match ctx.new_object(6, SymbolId(3)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(7, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(8, Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_this(9, Reg(3)) { return exit; }
    return ctx.return_at(10, Some(Reg(3)));
    }
    return ctx.return_at(11, None);
}

// PHP: A11\Box::renameAndBump
pub fn phera_aot_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b10: {    'b7: {    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_this() else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(2, MethodSiteId(0), Reg(2), phera_aot_u0_f23::<G>) {
        Ok(3) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(3, Reg(1)) { return exit; }
    match ctx.init_method_call(4, Reg(1), NameId(16)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 6 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(2), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.fetch_this(8, Reg(1)) { return exit; }
    return ctx.return_at(9, Some(Reg(1)));
    }
    return ctx.return_at(10, None);
}

// PHP: A11\Box::done
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f29::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(1, (Reg(0), Reg(1)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 3 }; }
    if ctx.load_bool(Reg(0), true) { return CompiledExit::Destructors { ip: 4 }; }
    return ctx.return_at(4, Some(Reg(0)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F29: Restarts = Restarts::new();

// PHP: A11\Box::done (direct form)
#[inline]
pub fn fast_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F29.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F29.give_up(); return None; }
    let value = fast_u0_f29_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F29.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f29_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(13))?; direct::set(&mut r1, value); }
    { let object = this?; let v0 = r1.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r0);
    { let mut value = Value::Bool(true); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A11\Box::nothing
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f30::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(1, (Reg(0), Reg(1)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 3 }; }
    if ctx.load_null(Reg(0)) { return CompiledExit::Destructors { ip: 4 }; }
    return ctx.return_at(4, Some(Reg(0)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F30: Restarts = Restarts::new();

// PHP: A11\Box::nothing (direct form)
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
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(15))?; direct::set(&mut r1, value); }
    { let object = this?; let v0 = r1.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r0);
    { let mut value = Value::Null; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A11\Box::__clone
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f32::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if ctx.load_int(Reg(1), 100i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_prop_at(1, (Reg(0), Reg(1)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 3 }; }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F32: Restarts = Restarts::new();

// PHP: A11\Box::__clone (direct form)
#[inline]
pub fn fast_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F32.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F32.give_up(); return None; }
    let value = fast_u0_f32_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F32.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f32_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    { let value = Value::Int(100i64); direct::set(&mut r1, value); }
    { let object = this?; let v0 = r1.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r0);
    { let mut value = Value::Null; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A11\set_on
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f33::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(1), Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F33: Restarts = Restarts::new();

// PHP: A11\set_on (direct form)
#[inline]
pub fn fast_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F33.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F33.give_up(); return None; }
    let value = fast_u0_f33_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F33.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f33_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    { let object = r0?; let v0 = r1?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r2);
    return Some(direct::copy(r0?));
    return None;
}

// PHP: A11\Point::__construct
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let l2 = ctx.direct_lend(Reg(2));
        let value = fast_u0_f34::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get(), l2.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend(Reg(2), l2);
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
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if let Err(exit) = ctx.assign_prop_at(1, (Reg(0), Reg(1)), PathId(1), true) { return exit; }
    }
    if let Err(exit) = ctx.assign_prop_at(2, (Reg(0), Reg(2)), PathId(2), true) { return exit; }
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F34: Restarts = Restarts::new();

// PHP: A11\Point::__construct (direct form)
#[inline]
pub fn fast_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F34.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F34.give_up(); return None; }
    let value = fast_u0_f34_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F34.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f34_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<&Value> = a2;
    { let object = this?; let v0 = r0?; let v1 = r1?; let v2 = r2?; let w0 = ctx.direct_prop_write(f, PathId(0), object, v0)?; let w1 = ctx.direct_prop_write(f, PathId(1), object, v1)?; let w2 = ctx.direct_prop_write(f, PathId(2), object, v2)?; direct::commit_prop(object, w0); direct::commit_prop(object, w1); direct::commit_prop(object, w2);
    }
    return Some(Value::Null);
    return None;
}

// PHP: A11\Locked::__construct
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F36: Restarts = Restarts::new();

// PHP: A11\Locked::__construct (direct form)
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
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    return Some(Value::Null);
    return None;
}

// PHP: A11\Locked::retry
pub fn phera_aot_u0_f37<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F37.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f37::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F37: Restarts = Restarts::new();

// PHP: A11\Locked::retry (direct form)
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
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Locked::own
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
    'b4: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F38: Restarts = Restarts::new();

// PHP: A11\Locked::own (direct form)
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
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Hooked::$value::set
pub fn phera_aot_u0_f40<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F40.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f40::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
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
    match ctx.guarded_native_site(0, NativeSiteId(0), Reg(2)) {
        Ok(1) => {}
        Ok(5) => { break 'b5; }
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b5;
    }
    match ctx.init_call(2, SymbolId(4)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(3, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(4, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.assign_prop_at(5, (Reg(0), Reg(2)), PathId(0), true) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(6, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if ctx.load_null(Reg(1)) { return CompiledExit::Destructors { ip: 8 }; }
    return ctx.return_at(8, Some(Reg(1)));
}

pub(crate) static RESTARTS_U0_F40: Restarts = Restarts::new();

// PHP: A11\Hooked::$value::set (direct form)
#[inline]
pub fn fast_u0_f40<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F40.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F40.give_up(); return None; }
    let value = fast_u0_f40_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F40.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f40_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = ctx.direct_native(f, SymbolId(5), &[Some(direct::copy(r0?))])?; direct::set(&mut r2, value); }
    'b5: {
    break 'b5;
    }
    { let object = this?; let v0 = r2.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let mut value = Value::Null; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A11\Hooked::put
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
    'b4: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F41: Restarts = Restarts::new();

// PHP: A11\Hooked::put (direct form)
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
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Magic::__get
pub fn phera_aot_u0_f44<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F44.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f44::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if ctx.load_null(Reg(3)) { return CompiledExit::Destructors { ip: 3 }; }
    }
    return ctx.return_at(3, Some(Reg(3)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F44: Restarts = Restarts::new();

// PHP: A11\Magic::__get (direct form)
#[inline]
pub fn fast_u0_f44<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F44.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F44.give_up(); return None; }
    let value = fast_u0_f44_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F44.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f44_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_elements(f, PathId(0), this?, &[r0?], true)?; direct::set(&mut r3, value); }
    'b3: {
    if !direct::is_null(r3.as_ref()?) { break 'b3; }
    { let value = Value::Null; direct::set(&mut r3, value); }
    }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: A11\Magic::put
pub fn phera_aot_u0_f45<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F45.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f45::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F45: Restarts = Restarts::new();

// PHP: A11\Magic::put (direct form)
#[inline]
pub fn fast_u0_f45<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F45.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F45.give_up(); return None; }
    let value = fast_u0_f45_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F45.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f45_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Dyn::put
pub fn phera_aot_u0_f46<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F46.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f46::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F46: Restarts = Restarts::new();

// PHP: A11\Dyn::put (direct form)
#[inline]
pub fn fast_u0_f46<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F46.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F46.give_up(); return None; }
    let value = fast_u0_f46_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F46.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f46_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Noisy::__construct
pub fn phera_aot_u0_f47<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F47.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f47::<G>(ctx, f, this.get(), called, depth, l0.get());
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

pub(crate) static RESTARTS_U0_F47: Restarts = Restarts::new();

// PHP: A11\Noisy::__construct (direct form)
#[inline]
pub fn fast_u0_f47<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F47.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F47.give_up(); return None; }
    let value = fast_u0_f47_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F47.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f47_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    return Some(Value::Null);
    return None;
}

// PHP: A11\Holder::hold
pub fn phera_aot_u0_f49<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f49::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F49: Restarts = Restarts::new();

// PHP: A11\Holder::hold (direct form)
#[inline]
pub fn fast_u0_f49<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F49.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F49.give_up(); return None; }
    let value = fast_u0_f49_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F49.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f49_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\Lazy::set
pub fn phera_aot_u0_f52<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F52.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f52::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.fetch_this(2, Reg(1)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F52: Restarts = Restarts::new();

// PHP: A11\Lazy::set (direct form)
#[inline]
pub fn fast_u0_f52<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F52.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F52.give_up(); return None; }
    let value = fast_u0_f52_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F52.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f52_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if this.is_none() { return None; }
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\run
pub fn phera_aot_u0_f53<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b852: {    'b849: {    'b848: {    'b846: {    'b844: {    'b843: {    'b842: {    'b841: {    'b840: {    'b836: {    'b833: {    'b832: {    'b831: {    'b830: {    'b827: {    'b825: {    'b824: {    'b823: {    'b822: {    'b820: {    'b818: {    'b817: {    'b816: {    'b815: {    'b813: {    'b812: {    'b811: {    'b810: {    'b807: {    'b806: {    'b804: {    'b801: {    'b800: {    'b798: {    'b797: {    'b796: {    'b795: {    'b792: {    'b789: {    'b787: {    'b786: {    'b784: {    'b782: {    'b781: {    'b779: {    'b776: {    'b775: {    'b773: {    'b772: {    'b771: {    'b770: {    'b767: {    'b766: {    'b764: {    'b761: {    'b760: {    'b758: {    'b757: {    'b756: {    'b755: {    'b752: {    'b751: {    'b749: {    'b746: {    'b744: {    'b743: {    'b742: {    'b741: {    'b740: {    'b737: {    'b736: {    'b734: {    'b731: {    'b730: {    'b728: {    'b725: {    'b724: {    'b722: {    'b721: {    'b720: {    'b719: {    'b717: {    'b716: {    'b714: {    'b711: {    'b710: {    'b709: {    'b708: {    'b706: {    'b703: {    'b700: {    'b697: {    'b695: {    'b694: {    'b693: {    'b692: {    'b689: {    'b687: {    'b686: {    'b684: {    'b682: {    'b679: {    'b678: {    'b677: {    'b675: {    'b672: {    'b670: {    'b669: {    'b667: {    'b664: {    'b663: {    'b660: {    'b653: {    'b652: {    'b650: {    'b647: {    'b646: {    'b645: {    'b641: {    'b638: {    'b637: {    'b635: {    'b634: {    'b633: {    'b627: {    'b623: {    'b622: {    'b621: {    'b619: {    'b616: {    'b613: {    'b612: {    'b611: {    'b610: {    'b605: {    'b604: {    'b602: {    'b599: {    'b598: {    'b596: {    'b595: {    'b594: {    'b593: {    'b591: {    'b589: {    'b586: {    'b585: {    'b583: {    'b580: {    'b579: {    'b576: {    'b573: {    'b569: {    'b568: {    'b567: {    'b564: {    'b563: {    'b562: {    'b559: {    'b558: {    'b557: {    'b556: {    'b554: {    'b551: {    'b550: {    'b548: {    'b545: {    'b544: {    'b542: {    'b541: {    'b540: {    'b535: {    'b534: {    'b533: {    'b529: {    'b526: {    'b525: {    'b523: {    'b521: {    'b519: {    'b517: {    'b516: {    'b515: {    'b510: {    'b509: {    'b507: {    'b506: {    'b505: {    'b503: {    'b502: {    'b501: {    'b500: {    'b497: {    'b495: {    'b492: {    'b491: {    'b489: {    'b486: {    'b485: {    'b483: {    'b480: {    'b479: {    'b477: {    'b474: {    'b473: {    'b472: {    'b467: {    'b464: {    'b463: {    'b461: {    'b458: {    'b457: {    'b455: {    'b452: {    'b451: {    'b450: {    'b449: {    'b447: {    'b444: {    'b443: {    'b442: {    'b441: {    'b439: {    'b436: {    'b433: {    'b430: {    'b428: {    'b425: {    'b424: {    'b423: {    'b418: {    'b417: {    'b416: {    'b414: {    'b413: {    'b412: {    'b411: {    'b409: {    'b408: {    'b406: {    'b403: {    'b402: {    'b401: {    'b400: {    'b398: {    'b395: {    'b392: {    'b389: {    'b387: {    'b386: {    'b385: {    'b384: {    'b381: {    'b378: {    'b377: {    'b375: {    'b374: {    'b372: {    'b369: {    'b368: {    'b366: {    'b365: {    'b363: {    'b362: {    'b361: {    'b360: {    'b357: {    'b355: {    'b354: {    'b353: {    'b351: {    'b350: {    'b349: {    'b348: {    'b345: {    'b342: {    'b341: {    'b339: {    'b338: {    'b336: {    'b333: {    'b332: {    'b330: {    'b327: {    'b326: {    'b324: {    'b321: {    'b320: {    'b318: {    'b316: {    'b315: {    'b314: {    'b313: {    'b311: {    'b310: {    'b309: {    'b308: {    'b306: {    'b301: {    'b300: {    'b299: {    'b294: {    'b293: {    'b292: {    'b288: {    'b287: {    'b286: {    'b285: {    'b283: {    'b280: {    'b279: {    'b278: {    'b277: {    'b275: {    'b272: {    'b269: {    'b266: {    'b264: {    'b261: {    'b260: {    'b259: {    'b256: {    'b249: {    'b246: {    'b245: {    'b243: {    'b240: {    'b237: {    'b230: {    'b229: {    'b225: {    'b222: {    'b221: {    'b218: {    'b215: {    'b214: {    'b212: {    'b209: {    'b208: {    'b206: {    'b201: {    'b198: {    'b197: {    'b196: {    'b192: {    'b189: {    'b188: {    'b187: {    'b183: {    'b180: {    'b179: {    'b178: {    'b174: {    'b172: {    'b169: {    'b168: {    'b167: {    'b163: {    'b160: {    'b159: {    'b158: {    'b154: {    'b151: {    'b150: {    'b149: {    'b145: {    'b142: {    'b141: {    'b140: {    'b136: {    'b133: {    'b132: {    'b131: {    'b128: {    'b125: {    'b124: {    'b122: {    'b119: {    'b118: {    'b117: {    'b116: {    'b115: {    'b113: {    'b110: {    'b107: {    'b104: {    'b102: {    'b98: {    'b95: {    'b94: {    'b93: {    'b92: {    'b90: {    'b88: {    'b87: {    'b83: {    'b81: {    'b80: {    'b77: {    'b76: {    'b72: {    'b70: {    'b68: {    'b65: {    'b64: {    'b60: {    'b57: {    'b56: {    'b53: {    'b50: {    'b49: {    'b47: {    'b44: {    'b43: {    'b40: {    'b37: {    'b36: {    'b33: {    'b30: {    'b29: {    'b25: {    'b22: {    'b21: {    'b17: {    'b14: {    'b13: {    'b9: {    'b6: {    'b5: {    'b4: {    'b0: {
    match state {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        9 => break 'b9,
        13 => break 'b13,
        14 => break 'b14,
        17 => break 'b17,
        21 => break 'b21,
        22 => break 'b22,
        25 => break 'b25,
        29 => break 'b29,
        30 => break 'b30,
        33 => break 'b33,
        36 => break 'b36,
        37 => break 'b37,
        40 => break 'b40,
        43 => break 'b43,
        44 => break 'b44,
        47 => break 'b47,
        49 => break 'b49,
        50 => break 'b50,
        53 => break 'b53,
        56 => break 'b56,
        57 => break 'b57,
        60 => break 'b60,
        64 => break 'b64,
        65 => break 'b65,
        68 => break 'b68,
        70 => break 'b70,
        72 => break 'b72,
        76 => break 'b76,
        77 => break 'b77,
        80 => break 'b80,
        81 => break 'b81,
        83 => break 'b83,
        87 => break 'b87,
        88 => break 'b88,
        90 => break 'b90,
        92 => break 'b92,
        93 => break 'b93,
        94 => break 'b94,
        95 => break 'b95,
        98 => break 'b98,
        102 => break 'b102,
        104 => break 'b104,
        107 => break 'b107,
        110 => break 'b110,
        113 => break 'b113,
        115 => break 'b115,
        116 => break 'b116,
        117 => break 'b117,
        118 => break 'b118,
        119 => break 'b119,
        122 => break 'b122,
        124 => break 'b124,
        125 => break 'b125,
        128 => break 'b128,
        131 => break 'b131,
        132 => break 'b132,
        133 => break 'b133,
        136 => break 'b136,
        140 => break 'b140,
        141 => break 'b141,
        142 => break 'b142,
        145 => break 'b145,
        149 => break 'b149,
        150 => break 'b150,
        151 => break 'b151,
        154 => break 'b154,
        158 => break 'b158,
        159 => break 'b159,
        160 => break 'b160,
        163 => break 'b163,
        167 => break 'b167,
        168 => break 'b168,
        169 => break 'b169,
        172 => break 'b172,
        174 => break 'b174,
        178 => break 'b178,
        179 => break 'b179,
        180 => break 'b180,
        183 => break 'b183,
        187 => break 'b187,
        188 => break 'b188,
        189 => break 'b189,
        192 => break 'b192,
        196 => break 'b196,
        197 => break 'b197,
        198 => break 'b198,
        201 => break 'b201,
        206 => break 'b206,
        208 => break 'b208,
        209 => break 'b209,
        212 => break 'b212,
        214 => break 'b214,
        215 => break 'b215,
        218 => break 'b218,
        221 => break 'b221,
        222 => break 'b222,
        225 => break 'b225,
        229 => break 'b229,
        230 => break 'b230,
        237 => break 'b237,
        240 => break 'b240,
        243 => break 'b243,
        245 => break 'b245,
        246 => break 'b246,
        249 => break 'b249,
        256 => break 'b256,
        259 => break 'b259,
        260 => break 'b260,
        261 => break 'b261,
        264 => break 'b264,
        266 => break 'b266,
        269 => break 'b269,
        272 => break 'b272,
        275 => break 'b275,
        277 => break 'b277,
        278 => break 'b278,
        279 => break 'b279,
        280 => break 'b280,
        283 => break 'b283,
        285 => break 'b285,
        286 => break 'b286,
        287 => break 'b287,
        288 => break 'b288,
        292 => break 'b292,
        293 => break 'b293,
        294 => break 'b294,
        299 => break 'b299,
        300 => break 'b300,
        301 => break 'b301,
        306 => break 'b306,
        308 => break 'b308,
        309 => break 'b309,
        310 => break 'b310,
        311 => break 'b311,
        313 => break 'b313,
        314 => break 'b314,
        315 => break 'b315,
        316 => break 'b316,
        318 => break 'b318,
        320 => break 'b320,
        321 => break 'b321,
        324 => break 'b324,
        326 => break 'b326,
        327 => break 'b327,
        330 => break 'b330,
        332 => break 'b332,
        333 => break 'b333,
        336 => break 'b336,
        338 => break 'b338,
        339 => break 'b339,
        341 => break 'b341,
        342 => break 'b342,
        345 => break 'b345,
        348 => break 'b348,
        349 => break 'b349,
        350 => break 'b350,
        351 => break 'b351,
        353 => break 'b353,
        354 => break 'b354,
        355 => break 'b355,
        357 => break 'b357,
        360 => break 'b360,
        361 => break 'b361,
        362 => break 'b362,
        363 => break 'b363,
        365 => break 'b365,
        366 => break 'b366,
        368 => break 'b368,
        369 => break 'b369,
        372 => break 'b372,
        374 => break 'b374,
        375 => break 'b375,
        377 => break 'b377,
        378 => break 'b378,
        381 => break 'b381,
        384 => break 'b384,
        385 => break 'b385,
        386 => break 'b386,
        387 => break 'b387,
        389 => break 'b389,
        392 => break 'b392,
        395 => break 'b395,
        398 => break 'b398,
        400 => break 'b400,
        401 => break 'b401,
        402 => break 'b402,
        403 => break 'b403,
        406 => break 'b406,
        408 => break 'b408,
        409 => break 'b409,
        411 => break 'b411,
        412 => break 'b412,
        413 => break 'b413,
        414 => break 'b414,
        416 => break 'b416,
        417 => break 'b417,
        418 => break 'b418,
        423 => break 'b423,
        424 => break 'b424,
        425 => break 'b425,
        428 => break 'b428,
        430 => break 'b430,
        433 => break 'b433,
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
        455 => break 'b455,
        457 => break 'b457,
        458 => break 'b458,
        461 => break 'b461,
        463 => break 'b463,
        464 => break 'b464,
        467 => break 'b467,
        472 => break 'b472,
        473 => break 'b473,
        474 => break 'b474,
        477 => break 'b477,
        479 => break 'b479,
        480 => break 'b480,
        483 => break 'b483,
        485 => break 'b485,
        486 => break 'b486,
        489 => break 'b489,
        491 => break 'b491,
        492 => break 'b492,
        495 => break 'b495,
        497 => break 'b497,
        500 => break 'b500,
        501 => break 'b501,
        502 => break 'b502,
        503 => break 'b503,
        505 => break 'b505,
        506 => break 'b506,
        507 => break 'b507,
        509 => break 'b509,
        510 => break 'b510,
        515 => break 'b515,
        516 => break 'b516,
        517 => break 'b517,
        519 => break 'b519,
        521 => break 'b521,
        523 => break 'b523,
        525 => break 'b525,
        526 => break 'b526,
        529 => break 'b529,
        533 => break 'b533,
        534 => break 'b534,
        535 => break 'b535,
        540 => break 'b540,
        541 => break 'b541,
        542 => break 'b542,
        544 => break 'b544,
        545 => break 'b545,
        548 => break 'b548,
        550 => break 'b550,
        551 => break 'b551,
        554 => break 'b554,
        556 => break 'b556,
        557 => break 'b557,
        558 => break 'b558,
        559 => break 'b559,
        562 => break 'b562,
        563 => break 'b563,
        564 => break 'b564,
        567 => break 'b567,
        568 => break 'b568,
        569 => break 'b569,
        573 => break 'b573,
        576 => break 'b576,
        579 => break 'b579,
        580 => break 'b580,
        583 => break 'b583,
        585 => break 'b585,
        586 => break 'b586,
        589 => break 'b589,
        591 => break 'b591,
        593 => break 'b593,
        594 => break 'b594,
        595 => break 'b595,
        596 => break 'b596,
        598 => break 'b598,
        599 => break 'b599,
        602 => break 'b602,
        604 => break 'b604,
        605 => break 'b605,
        610 => break 'b610,
        611 => break 'b611,
        612 => break 'b612,
        613 => break 'b613,
        616 => break 'b616,
        619 => break 'b619,
        621 => break 'b621,
        622 => break 'b622,
        623 => break 'b623,
        627 => break 'b627,
        633 => break 'b633,
        634 => break 'b634,
        635 => break 'b635,
        637 => break 'b637,
        638 => break 'b638,
        641 => break 'b641,
        645 => break 'b645,
        646 => break 'b646,
        647 => break 'b647,
        650 => break 'b650,
        652 => break 'b652,
        653 => break 'b653,
        660 => break 'b660,
        663 => break 'b663,
        664 => break 'b664,
        667 => break 'b667,
        669 => break 'b669,
        670 => break 'b670,
        672 => break 'b672,
        675 => break 'b675,
        677 => break 'b677,
        678 => break 'b678,
        679 => break 'b679,
        682 => break 'b682,
        684 => break 'b684,
        686 => break 'b686,
        687 => break 'b687,
        689 => break 'b689,
        692 => break 'b692,
        693 => break 'b693,
        694 => break 'b694,
        695 => break 'b695,
        697 => break 'b697,
        700 => break 'b700,
        703 => break 'b703,
        706 => break 'b706,
        708 => break 'b708,
        709 => break 'b709,
        710 => break 'b710,
        711 => break 'b711,
        714 => break 'b714,
        716 => break 'b716,
        717 => break 'b717,
        719 => break 'b719,
        720 => break 'b720,
        721 => break 'b721,
        722 => break 'b722,
        724 => break 'b724,
        725 => break 'b725,
        728 => break 'b728,
        730 => break 'b730,
        731 => break 'b731,
        734 => break 'b734,
        736 => break 'b736,
        737 => break 'b737,
        740 => break 'b740,
        741 => break 'b741,
        742 => break 'b742,
        743 => break 'b743,
        744 => break 'b744,
        746 => break 'b746,
        749 => break 'b749,
        751 => break 'b751,
        752 => break 'b752,
        755 => break 'b755,
        756 => break 'b756,
        757 => break 'b757,
        758 => break 'b758,
        760 => break 'b760,
        761 => break 'b761,
        764 => break 'b764,
        766 => break 'b766,
        767 => break 'b767,
        770 => break 'b770,
        771 => break 'b771,
        772 => break 'b772,
        773 => break 'b773,
        775 => break 'b775,
        776 => break 'b776,
        779 => break 'b779,
        781 => break 'b781,
        782 => break 'b782,
        784 => break 'b784,
        786 => break 'b786,
        787 => break 'b787,
        789 => break 'b789,
        792 => break 'b792,
        795 => break 'b795,
        796 => break 'b796,
        797 => break 'b797,
        798 => break 'b798,
        800 => break 'b800,
        801 => break 'b801,
        804 => break 'b804,
        806 => break 'b806,
        807 => break 'b807,
        810 => break 'b810,
        811 => break 'b811,
        812 => break 'b812,
        813 => break 'b813,
        815 => break 'b815,
        816 => break 'b816,
        817 => break 'b817,
        818 => break 'b818,
        820 => break 'b820,
        822 => break 'b822,
        823 => break 'b823,
        824 => break 'b824,
        825 => break 'b825,
        827 => break 'b827,
        830 => break 'b830,
        831 => break 'b831,
        832 => break 'b832,
        833 => break 'b833,
        836 => break 'b836,
        840 => break 'b840,
        841 => break 'b841,
        842 => break 'b842,
        843 => break 'b843,
        844 => break 'b844,
        846 => break 'b846,
        848 => break 'b848,
        849 => break 'b849,
        852 => break 'b852,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(0), ConstId(23)) { return exit; }
    if ctx.load_int(Reg(25), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    if let Err(exit) = ctx.assign_reg(2, Reg(1), Reg(25)) { return exit; }
    break 'b70;
    }
    'c4: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(4, Reg(26), value) { return exit; }
            break 'c4;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(4, FunctionId(0), (Reg(0), 1), (true, Reg(26)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(5, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 7 }; }
    if let Err(exit) = ctx.load_const(7, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(8, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.move_reg(10, Reg(94), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(95), ConstId(25)) { return exit; }
    'c12: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 2, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(12, Reg(26), value) { return exit; }
            break 'c12;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(12, FunctionId(2), (Reg(94), 2), (false, Reg(26)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(13, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.load_const(15, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(16, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 18 }; }
    if let Err(exit) = ctx.move_reg(18, Reg(94), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(19, Reg(95), ConstId(26)) { return exit; }
    'c20: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 2, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(20, Reg(26), value) { return exit; }
            break 'c20;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(20, FunctionId(2), (Reg(94), 2), (false, Reg(26)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(21, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 23 }; }
    if let Err(exit) = ctx.load_const(23, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(24, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.move_reg(26, Reg(94), Reg(0)) { return exit; }
    if ctx.load_int(Reg(95), 7i64) { return CompiledExit::Destructors { ip: 28 }; }
    'c28: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 2, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(28, Reg(26), value) { return exit; }
            break 'c28;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(28, FunctionId(3), (Reg(94), 2), (false, Reg(26)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(29, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 31 }; }
    if let Err(exit) = ctx.load_const(31, Reg(26), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(32, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 34 }; }
    if ctx.load_int(Reg(94), 3i64) { return CompiledExit::Destructors { ip: 35 }; }
    'c35: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(35, Reg(26), value) { return exit; }
            break 'c35;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(35, FunctionId(4), (Reg(94), 1), (false, Reg(26)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(36, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 38 }; }
    if let Err(exit) = ctx.load_const(38, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(39, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 41 }; }
    if let Err(exit) = ctx.load_const(41, Reg(94), ConstId(27)) { return exit; }
    'c42: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(42, Reg(26), value) { return exit; }
            break 'c42;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(42, FunctionId(4), (Reg(94), 1), (false, Reg(26)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(43, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 45 }; }
    if let Err(exit) = ctx.load_const(45, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(46, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 48 }; }
    'c48: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 0, phera_aot_u0_f7::<false>) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, None)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(48, Reg(26), value) { return exit; }
            break 'c48;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(48, FunctionId(6), (Reg(94), 0), (false, Reg(26)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(49, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Err(exit) = ctx.load_const(51, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(52, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 54 }; }
    if let Err(exit) = ctx.load_const(54, Reg(94), ConstId(28)) { return exit; }
    'c55: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 1, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(55, Reg(26), value) { return exit; }
            break 'c55;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(55, FunctionId(6), (Reg(94), 1), (false, Reg(26)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(56, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 58 }; }
    if let Err(exit) = ctx.load_const(58, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(59, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 61 }; }
    if let Err(exit) = ctx.load_const(61, Reg(94), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.load_const(62, Reg(95), ConstId(6)) { return exit; }
    'c63: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(63, Reg(26), value) { return exit; }
            break 'c63;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(63, FunctionId(7), (Reg(94), 2), (false, Reg(26)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(64, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 66 }; }
    if let Err(exit) = ctx.load_const(66, Reg(26), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(67, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 69 }; }
    if let Err(exit) = ctx.inc_dec_local(69, IncDec::PostIncrement, Reg(27), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(70, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(4) { return exit; } state = 4; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    'c71: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(71, Reg(28), value) { return exit; }
            break 'c71;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(71, FunctionId(1), (Reg(0), 1), (true, Reg(28)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_take(72, Reg(2), Reg(28)) { return exit; }
    if let Err(exit) = ctx.load_const(73, Reg(29), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.load_const(74, Reg(30), ConstId(30)) { return exit; }
    if let Err(exit) = ctx.assign_path(75, PathId(0), Reg(30)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(76, phera_bytecode::RegisterSet { first: Reg(29), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(77, Reg(29), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(78, Reg(30), (Reg(0), Reg(29)), PathId(1), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(79, Reg(30)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(80, phera_bytecode::RegisterSet { first: Reg(29), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(81, Reg(29), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(82, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 84 }; }
    if let Err(exit) = ctx.load_const(84, Reg(29), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(85, Reg(30), (Reg(2), Reg(29)), PathId(2), FetchMode::Read) { return exit; }
    if let Err(exit) = ctx.echo(86, Reg(30)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(87, phera_bytecode::RegisterSet { first: Reg(29), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(88, Reg(29), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(89, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 91 }; }
    match ctx.new_object(91, SymbolId(12)) {
        Ok(92) => {}
        Ok(93) => { break 'b93; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(92, Reg(94)) { return exit; }
    }
    'c93: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(93, Reg(30), value) { return exit; }
            break 'c93;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(93, FunctionId(5), (Reg(94), 1), (false, Reg(30)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(94, Reg(30)) { return exit; }
    }
    if ctx.clear_reg(Reg(30)) { return CompiledExit::Destructors { ip: 96 }; }
    if let Err(exit) = ctx.load_const(96, Reg(29), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(97, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 99 }; }
    if let Err(exit) = ctx.load_const(99, Reg(94), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.load_const(100, Reg(95), ConstId(5)) { return exit; }
    'c101: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(101, Reg(30), value) { return exit; }
            break 'c101;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(101, FunctionId(7), (Reg(94), 2), (false, Reg(30)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(30)) { return CompiledExit::Destructors { ip: 103 }; }
    break 'b125;
    }
    if let Err(exit) = ctx.instance_of(104, Reg(30), Reg(29), SymbolId(13)) { return exit; }
    match ctx.is_truthy(105, Reg(30)) {
        Ok(true) => { break 'b107; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b124;
    }
    if let Err(exit) = ctx.assign_take(107, Reg(3), Reg(29)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(108, BuiltinUnary::GetClass, Reg(31), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(109, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 111 }; }
    if let Err(exit) = ctx.load_const(111, Reg(31), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(112, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 114 }; }
    match ctx.call_method_at(114, MethodSiteId(0), Reg(94)) {
        Ok(115) => {}
        Ok(117) => { break 'b117; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(115, Reg(3), NameId(47)) {
        Ok(116) => {}
        Ok(117) => { break 'b117; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(116, Reg(94)) { return exit; }
    }
    match ctx.call_native_site(117, NativeSiteId(0), Reg(31)) {
        Ok(118) => {}
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.echo(118, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 120 }; }
    if let Err(exit) = ctx.load_const(120, Reg(31), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(121, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 123 }; }
    break 'b125;
    }
    return ctx.interpret_at(124);
    }
    if ctx.load_int(Reg(31), 0i64) { return CompiledExit::Destructors { ip: 126 }; }
    if let Err(exit) = ctx.assign_reg(126, Reg(1), Reg(31)) { return exit; }
    break 'b174;
    }
    if let Err(exit) = ctx.load_const(128, Reg(97), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.move_reg(129, Reg(98), Reg(1)) { return exit; }
    'c130: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(130, Reg(94), value) { return exit; }
            break 'c130;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(130, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(131, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(132, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 134 }; }
    if let Err(exit) = ctx.load_const(134, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(135, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 137 }; }
    if ctx.load_int(Reg(97), 5i64) { return CompiledExit::Destructors { ip: 138 }; }
    if let Err(exit) = ctx.load_const(138, Reg(98), ConstId(34)) { return exit; }
    'c139: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(139, Reg(94), value) { return exit; }
            break 'c139;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(139, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(140, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(141, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 143 }; }
    if let Err(exit) = ctx.load_const(143, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(144, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 146 }; }
    if let Err(exit) = ctx.load_const(146, Reg(97), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.load_const(147, Reg(98), ConstId(34)) { return exit; }
    'c148: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(148, Reg(94), value) { return exit; }
            break 'c148;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(148, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(149, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(150, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 152 }; }
    if let Err(exit) = ctx.load_const(152, Reg(32), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(153, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 155 }; }
    if let Err(exit) = ctx.load_const(155, Reg(97), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.move_reg(156, Reg(98), Reg(1)) { return exit; }
    'c157: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 2, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(157, Reg(94), value) { return exit; }
            break 'c157;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(157, FunctionId(9), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(158, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(159, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 161 }; }
    if let Err(exit) = ctx.load_const(161, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(162, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 164 }; }
    if ctx.load_int(Reg(97), 3i64) { return CompiledExit::Destructors { ip: 165 }; }
    if let Err(exit) = ctx.load_const(165, Reg(98), ConstId(34)) { return exit; }
    'c166: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 2, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(166, Reg(94), value) { return exit; }
            break 'c166;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(166, FunctionId(9), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(167, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(168, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 170 }; }
    if let Err(exit) = ctx.load_const(170, Reg(32), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(171, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 173 }; }
    if let Err(exit) = ctx.inc_dec_local(173, IncDec::PostIncrement, Reg(33), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(174, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(128) { return exit; } state = 128; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(97), true) { return CompiledExit::Destructors { ip: 176 }; }
    if let Err(exit) = ctx.load_const(176, Reg(98), ConstId(36)) { return exit; }
    'c177: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(177, Reg(94), value) { return exit; }
            break 'c177;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(177, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(178, SymbolId(15), (Reg(94), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(179, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 181 }; }
    if let Err(exit) = ctx.load_const(181, Reg(34), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(182, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 184 }; }
    if ctx.load_null(Reg(97)) { return CompiledExit::Destructors { ip: 185 }; }
    if let Err(exit) = ctx.load_const(185, Reg(98), ConstId(37)) { return exit; }
    'c186: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(186, Reg(94), value) { return exit; }
            break 'c186;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(186, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(187, SymbolId(15), (Reg(94), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(188, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 190 }; }
    if let Err(exit) = ctx.load_const(190, Reg(34), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(191, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 193 }; }
    if let Err(exit) = ctx.load_const(193, Reg(97), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.load_const(194, Reg(98), ConstId(39)) { return exit; }
    'c195: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(195, Reg(94), value) { return exit; }
            break 'c195;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(195, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(196, SymbolId(15), (Reg(94), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(197, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 199 }; }
    if let Err(exit) = ctx.load_const(199, Reg(34), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(200, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 202 }; }
    if let Err(exit) = ctx.assign_const(202, Reg(4), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.move_reg(203, Reg(94), Reg(4)) { return exit; }
    if ctx.load_int(Reg(95), 3i64) { return CompiledExit::Destructors { ip: 205 }; }
    'c205: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(205, Reg(35), value) { return exit; }
            break 'c205;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(205, FunctionId(10), (Reg(94), 2), (false, Reg(35)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_take(206, Reg(5), Reg(35)) { return exit; }
    match ctx.call_native_site(207, NativeSiteId(1), Reg(36)) {
        Ok(208) => {}
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.echo(208, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 210 }; }
    if let Err(exit) = ctx.load_const(210, Reg(36), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(211, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 213 }; }
    match ctx.call_native_site(213, NativeSiteId(2), Reg(36)) {
        Ok(214) => {}
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.echo(214, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 216 }; }
    if let Err(exit) = ctx.load_const(216, Reg(36), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(217, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 219 }; }
    if let Err(exit) = ctx.load_const(219, Reg(94), ConstId(40)) { return exit; }
    'c220: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(220, Reg(36), value) { return exit; }
            break 'c220;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(220, FunctionId(11), (Reg(94), 1), (false, Reg(36)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(221, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 223 }; }
    if let Err(exit) = ctx.load_const(223, Reg(36), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(224, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 226 }; }
    if let Err(exit) = ctx.assign_const(226, Reg(6), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.new_array(227, Reg(37), 2) { return exit; }
    if let Err(exit) = ctx.make_reference(228, Reg(38), PathId(3)) { return exit; }
    }
    return ctx.interpret_at(229);
    }
    if let Err(exit) = ctx.load_const(230, Reg(38), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.array_push(231, Reg(37), Reg(38)) { return exit; }
    if let Err(exit) = ctx.assign_take(232, Reg(7), Reg(37)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 234 }; }
    if let Err(exit) = ctx.move_reg(234, Reg(94), Reg(7)) { return exit; }
    if ctx.load_int(Reg(95), 0i64) { return CompiledExit::Destructors { ip: 236 }; }
    'c236: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 2, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(236, Reg(39), value) { return exit; }
            break 'c236;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(236, FunctionId(12), (Reg(94), 2), (false, Reg(39)), phera_aot_u0_f13::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_take(237, Reg(8), Reg(39)) { return exit; }
    if let Err(exit) = ctx.move_reg(238, Reg(40), Reg(6)) { return exit; }
    if let Err(exit) = ctx.echo(239, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 241 }; }
    if let Err(exit) = ctx.load_const(241, Reg(40), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(242, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 244 }; }
    match ctx.call_native_site(244, NativeSiteId(3), Reg(40)) {
        Ok(245) => {}
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.echo(245, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 247 }; }
    if let Err(exit) = ctx.load_const(247, Reg(40), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(248, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 250 }; }
    if let Err(exit) = ctx.new_array(250, Reg(40), 65535) { return exit; }
    if let Err(exit) = ctx.fetch_constant(251, Reg(41), SymbolId(21)) { return exit; }
    if let Err(exit) = ctx.load_const(252, Reg(42), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.array_set(253, Reg(40), Reg(41), Reg(42)) { return exit; }
    if let Err(exit) = ctx.assign_take(254, Reg(9), Reg(40)) { return exit; }
    if let Err(exit) = ctx.clear_set(255, phera_bytecode::RegisterSet { first: Reg(41), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(256, Reg(97), Reg(9)) { return exit; }
    if let Err(exit) = ctx.load_const(257, Reg(98), ConstId(44)) { return exit; }
    'c258: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(98)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result(258, Reg(94), value) { return exit; }
            break 'c258;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(258, FunctionId(10), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(259, SymbolId(15), (Reg(94), 1), Reg(44), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(260, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 262 }; }
    if let Err(exit) = ctx.load_const(262, Reg(44), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(263, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 265 }; }
    break 'b286;
    }
    if let Err(exit) = ctx.instance_of(266, Reg(44), Reg(43), SymbolId(22)) { return exit; }
    match ctx.is_truthy(267, Reg(44)) {
        Ok(true) => { break 'b269; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b285;
    }
    if let Err(exit) = ctx.assign_take(269, Reg(3), Reg(43)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(270, BuiltinUnary::GetClass, Reg(45), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(271, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 273 }; }
    if let Err(exit) = ctx.load_const(273, Reg(45), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(274, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 276 }; }
    match ctx.call_method_at(276, MethodSiteId(1), Reg(45)) {
        Ok(277) => {}
        Ok(279) => { break 'b279; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(277, Reg(3), NameId(47)) {
        Ok(278) => {}
        Ok(279) => { break 'b279; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(278, Reg(45)) { return exit; }
    }
    if let Err(exit) = ctx.echo(279, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 281 }; }
    if let Err(exit) = ctx.load_const(281, Reg(45), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(282, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 284 }; }
    break 'b286;
    }
    return ctx.interpret_at(285);
    }
    match ctx.new_object(286, SymbolId(12)) {
        Ok(287) => {}
        Ok(288) => { break 'b288; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(287, Reg(45)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(288, Reg(10), Reg(45)) { return exit; }
    if ctx.load_int(Reg(46), 0i64) { return CompiledExit::Destructors { ip: 290 }; }
    if let Err(exit) = ctx.assign_reg(290, Reg(1), Reg(46)) { return exit; }
    break 'b318;
    }
    match ctx.init_method_call(292, Reg(10), NameId(48)) {
        Ok(293) => {}
        Ok(294) => { break 'b294; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(293, Reg(47), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(294, Reg(48), ConstId(45)) { return exit; }
    if let Err(exit) = ctx.concat(295, Reg(47), Reg(47), Reg(48)) { return exit; }
    if let Err(exit) = ctx.concat(296, Reg(47), Reg(47), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(297, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(298, Reg(47), phera_aot_u0_f19::<G>) { return exit; }
    }
    match ctx.init_method_call(299, Reg(47), NameId(49)) {
        Ok(300) => {}
        Ok(301) => { break 'b301; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(300, Reg(48), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(301, Reg(49), ConstId(46)) { return exit; }
    if let Err(exit) = ctx.concat(302, Reg(48), Reg(48), Reg(49)) { return exit; }
    if let Err(exit) = ctx.concat(303, Reg(48), Reg(48), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(304, Reg(48)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(305, Reg(48), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 307 }; }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(48)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(48));
            if let Err(exit) = ctx.direct_result(307, Reg(49), value) { return exit; }
            break 'b311;
        }
    }
    match ctx.call_method_known(307, MethodSiteId(2), Reg(49), phera_aot_u0_f23::<G>) {
        Ok(308) => {}
        Ok(311) => { break 'b311; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(308, Reg(48), NameId(16)) {
        Ok(309) => {}
        Ok(310) => { break 'b310; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 310 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(310, Reg(49), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 312 }; }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 1, phera_aot_u0_f20::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f20::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(312, Reg(47), value) { return exit; }
            break 'b316;
        }
    }
    match ctx.call_method_known(312, MethodSiteId(3), Reg(47), phera_aot_u0_f20::<G>) {
        Ok(313) => {}
        Ok(316) => { break 'b316; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(313, Reg(10), NameId(50)) {
        Ok(314) => {}
        Ok(315) => { break 'b315; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(314, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(315, Reg(47), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 317 }; }
    if let Err(exit) = ctx.inc_dec_local(317, IncDec::PostIncrement, Reg(50), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(318, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(292) { return exit; } state = 292; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(319, (Reg(51), Reg(10)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(320, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 322 }; }
    if let Err(exit) = ctx.load_const(322, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(323, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 325 }; }
    if let Err(exit) = ctx.fetch_prop_at(325, (Reg(51), Reg(10)), PathId(5), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(326, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 328 }; }
    if let Err(exit) = ctx.load_const(328, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(329, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 331 }; }
    if let Err(exit) = ctx.fetch_prop_at(331, (Reg(51), Reg(10)), PathId(6), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(332, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 334 }; }
    if let Err(exit) = ctx.load_const(334, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(335, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 337 }; }
    match ctx.init_call(337, SymbolId(23)) {
        Ok(338) => {}
        Ok(339) => { break 'b339; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(338, PathId(7)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(339, ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared(340, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(341, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 343 }; }
    if let Err(exit) = ctx.load_const(343, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(344, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 346 }; }
    if let Err(exit) = ctx.load_const(346, Reg(51), ConstId(47)) { return exit; }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 1, phera_aot_u0_f20::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f20::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(347, Reg(51), value) { return exit; }
            break 'b351;
        }
    }
    match ctx.call_method_known(347, MethodSiteId(4), Reg(51), phera_aot_u0_f20::<G>) {
        Ok(348) => {}
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(348, Reg(10), NameId(50)) {
        Ok(349) => {}
        Ok(350) => { break 'b350; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(349, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(350, Reg(51), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 352 }; }
    match ctx.init_method_call(352, Reg(10), NameId(51)) {
        Ok(353) => {}
        Ok(354) => { break 'b354; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(353, SymbolId(12)) {
        Ok(354) => {}
        Ok(355) => { break 'b355; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(354, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(355, Reg(51)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(356, Reg(52), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 358 }; }
    if ctx.load_null(Reg(51)) { return CompiledExit::Destructors { ip: 359 }; }
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 1, phera_aot_u0_f21::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f21::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(359, Reg(51), value) { return exit; }
            break 'b363;
        }
    }
    match ctx.call_method_known(359, MethodSiteId(5), Reg(51), phera_aot_u0_f21::<G>) {
        Ok(360) => {}
        Ok(363) => { break 'b363; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(360, Reg(10), NameId(51)) {
        Ok(361) => {}
        Ok(362) => { break 'b362; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(361, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(362, Reg(51), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 364 }; }
    match ctx.init_call(364, SymbolId(23)) {
        Ok(365) => {}
        Ok(366) => { break 'b366; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(365, PathId(8)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(366, ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared(367, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(368, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 370 }; }
    if let Err(exit) = ctx.load_const(370, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(371, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 373 }; }
    match ctx.init_call(373, SymbolId(23)) {
        Ok(374) => {}
        Ok(375) => { break 'b375; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(374, PathId(9)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(375, ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared(376, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(377, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 379 }; }
    if let Err(exit) = ctx.load_const(379, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(380, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 382 }; }
    if let Err(exit) = ctx.load_const(382, Reg(52), ConstId(5)) { return exit; }
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), &receiver, 1, phera_aot_u0_f22::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(52)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f22::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(383, Reg(52), value) { return exit; }
            break 'b387;
        }
    }
    match ctx.call_method_known(383, MethodSiteId(6), Reg(52), phera_aot_u0_f22::<G>) {
        Ok(384) => {}
        Ok(387) => { break 'b387; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(384, Reg(10), NameId(49)) {
        Ok(385) => {}
        Ok(386) => { break 'b386; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(385, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(386, Reg(52), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 388 }; }
    break 'b409;
    }
    if let Err(exit) = ctx.instance_of(389, Reg(52), Reg(51), SymbolId(13)) { return exit; }
    match ctx.is_truthy(390, Reg(52)) {
        Ok(true) => { break 'b392; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b408;
    }
    if let Err(exit) = ctx.assign_take(392, Reg(3), Reg(51)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(393, BuiltinUnary::GetClass, Reg(53), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(394, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 396 }; }
    if let Err(exit) = ctx.load_const(396, Reg(53), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(397, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 399 }; }
    match ctx.call_method_at(399, MethodSiteId(7), Reg(53)) {
        Ok(400) => {}
        Ok(402) => { break 'b402; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(400, Reg(3), NameId(47)) {
        Ok(401) => {}
        Ok(402) => { break 'b402; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(401, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.echo(402, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 404 }; }
    if let Err(exit) = ctx.load_const(404, Reg(53), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(405, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 407 }; }
    break 'b409;
    }
    return ctx.interpret_at(408);
    }
    if ctx.load_int(Reg(53), 42i64) { return CompiledExit::Destructors { ip: 410 }; }
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), &receiver, 1, phera_aot_u0_f22::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(53)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f22::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(410, Reg(53), value) { return exit; }
            break 'b414;
        }
    }
    match ctx.call_method_known(410, MethodSiteId(8), Reg(53), phera_aot_u0_f22::<G>) {
        Ok(411) => {}
        Ok(414) => { break 'b414; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(411, Reg(10), NameId(49)) {
        Ok(412) => {}
        Ok(413) => { break 'b413; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(412, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(413, Reg(53), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 415 }; }
    match ctx.init_call(415, SymbolId(24)) {
        Ok(416) => {}
        Ok(417) => { break 'b417; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(416, PathId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(417, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 419 }; }
    if let Err(exit) = ctx.load_const(419, Reg(54), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.load_const(420, Reg(99), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.load_const(421, Reg(100), ConstId(50)) { return exit; }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), &receiver, 3, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(54)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(99)) else { direct::discard(receiver); break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(100)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(422, Reg(54), value) { return exit; }
            break 'b428;
        }
    }
    match ctx.call_method_known(422, MethodSiteId(9), Reg(54), phera_aot_u0_f24::<G>) {
        Ok(423) => {}
        Ok(428) => { break 'b428; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(423, Reg(10), NameId(52)) {
        Ok(424) => {}
        Ok(425) => { break 'b425; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(424, Reg(54)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(425, Reg(99)) { return exit; }
    if let Err(exit) = ctx.send_value(426, Reg(100)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(427, Reg(54), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 429 }; }
    break 'b450;
    }
    if let Err(exit) = ctx.instance_of(430, Reg(54), Reg(53), SymbolId(13)) { return exit; }
    match ctx.is_truthy(431, Reg(54)) {
        Ok(true) => { break 'b433; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b449;
    }
    if let Err(exit) = ctx.assign_take(433, Reg(3), Reg(53)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(434, BuiltinUnary::GetClass, Reg(55), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(435, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 437 }; }
    if let Err(exit) = ctx.load_const(437, Reg(55), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(438, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 440 }; }
    match ctx.call_method_at(440, MethodSiteId(10), Reg(55)) {
        Ok(441) => {}
        Ok(443) => { break 'b443; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(441, Reg(3), NameId(47)) {
        Ok(442) => {}
        Ok(443) => { break 'b443; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(442, Reg(55)) { return exit; }
    }
    if let Err(exit) = ctx.echo(443, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 445 }; }
    if let Err(exit) = ctx.load_const(445, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(446, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 448 }; }
    break 'b450;
    }
    return ctx.interpret_at(449);
    }
    if let Err(exit) = ctx.fetch_prop_at(450, (Reg(55), Reg(10)), PathId(11), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(451, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 453 }; }
    if let Err(exit) = ctx.load_const(453, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(454, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 456 }; }
    if let Err(exit) = ctx.fetch_prop_at(456, (Reg(55), Reg(10)), PathId(12), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(457, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 459 }; }
    if let Err(exit) = ctx.load_const(459, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(460, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 462 }; }
    if let Err(exit) = ctx.fetch_prop_at(462, (Reg(55), Reg(10)), PathId(13), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(463, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 465 }; }
    if let Err(exit) = ctx.load_const(465, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(466, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 468 }; }
    if let Err(exit) = ctx.load_const(468, Reg(55), ConstId(48)) { return exit; }
    if ctx.load_int(Reg(101), 7i64) { return CompiledExit::Destructors { ip: 470 }; }
    if let Err(exit) = ctx.load_const(470, Reg(102), ConstId(51)) { return exit; }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(11), &receiver, 3, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(101)) else { direct::discard(receiver); break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(102)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(471, Reg(55), value) { return exit; }
            break 'b477;
        }
    }
    match ctx.call_method_known(471, MethodSiteId(11), Reg(55), phera_aot_u0_f24::<G>) {
        Ok(472) => {}
        Ok(477) => { break 'b477; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(472, Reg(10), NameId(52)) {
        Ok(473) => {}
        Ok(474) => { break 'b474; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(473, Reg(55)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(474, Reg(101)) { return exit; }
    if let Err(exit) = ctx.send_value(475, Reg(102)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(476, Reg(55), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 478 }; }
    if let Err(exit) = ctx.fetch_prop_at(478, (Reg(55), Reg(10)), PathId(14), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(479, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 481 }; }
    if let Err(exit) = ctx.load_const(481, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(482, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 484 }; }
    if let Err(exit) = ctx.fetch_prop_at(484, (Reg(55), Reg(10)), PathId(15), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(485, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 487 }; }
    if let Err(exit) = ctx.load_const(487, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(488, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 490 }; }
    if let Err(exit) = ctx.fetch_prop_at(490, (Reg(55), Reg(10)), PathId(16), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(491, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 493 }; }
    if let Err(exit) = ctx.load_const(493, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(494, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 496 }; }
    if let Err(exit) = ctx.fetch_prop_at(496, (Reg(11), Reg(10)), PathId(17), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_int(Reg(56), 0i64) { return CompiledExit::Destructors { ip: 498 }; }
    if let Err(exit) = ctx.assign_reg(498, Reg(1), Reg(56)) { return exit; }
    break 'b517;
    }
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(12), &receiver, 0, phera_aot_u0_f25::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f25::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(500, Reg(57), value) { return exit; }
            break 'b503;
        }
    }
    match ctx.call_method_known(500, MethodSiteId(12), Reg(57), phera_aot_u0_f25::<G>) {
        Ok(501) => {}
        Ok(503) => { break 'b503; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(501, Reg(10), NameId(53)) {
        Ok(502) => {}
        Ok(503) => { break 'b503; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(502, Reg(57), phera_aot_u0_f25::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 504 }; }
    match ctx.call_method_known(504, MethodSiteId(13), Reg(57), phera_aot_u0_f26::<G>) {
        Ok(505) => {}
        Ok(507) => { break 'b507; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(505, Reg(10), NameId(54)) {
        Ok(506) => {}
        Ok(507) => { break 'b507; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(506, Reg(57), phera_aot_u0_f26::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 508 }; }
    match ctx.init_method_call(508, Reg(10), NameId(55)) {
        Ok(509) => {}
        Ok(510) => { break 'b510; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(509, Reg(57), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(510, Reg(58), ConstId(52)) { return exit; }
    if let Err(exit) = ctx.concat(511, Reg(57), Reg(57), Reg(58)) { return exit; }
    if let Err(exit) = ctx.concat(512, Reg(57), Reg(57), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(513, Reg(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(514, Reg(57), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(515, phera_bytecode::RegisterSet { first: Reg(57), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(516, IncDec::PostIncrement, Reg(59), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(517, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(500) { return exit; } state = 500; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(518, (Reg(60), Reg(10)), PathId(18), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(519, BinaryOp::Subtract, Reg(60), Reg(60), Reg(11)) { return exit; }
    if let Err(exit) = ctx.echo(520, Reg(60)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(521, Reg(60), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(522, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 524 }; }
    if let Err(exit) = ctx.fetch_prop_at(524, (Reg(60), Reg(10)), PathId(19), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(525, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 527 }; }
    if let Err(exit) = ctx.load_const(527, Reg(60), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(528, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 530 }; }
    if ctx.load_int(Reg(60), 0i64) { return CompiledExit::Destructors { ip: 531 }; }
    if let Err(exit) = ctx.assign_reg(531, Reg(1), Reg(60)) { return exit; }
    break 'b542;
    }
    match ctx.init_method_call(533, Reg(10), NameId(56)) {
        Ok(534) => {}
        Ok(535) => { break 'b535; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(534, Reg(61), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(535, Reg(62), ConstId(53)) { return exit; }
    if let Err(exit) = ctx.concat(536, Reg(61), Reg(61), Reg(62)) { return exit; }
    if let Err(exit) = ctx.concat(537, Reg(61), Reg(61), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(538, Reg(61)) { return exit; }
    if let Err(exit) = ctx.call_prepared(539, Reg(61)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(540, phera_bytecode::RegisterSet { first: Reg(61), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(541, IncDec::PostIncrement, Reg(63), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(542, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(533) { return exit; } state = 533; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(543, (Reg(64), Reg(10)), PathId(20), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(544, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 546 }; }
    if let Err(exit) = ctx.load_const(546, Reg(64), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(547, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 549 }; }
    if let Err(exit) = ctx.fetch_prop_at(549, (Reg(64), Reg(10)), PathId(21), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(550, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 552 }; }
    if let Err(exit) = ctx.load_const(552, Reg(64), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(553, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 555 }; }
    match ctx.init_call(555, SymbolId(24)) {
        Ok(556) => {}
        Ok(557) => { break 'b557; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(14), &receiver, 0, phera_aot_u0_f29::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f29::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(556, Reg(64), value) { return exit; }
            break 'b559;
        }
    }
    match ctx.call_method_known(556, MethodSiteId(14), Reg(64), phera_aot_u0_f29::<G>) {
        Ok(557) => {}
        Ok(559) => { break 'b559; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(557, Reg(10), NameId(57)) {
        Ok(558) => {}
        Ok(559) => { break 'b559; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(558, Reg(64), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(559, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(560, PathId(22)) { return exit; }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(15), &receiver, 0, phera_aot_u0_f30::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f30::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(561, Reg(64), value) { return exit; }
            break 'b564;
        }
    }
    match ctx.call_method_known(561, MethodSiteId(15), Reg(64), phera_aot_u0_f30::<G>) {
        Ok(562) => {}
        Ok(564) => { break 'b564; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(562, Reg(10), NameId(58)) {
        Ok(563) => {}
        Ok(564) => { break 'b564; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(563, Reg(64), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(564, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(565, PathId(23)) { return exit; }
    match ctx.call_method_at(566, MethodSiteId(16), Reg(64)) {
        Ok(567) => {}
        Ok(569) => { break 'b569; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(567, Reg(10), NameId(59)) {
        Ok(568) => {}
        Ok(569) => { break 'b569; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(568, Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.identical(569, Reg(64), (Reg(64), Reg(10)), false) { return exit; }
    if let Err(exit) = ctx.send_value(570, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(571, PathId(24)) { return exit; }
    if let Err(exit) = ctx.call_prepared(572, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 574 }; }
    if let Err(exit) = ctx.move_reg(574, Reg(64), Reg(10)) { return exit; }
    if let Err(exit) = ctx.clone_object(575, Reg(65), Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(576, Reg(12), Reg(65)) { return exit; }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 578 }; }
    if let Err(exit) = ctx.fetch_prop_at(578, (Reg(66), Reg(12)), PathId(25), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(579, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 581 }; }
    if let Err(exit) = ctx.load_const(581, Reg(66), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(582, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 584 }; }
    if let Err(exit) = ctx.fetch_prop_at(584, (Reg(66), Reg(10)), PathId(26), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(585, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 587 }; }
    if let Err(exit) = ctx.load_const(587, Reg(66), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(588, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 590 }; }
    if let Err(exit) = ctx.unset_path(590, PathId(27)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(591, Reg(66), ConstId(54)) { return exit; }
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(17), &receiver, 1, phera_aot_u0_f19::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(66)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f19::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(592, Reg(66), value) { return exit; }
            break 'b596;
        }
    }
    match ctx.call_method_known(592, MethodSiteId(17), Reg(66), phera_aot_u0_f19::<G>) {
        Ok(593) => {}
        Ok(596) => { break 'b596; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(593, Reg(10), NameId(48)) {
        Ok(594) => {}
        Ok(595) => { break 'b595; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(594, Reg(66)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(595, Reg(66), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 597 }; }
    if let Err(exit) = ctx.fetch_prop_at(597, (Reg(66), Reg(10)), PathId(28), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(598, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 600 }; }
    if let Err(exit) = ctx.load_const(600, Reg(66), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(601, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 603 }; }
    if let Err(exit) = ctx.make_reference(603, Reg(93), PathId(29)) { return exit; }
    }
    return ctx.interpret_at(604);
    }
    if ctx.clear_reg(Reg(93)) { return CompiledExit::Destructors { ip: 606 }; }
    if let Err(exit) = ctx.move_reg(606, Reg(67), Reg(13)) { return exit; }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 608 }; }
    if let Err(exit) = ctx.load_const(608, Reg(67), ConstId(55)) { return exit; }
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(18), &receiver, 1, phera_aot_u0_f19::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(67)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f19::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(609, Reg(67), value) { return exit; }
            break 'b613;
        }
    }
    match ctx.call_method_known(609, MethodSiteId(18), Reg(67), phera_aot_u0_f19::<G>) {
        Ok(610) => {}
        Ok(613) => { break 'b613; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(610, Reg(10), NameId(48)) {
        Ok(611) => {}
        Ok(612) => { break 'b612; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(611, Reg(67)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(612, Reg(67), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 614 }; }
    if let Err(exit) = ctx.move_reg(614, Reg(67), Reg(13)) { return exit; }
    if let Err(exit) = ctx.echo(615, Reg(67)) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 617 }; }
    if let Err(exit) = ctx.load_const(617, Reg(67), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(618, Reg(67)) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 620 }; }
    if let Err(exit) = ctx.unset_path(620, PathId(31)) { return exit; }
    }
    match ctx.new_object(621, SymbolId(12)) {
        Ok(622) => {}
        Ok(623) => { break 'b623; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(622, Reg(67)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(623, Reg(14), Reg(67)) { return exit; }
    if ctx.load_int(Reg(68), 0i64) { return CompiledExit::Destructors { ip: 625 }; }
    if let Err(exit) = ctx.assign_reg(625, Reg(1), Reg(68)) { return exit; }
    break 'b635;
    }
    if let Err(exit) = ctx.move_reg(627, Reg(94), Reg(14)) { return exit; }
    if let Err(exit) = ctx.load_const(628, Reg(69), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.load_const(629, Reg(70), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.concat(630, Reg(69), Reg(69), Reg(70)) { return exit; }
    if let Err(exit) = ctx.concat(631, Reg(95), Reg(69), Reg(1)) { return exit; }
    'c632: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 2, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result(632, Reg(69), value) { return exit; }
            break 'c632;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(632, FunctionId(32), (Reg(94), 2), (false, Reg(69)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.clear_set(633, phera_bytecode::RegisterSet { first: Reg(69), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(634, IncDec::PostIncrement, Reg(71), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(635, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(627) { return exit; } state = 627; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(636, (Reg(72), Reg(14)), PathId(32), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(637, Reg(72)) { return exit; }
    }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 639 }; }
    if let Err(exit) = ctx.load_const(639, Reg(72), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(640, Reg(72)) { return exit; }
    }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 642 }; }
    if ctx.load_int(Reg(72), 0i64) { return CompiledExit::Destructors { ip: 643 }; }
    if let Err(exit) = ctx.assign_reg(643, Reg(1), Reg(72)) { return exit; }
    break 'b684;
    }
    match ctx.new_object(645, SymbolId(26)) {
        Ok(646) => {}
        Ok(647) => { break 'b647; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(646, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(647, ConstId(1)) { return exit; }
    if let Err(exit) = ctx.send_const(648, ConstId(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(649, Reg(73), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(650, Reg(15), Reg(73)) { return exit; }
    match ctx.new_object(651, SymbolId(26)) {
        Ok(652) => {}
        Ok(653) => { break 'b653; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(74), 10i64) { return CompiledExit::Destructors { ip: 653 }; }
    }
    if let Err(exit) = ctx.send_value(653, Reg(74)) { return exit; }
    if let Err(exit) = ctx.send_local(654, Reg(15)) { return exit; }
    if let Err(exit) = ctx.new_array(655, Reg(74), 1) { return exit; }
    if let Err(exit) = ctx.move_reg(656, Reg(75), Reg(1)) { return exit; }
    if let Err(exit) = ctx.array_push(657, Reg(74), Reg(75)) { return exit; }
    if let Err(exit) = ctx.send_value(658, Reg(74)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(659, Reg(74), phera_aot_u0_f34::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(75)) { return CompiledExit::Destructors { ip: 661 }; }
    if let Err(exit) = ctx.assign_take(661, Reg(16), Reg(74)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(662, (Reg(76), Reg(16)), PathId(33), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(663, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 665 }; }
    if let Err(exit) = ctx.load_const(665, Reg(76), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(666, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 668 }; }
    if let Err(exit) = ctx.fetch_prop_at(668, (Reg(76), Reg(16)), PathId(34), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(669, (Reg(77), Reg(76)), PathId(35), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 671 }; }
    if let Err(exit) = ctx.echo(671, Reg(77)) { return exit; }
    }
    if ctx.clear_reg(Reg(77)) { return CompiledExit::Destructors { ip: 673 }; }
    if let Err(exit) = ctx.load_const(673, Reg(76), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(674, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 676 }; }
    if let Err(exit) = ctx.fetch_prop_at(676, (Reg(94), Reg(16)), PathId(36), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(677, SymbolId(15), (Reg(94), 1), Reg(76), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(678, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 680 }; }
    if let Err(exit) = ctx.load_const(680, Reg(76), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(681, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 683 }; }
    if let Err(exit) = ctx.inc_dec_local(683, IncDec::PostIncrement, Reg(78), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(684, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(645) { return exit; } state = 645; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(685, SymbolId(27)) {
        Ok(686) => {}
        Ok(687) => { break 'b687; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(79), 1i64) { return CompiledExit::Destructors { ip: 687 }; }
    }
    if let Err(exit) = ctx.send_value(687, Reg(79)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(688, Reg(79), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(689, Reg(17), Reg(79)) { return exit; }
    if ctx.load_int(Reg(81), 2i64) { return CompiledExit::Destructors { ip: 691 }; }
    if !G && !RESTARTS_U0_F37.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(17)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(19), &receiver, 1, phera_aot_u0_f37::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(81)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f37::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(691, Reg(81), value) { return exit; }
            break 'b695;
        }
    }
    match ctx.call_method_known(691, MethodSiteId(19), Reg(81), phera_aot_u0_f37::<G>) {
        Ok(692) => {}
        Ok(695) => { break 'b695; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(692, Reg(17), NameId(61)) {
        Ok(693) => {}
        Ok(694) => { break 'b694; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(693, Reg(81)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(694, Reg(81), phera_aot_u0_f37::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 696 }; }
    break 'b717;
    }
    if let Err(exit) = ctx.instance_of(697, Reg(81), Reg(80), SymbolId(22)) { return exit; }
    match ctx.is_truthy(698, Reg(81)) {
        Ok(true) => { break 'b700; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b716;
    }
    if let Err(exit) = ctx.assign_take(700, Reg(3), Reg(80)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(701, BuiltinUnary::GetClass, Reg(82), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(702, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 704 }; }
    if let Err(exit) = ctx.load_const(704, Reg(82), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(705, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 707 }; }
    match ctx.call_method_at(707, MethodSiteId(20), Reg(82)) {
        Ok(708) => {}
        Ok(710) => { break 'b710; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(708, Reg(3), NameId(47)) {
        Ok(709) => {}
        Ok(710) => { break 'b710; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(709, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.echo(710, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 712 }; }
    if let Err(exit) = ctx.load_const(712, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(713, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 715 }; }
    break 'b717;
    }
    return ctx.interpret_at(716);
    }
    if let Err(exit) = ctx.load_const(717, Reg(82), ConstId(58)) { return exit; }
    if !G && !RESTARTS_U0_F38.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(17)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(21), &receiver, 1, phera_aot_u0_f38::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(82)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f38::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(718, Reg(82), value) { return exit; }
            break 'b722;
        }
    }
    match ctx.call_method_known(718, MethodSiteId(21), Reg(82), phera_aot_u0_f38::<G>) {
        Ok(719) => {}
        Ok(722) => { break 'b722; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(719, Reg(17), NameId(62)) {
        Ok(720) => {}
        Ok(721) => { break 'b721; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(720, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(721, Reg(82), phera_aot_u0_f38::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 723 }; }
    if let Err(exit) = ctx.fetch_prop_at(723, (Reg(82), Reg(17)), PathId(37), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(724, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 726 }; }
    if let Err(exit) = ctx.load_const(726, Reg(82), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(727, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 729 }; }
    if let Err(exit) = ctx.fetch_prop_at(729, (Reg(82), Reg(17)), PathId(38), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(730, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 732 }; }
    if let Err(exit) = ctx.load_const(732, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(733, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 735 }; }
    match ctx.new_object(735, SymbolId(28)) {
        Ok(736) => {}
        Ok(737) => { break 'b737; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(736, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(737, Reg(18), Reg(82)) { return exit; }
    if let Err(exit) = ctx.load_const(738, Reg(83), ConstId(59)) { return exit; }
    match ctx.call_method_at(739, MethodSiteId(22), Reg(83)) {
        Ok(740) => {}
        Ok(743) => { break 'b743; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(740, Reg(18), NameId(63)) {
        Ok(741) => {}
        Ok(742) => { break 'b742; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(741, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(742, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(743, (Reg(84), Reg(83)), PathId(39), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(83)) { return CompiledExit::Destructors { ip: 745 }; }
    if let Err(exit) = ctx.echo(745, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 747 }; }
    if let Err(exit) = ctx.load_const(747, Reg(83), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(748, Reg(83)) { return exit; }
    }
    if ctx.clear_reg(Reg(83)) { return CompiledExit::Destructors { ip: 750 }; }
    match ctx.new_object(750, SymbolId(29)) {
        Ok(751) => {}
        Ok(752) => { break 'b752; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(751, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(752, Reg(19), Reg(83)) { return exit; }
    if let Err(exit) = ctx.load_const(753, Reg(85), ConstId(60)) { return exit; }
    match ctx.call_method_at(754, MethodSiteId(23), Reg(85)) {
        Ok(755) => {}
        Ok(758) => { break 'b758; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(755, Reg(19), NameId(63)) {
        Ok(756) => {}
        Ok(757) => { break 'b757; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(756, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(757, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 759 }; }
    if let Err(exit) = ctx.fetch_prop_at(759, (Reg(85), Reg(19)), PathId(40), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(760, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 762 }; }
    if let Err(exit) = ctx.load_const(762, Reg(85), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(763, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 765 }; }
    match ctx.new_object(765, SymbolId(30)) {
        Ok(766) => {}
        Ok(767) => { break 'b767; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(766, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(767, Reg(20), Reg(85)) { return exit; }
    if let Err(exit) = ctx.load_const(768, Reg(86), ConstId(61)) { return exit; }
    match ctx.call_method_at(769, MethodSiteId(24), Reg(86)) {
        Ok(770) => {}
        Ok(773) => { break 'b773; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(770, Reg(20), NameId(63)) {
        Ok(771) => {}
        Ok(772) => { break 'b772; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(771, Reg(86)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(772, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 774 }; }
    if let Err(exit) = ctx.fetch_prop_at(774, (Reg(86), Reg(20)), PathId(41), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(775, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 777 }; }
    if let Err(exit) = ctx.load_const(777, Reg(86), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(778, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 780 }; }
    match ctx.new_object(780, SymbolId(31)) {
        Ok(781) => {}
        Ok(782) => { break 'b782; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_class_name(781, Reg(86), SymbolId(32)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(782, Reg(86)) { return exit; }
    if let Err(exit) = ctx.call_prepared(783, Reg(86)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(784, Reg(21), Reg(86)) { return exit; }
    match ctx.init_method_call(785, Reg(21), NameId(64)) {
        Ok(786) => {}
        Ok(787) => { break 'b787; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(786);
    }
    if let Err(exit) = ctx.send_value(787, Reg(87)) { return exit; }
    if let Err(exit) = ctx.call_prepared(788, Reg(87)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(789, Reg(22), Reg(87)) { return exit; }
    if let Err(exit) = ctx.load_const(790, Reg(88), ConstId(62)) { return exit; }
    if let Err(exit) = ctx.echo(791, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 793 }; }
    if ctx.load_int(Reg(88), 5i64) { return CompiledExit::Destructors { ip: 794 }; }
    if !G && !RESTARTS_U0_F52.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(25), &receiver, 1, phera_aot_u0_f52::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(88)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f52::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(794, Reg(88), value) { return exit; }
            break 'b798;
        }
    }
    match ctx.call_method_known(794, MethodSiteId(25), Reg(88), phera_aot_u0_f52::<G>) {
        Ok(795) => {}
        Ok(798) => { break 'b798; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(795, Reg(22), NameId(65)) {
        Ok(796) => {}
        Ok(797) => { break 'b797; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(796, Reg(88)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(797, Reg(88), phera_aot_u0_f52::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 799 }; }
    if let Err(exit) = ctx.fetch_prop_at(799, (Reg(88), Reg(22)), PathId(42), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(800, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 802 }; }
    if let Err(exit) = ctx.load_const(802, Reg(88), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(803, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 805 }; }
    match ctx.new_object(805, SymbolId(33)) {
        Ok(806) => {}
        Ok(807) => { break 'b807; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(806, Reg(88)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(807, Reg(23), Reg(88)) { return exit; }
    if let Err(exit) = ctx.load_const(808, Reg(89), ConstId(42)) { return exit; }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(26), &receiver, 1, phera_aot_u0_f49::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(89)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f49::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(809, Reg(89), value) { return exit; }
            break 'b813;
        }
    }
    match ctx.call_method_known(809, MethodSiteId(26), Reg(89), phera_aot_u0_f49::<G>) {
        Ok(810) => {}
        Ok(813) => { break 'b813; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(810, Reg(23), NameId(66)) {
        Ok(811) => {}
        Ok(812) => { break 'b812; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(811, Reg(89)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(812, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 814 }; }
    match ctx.init_method_call(814, Reg(23), NameId(66)) {
        Ok(815) => {}
        Ok(816) => { break 'b816; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(815, SymbolId(34)) {
        Ok(816) => {}
        Ok(817) => { break 'b817; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(816, ConstId(63)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(817, Reg(89), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(818, Reg(89)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(819, Reg(90), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(90)) { return CompiledExit::Destructors { ip: 821 }; }
    match ctx.init_method_call(821, Reg(23), NameId(66)) {
        Ok(822) => {}
        Ok(823) => { break 'b823; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(822, SymbolId(34)) {
        Ok(823) => {}
        Ok(824) => { break 'b824; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(823, ConstId(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(824, Reg(89), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(825, Reg(89)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(826, Reg(90), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(90)) { return CompiledExit::Destructors { ip: 828 }; }
    if let Err(exit) = ctx.load_const(828, Reg(89), ConstId(65)) { return exit; }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(27), &receiver, 1, phera_aot_u0_f49::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(89)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f49::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(829, Reg(89), value) { return exit; }
            break 'b833;
        }
    }
    match ctx.call_method_known(829, MethodSiteId(27), Reg(89), phera_aot_u0_f49::<G>) {
        Ok(830) => {}
        Ok(833) => { break 'b833; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(830, Reg(23), NameId(66)) {
        Ok(831) => {}
        Ok(832) => { break 'b832; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(831, Reg(89)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(832, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 834 }; }
    if let Err(exit) = ctx.load_const(834, Reg(89), ConstId(66)) { return exit; }
    if let Err(exit) = ctx.echo(835, Reg(89)) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 837 }; }
    if ctx.load_int(Reg(89), 0i64) { return CompiledExit::Destructors { ip: 838 }; }
    if let Err(exit) = ctx.assign_reg(838, Reg(1), Reg(89)) { return exit; }
    break 'b846;
    }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(28), &receiver, 1, phera_aot_u0_f49::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f49::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(840, Reg(90), value) { return exit; }
            break 'b844;
        }
    }
    match ctx.call_method_known(840, MethodSiteId(28), Reg(90), phera_aot_u0_f49::<G>) {
        Ok(841) => {}
        Ok(844) => { break 'b844; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(841, Reg(23), NameId(66)) {
        Ok(842) => {}
        Ok(843) => { break 'b843; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(842, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(843, Reg(90), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(90)) { return CompiledExit::Destructors { ip: 845 }; }
    if let Err(exit) = ctx.inc_dec_local(845, IncDec::PostIncrement, Reg(91), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(846, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(840) { return exit; } state = 840; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(847, (Reg(92), Reg(23)), PathId(43), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(848, Reg(92)) { return exit; }
    }
    if ctx.clear_reg(Reg(92)) { return CompiledExit::Destructors { ip: 850 }; }
    if let Err(exit) = ctx.load_const(850, Reg(92), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(851, Reg(92)) { return exit; }
    }
    return ctx.return_at(852, None);
    }
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (1, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>, &RESTARTS_U0_F1).leaf()),
    (2, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>, &RESTARTS_U0_F2).leaf()),
    (3, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>, &RESTARTS_U0_F3).leaf()),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>, &RESTARTS_U0_F4)),
    (5, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>, &RESTARTS_U0_F5).leaf()),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6).leaf()),
    (7, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>, &RESTARTS_U0_F7).leaf()),
    (8, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>, &RESTARTS_U0_F8).leaf()),
    (9, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>, &RESTARTS_U0_F9).leaf()),
    (10, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>, &RESTARTS_U0_F10).leaf()),
    (11, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>, &RESTARTS_U0_F11).leaf()),
    (12, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>, &RESTARTS_U0_F12).leaf()),
    (13, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>, &RESTARTS_U0_F13).leaf()),
    (19, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>, &RESTARTS_U0_F19).leaf()),
    (20, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>, &RESTARTS_U0_F20).leaf()),
    (21, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>, &RESTARTS_U0_F21).leaf()),
    (22, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>, &RESTARTS_U0_F22).leaf()),
    (23, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>, &RESTARTS_U0_F23).leaf()),
    (24, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>, &RESTARTS_U0_F24).leaf()),
    (25, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f25::<false>, phera_aot_u0_f25::<true>, &RESTARTS_U0_F25)),
    (26, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f26::<false>, phera_aot_u0_f26::<true>)),
    (27, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f27::<false>, phera_aot_u0_f27::<true>)),
    (29, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f29::<false>, phera_aot_u0_f29::<true>, &RESTARTS_U0_F29).leaf()),
    (30, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f30::<false>, phera_aot_u0_f30::<true>, &RESTARTS_U0_F30).leaf()),
    (32, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f32::<false>, phera_aot_u0_f32::<true>, &RESTARTS_U0_F32).leaf()),
    (33, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f33::<false>, phera_aot_u0_f33::<true>, &RESTARTS_U0_F33).leaf()),
    (34, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f34::<false>, phera_aot_u0_f34::<true>, &RESTARTS_U0_F34).leaf()),
    (36, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f36::<false>, phera_aot_u0_f36::<true>, &RESTARTS_U0_F36).leaf()),
    (37, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f37::<false>, phera_aot_u0_f37::<true>, &RESTARTS_U0_F37).leaf()),
    (38, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f38::<false>, phera_aot_u0_f38::<true>, &RESTARTS_U0_F38).leaf()),
    (40, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f40::<false>, phera_aot_u0_f40::<true>, &RESTARTS_U0_F40).leaf()),
    (41, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f41::<false>, phera_aot_u0_f41::<true>, &RESTARTS_U0_F41).leaf()),
    (44, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f44::<false>, phera_aot_u0_f44::<true>, &RESTARTS_U0_F44).leaf()),
    (45, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f45::<false>, phera_aot_u0_f45::<true>, &RESTARTS_U0_F45).leaf()),
    (46, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f46::<false>, phera_aot_u0_f46::<true>, &RESTARTS_U0_F46).leaf()),
    (47, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f47::<false>, phera_aot_u0_f47::<true>, &RESTARTS_U0_F47).leaf()),
    (49, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f49::<false>, phera_aot_u0_f49::<true>, &RESTARTS_U0_F49).leaf()),
    (52, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f52::<false>, phera_aot_u0_f52::<true>, &RESTARTS_U0_F52).leaf()),
    (53, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f53::<false>, phera_aot_u0_f53::<true>)),
];
