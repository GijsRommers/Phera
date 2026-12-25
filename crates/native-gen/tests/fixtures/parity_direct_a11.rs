//! Generated native AOT unit `parity_direct_a11.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, Iter, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: A11\first_key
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(1, &RESTARTS_U0_F2, fast_u0_f2_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(4, &RESTARTS_U0_F3, fast_u0_f3_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(4, &RESTARTS_U0_F4, fast_u0_f4_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(2, &RESTARTS_U0_F6, fast_u0_f6_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(4, &RESTARTS_U0_F8, fast_u0_f8_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(6, &RESTARTS_U0_F9, fast_u0_f9_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(10, &RESTARTS_U0_F10, fast_u0_f10_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F19, fast_u0_f19_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(2, &RESTARTS_U0_F20, fast_u0_f20_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F21, fast_u0_f21_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F22, fast_u0_f22_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(6, &RESTARTS_U0_F23, fast_u0_f23_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(8, &RESTARTS_U0_F25, fast_u0_f25_body::<G>); }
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
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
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
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f23::<false>)?; let value = fast_u0_f23::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r1, value); }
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
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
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
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(5, &RESTARTS_U0_F29, fast_u0_f29_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(5, &RESTARTS_U0_F30, fast_u0_f30_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(3, &RESTARTS_U0_F32, fast_u0_f32_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(3, &RESTARTS_U0_F33, fast_u0_f33_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(2, &RESTARTS_U0_F36, fast_u0_f36_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F37, fast_u0_f37_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(10, &RESTARTS_U0_F40, fast_u0_f40_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f40::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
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
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(5), (Reg(3), 1), Reg(2), CallResult::Used) { return exit; }
    }
    break 'b7;
    }
    match ctx.init_call(4, SymbolId(4)) {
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
    if let Err(exit) = ctx.assign_prop_at(7, (Reg(0), Reg(2)), PathId(0), true) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(8, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    if ctx.load_null(Reg(1)) { return CompiledExit::Destructors { ip: 10 }; }
    return ctx.return_at(10, Some(Reg(1)));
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
    let mut r3: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::copy(r0?); direct::set(&mut r3, value); }
    { let value = ctx.direct_native(f, SymbolId(5), &[r3.take()])?; direct::set(&mut r2, value); }
    'b7: {
    break 'b7;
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F44, fast_u0_f44_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F45, fast_u0_f45_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F46, fast_u0_f46_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(1, &RESTARTS_U0_F47, fast_u0_f47_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F49, fast_u0_f49_body::<G>); }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F52, fast_u0_f52_body::<G>); }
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
    'b856: {    'b853: {    'b852: {    'b850: {    'b848: {    'b847: {    'b846: {    'b845: {    'b844: {    'b840: {    'b837: {    'b836: {    'b835: {    'b834: {    'b831: {    'b829: {    'b828: {    'b827: {    'b826: {    'b824: {    'b822: {    'b821: {    'b820: {    'b819: {    'b817: {    'b816: {    'b815: {    'b814: {    'b811: {    'b810: {    'b808: {    'b805: {    'b804: {    'b802: {    'b801: {    'b800: {    'b799: {    'b796: {    'b793: {    'b791: {    'b790: {    'b788: {    'b786: {    'b785: {    'b783: {    'b780: {    'b779: {    'b777: {    'b776: {    'b775: {    'b774: {    'b771: {    'b770: {    'b768: {    'b765: {    'b764: {    'b762: {    'b761: {    'b760: {    'b759: {    'b756: {    'b755: {    'b753: {    'b750: {    'b748: {    'b747: {    'b746: {    'b745: {    'b744: {    'b741: {    'b740: {    'b738: {    'b735: {    'b734: {    'b732: {    'b729: {    'b728: {    'b726: {    'b725: {    'b724: {    'b723: {    'b721: {    'b720: {    'b718: {    'b715: {    'b714: {    'b713: {    'b712: {    'b710: {    'b707: {    'b704: {    'b701: {    'b699: {    'b698: {    'b697: {    'b696: {    'b693: {    'b691: {    'b690: {    'b688: {    'b686: {    'b683: {    'b682: {    'b681: {    'b679: {    'b676: {    'b674: {    'b673: {    'b671: {    'b668: {    'b667: {    'b664: {    'b659: {    'b657: {    'b656: {    'b654: {    'b651: {    'b650: {    'b649: {    'b645: {    'b642: {    'b641: {    'b639: {    'b638: {    'b637: {    'b631: {    'b627: {    'b626: {    'b625: {    'b623: {    'b620: {    'b617: {    'b616: {    'b615: {    'b614: {    'b609: {    'b608: {    'b606: {    'b603: {    'b602: {    'b600: {    'b599: {    'b598: {    'b597: {    'b595: {    'b593: {    'b590: {    'b589: {    'b587: {    'b584: {    'b583: {    'b580: {    'b577: {    'b573: {    'b572: {    'b571: {    'b568: {    'b567: {    'b566: {    'b563: {    'b562: {    'b561: {    'b560: {    'b558: {    'b555: {    'b554: {    'b552: {    'b549: {    'b548: {    'b546: {    'b545: {    'b544: {    'b540: {    'b539: {    'b538: {    'b537: {    'b533: {    'b530: {    'b529: {    'b527: {    'b525: {    'b523: {    'b521: {    'b520: {    'b519: {    'b515: {    'b514: {    'b513: {    'b511: {    'b510: {    'b509: {    'b507: {    'b506: {    'b505: {    'b504: {    'b501: {    'b499: {    'b496: {    'b495: {    'b493: {    'b490: {    'b489: {    'b487: {    'b484: {    'b483: {    'b481: {    'b478: {    'b477: {    'b476: {    'b471: {    'b468: {    'b467: {    'b465: {    'b462: {    'b461: {    'b459: {    'b456: {    'b455: {    'b454: {    'b453: {    'b451: {    'b448: {    'b447: {    'b446: {    'b445: {    'b443: {    'b440: {    'b437: {    'b434: {    'b432: {    'b429: {    'b428: {    'b427: {    'b422: {    'b421: {    'b420: {    'b418: {    'b417: {    'b416: {    'b415: {    'b413: {    'b412: {    'b410: {    'b407: {    'b406: {    'b405: {    'b404: {    'b402: {    'b399: {    'b396: {    'b393: {    'b391: {    'b390: {    'b389: {    'b388: {    'b385: {    'b382: {    'b381: {    'b379: {    'b377: {    'b374: {    'b373: {    'b371: {    'b369: {    'b368: {    'b367: {    'b366: {    'b363: {    'b361: {    'b360: {    'b359: {    'b357: {    'b356: {    'b355: {    'b354: {    'b351: {    'b348: {    'b347: {    'b345: {    'b343: {    'b340: {    'b339: {    'b337: {    'b334: {    'b333: {    'b331: {    'b328: {    'b327: {    'b325: {    'b323: {    'b322: {    'b321: {    'b320: {    'b318: {    'b317: {    'b316: {    'b315: {    'b313: {    'b309: {    'b308: {    'b307: {    'b306: {    'b302: {    'b301: {    'b300: {    'b299: {    'b295: {    'b294: {    'b293: {    'b292: {    'b290: {    'b287: {    'b286: {    'b285: {    'b284: {    'b282: {    'b279: {    'b276: {    'b273: {    'b271: {    'b268: {    'b267: {    'b266: {    'b255: {    'b252: {    'b251: {    'b248: {    'b245: {    'b242: {    'b234: {    'b233: {    'b229: {    'b226: {    'b225: {    'b222: {    'b219: {    'b218: {    'b215: {    'b212: {    'b211: {    'b208: {    'b203: {    'b200: {    'b199: {    'b198: {    'b194: {    'b191: {    'b190: {    'b189: {    'b185: {    'b182: {    'b181: {    'b180: {    'b176: {    'b174: {    'b171: {    'b170: {    'b169: {    'b165: {    'b162: {    'b161: {    'b160: {    'b156: {    'b153: {    'b152: {    'b151: {    'b147: {    'b144: {    'b143: {    'b142: {    'b138: {    'b135: {    'b134: {    'b133: {    'b130: {    'b127: {    'b126: {    'b124: {    'b121: {    'b120: {    'b117: {    'b116: {    'b115: {    'b113: {    'b110: {    'b107: {    'b104: {    'b102: {    'b98: {    'b95: {    'b94: {    'b93: {    'b92: {    'b90: {    'b88: {    'b87: {    'b83: {    'b81: {    'b80: {    'b77: {    'b76: {    'b72: {    'b70: {    'b68: {    'b65: {    'b64: {    'b60: {    'b57: {    'b56: {    'b53: {    'b50: {    'b49: {    'b47: {    'b44: {    'b43: {    'b40: {    'b37: {    'b36: {    'b33: {    'b30: {    'b29: {    'b25: {    'b22: {    'b21: {    'b17: {    'b14: {    'b13: {    'b9: {    'b6: {    'b5: {    'b4: {    'b0: {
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
        120 => break 'b120,
        121 => break 'b121,
        124 => break 'b124,
        126 => break 'b126,
        127 => break 'b127,
        130 => break 'b130,
        133 => break 'b133,
        134 => break 'b134,
        135 => break 'b135,
        138 => break 'b138,
        142 => break 'b142,
        143 => break 'b143,
        144 => break 'b144,
        147 => break 'b147,
        151 => break 'b151,
        152 => break 'b152,
        153 => break 'b153,
        156 => break 'b156,
        160 => break 'b160,
        161 => break 'b161,
        162 => break 'b162,
        165 => break 'b165,
        169 => break 'b169,
        170 => break 'b170,
        171 => break 'b171,
        174 => break 'b174,
        176 => break 'b176,
        180 => break 'b180,
        181 => break 'b181,
        182 => break 'b182,
        185 => break 'b185,
        189 => break 'b189,
        190 => break 'b190,
        191 => break 'b191,
        194 => break 'b194,
        198 => break 'b198,
        199 => break 'b199,
        200 => break 'b200,
        203 => break 'b203,
        208 => break 'b208,
        211 => break 'b211,
        212 => break 'b212,
        215 => break 'b215,
        218 => break 'b218,
        219 => break 'b219,
        222 => break 'b222,
        225 => break 'b225,
        226 => break 'b226,
        229 => break 'b229,
        233 => break 'b233,
        234 => break 'b234,
        242 => break 'b242,
        245 => break 'b245,
        248 => break 'b248,
        251 => break 'b251,
        252 => break 'b252,
        255 => break 'b255,
        266 => break 'b266,
        267 => break 'b267,
        268 => break 'b268,
        271 => break 'b271,
        273 => break 'b273,
        276 => break 'b276,
        279 => break 'b279,
        282 => break 'b282,
        284 => break 'b284,
        285 => break 'b285,
        286 => break 'b286,
        287 => break 'b287,
        290 => break 'b290,
        292 => break 'b292,
        293 => break 'b293,
        294 => break 'b294,
        295 => break 'b295,
        299 => break 'b299,
        300 => break 'b300,
        301 => break 'b301,
        302 => break 'b302,
        306 => break 'b306,
        307 => break 'b307,
        308 => break 'b308,
        309 => break 'b309,
        313 => break 'b313,
        315 => break 'b315,
        316 => break 'b316,
        317 => break 'b317,
        318 => break 'b318,
        320 => break 'b320,
        321 => break 'b321,
        322 => break 'b322,
        323 => break 'b323,
        325 => break 'b325,
        327 => break 'b327,
        328 => break 'b328,
        331 => break 'b331,
        333 => break 'b333,
        334 => break 'b334,
        337 => break 'b337,
        339 => break 'b339,
        340 => break 'b340,
        343 => break 'b343,
        345 => break 'b345,
        347 => break 'b347,
        348 => break 'b348,
        351 => break 'b351,
        354 => break 'b354,
        355 => break 'b355,
        356 => break 'b356,
        357 => break 'b357,
        359 => break 'b359,
        360 => break 'b360,
        361 => break 'b361,
        363 => break 'b363,
        366 => break 'b366,
        367 => break 'b367,
        368 => break 'b368,
        369 => break 'b369,
        371 => break 'b371,
        373 => break 'b373,
        374 => break 'b374,
        377 => break 'b377,
        379 => break 'b379,
        381 => break 'b381,
        382 => break 'b382,
        385 => break 'b385,
        388 => break 'b388,
        389 => break 'b389,
        390 => break 'b390,
        391 => break 'b391,
        393 => break 'b393,
        396 => break 'b396,
        399 => break 'b399,
        402 => break 'b402,
        404 => break 'b404,
        405 => break 'b405,
        406 => break 'b406,
        407 => break 'b407,
        410 => break 'b410,
        412 => break 'b412,
        413 => break 'b413,
        415 => break 'b415,
        416 => break 'b416,
        417 => break 'b417,
        418 => break 'b418,
        420 => break 'b420,
        421 => break 'b421,
        422 => break 'b422,
        427 => break 'b427,
        428 => break 'b428,
        429 => break 'b429,
        432 => break 'b432,
        434 => break 'b434,
        437 => break 'b437,
        440 => break 'b440,
        443 => break 'b443,
        445 => break 'b445,
        446 => break 'b446,
        447 => break 'b447,
        448 => break 'b448,
        451 => break 'b451,
        453 => break 'b453,
        454 => break 'b454,
        455 => break 'b455,
        456 => break 'b456,
        459 => break 'b459,
        461 => break 'b461,
        462 => break 'b462,
        465 => break 'b465,
        467 => break 'b467,
        468 => break 'b468,
        471 => break 'b471,
        476 => break 'b476,
        477 => break 'b477,
        478 => break 'b478,
        481 => break 'b481,
        483 => break 'b483,
        484 => break 'b484,
        487 => break 'b487,
        489 => break 'b489,
        490 => break 'b490,
        493 => break 'b493,
        495 => break 'b495,
        496 => break 'b496,
        499 => break 'b499,
        501 => break 'b501,
        504 => break 'b504,
        505 => break 'b505,
        506 => break 'b506,
        507 => break 'b507,
        509 => break 'b509,
        510 => break 'b510,
        511 => break 'b511,
        513 => break 'b513,
        514 => break 'b514,
        515 => break 'b515,
        519 => break 'b519,
        520 => break 'b520,
        521 => break 'b521,
        523 => break 'b523,
        525 => break 'b525,
        527 => break 'b527,
        529 => break 'b529,
        530 => break 'b530,
        533 => break 'b533,
        537 => break 'b537,
        538 => break 'b538,
        539 => break 'b539,
        540 => break 'b540,
        544 => break 'b544,
        545 => break 'b545,
        546 => break 'b546,
        548 => break 'b548,
        549 => break 'b549,
        552 => break 'b552,
        554 => break 'b554,
        555 => break 'b555,
        558 => break 'b558,
        560 => break 'b560,
        561 => break 'b561,
        562 => break 'b562,
        563 => break 'b563,
        566 => break 'b566,
        567 => break 'b567,
        568 => break 'b568,
        571 => break 'b571,
        572 => break 'b572,
        573 => break 'b573,
        577 => break 'b577,
        580 => break 'b580,
        583 => break 'b583,
        584 => break 'b584,
        587 => break 'b587,
        589 => break 'b589,
        590 => break 'b590,
        593 => break 'b593,
        595 => break 'b595,
        597 => break 'b597,
        598 => break 'b598,
        599 => break 'b599,
        600 => break 'b600,
        602 => break 'b602,
        603 => break 'b603,
        606 => break 'b606,
        608 => break 'b608,
        609 => break 'b609,
        614 => break 'b614,
        615 => break 'b615,
        616 => break 'b616,
        617 => break 'b617,
        620 => break 'b620,
        623 => break 'b623,
        625 => break 'b625,
        626 => break 'b626,
        627 => break 'b627,
        631 => break 'b631,
        637 => break 'b637,
        638 => break 'b638,
        639 => break 'b639,
        641 => break 'b641,
        642 => break 'b642,
        645 => break 'b645,
        649 => break 'b649,
        650 => break 'b650,
        651 => break 'b651,
        654 => break 'b654,
        656 => break 'b656,
        657 => break 'b657,
        659 => break 'b659,
        664 => break 'b664,
        667 => break 'b667,
        668 => break 'b668,
        671 => break 'b671,
        673 => break 'b673,
        674 => break 'b674,
        676 => break 'b676,
        679 => break 'b679,
        681 => break 'b681,
        682 => break 'b682,
        683 => break 'b683,
        686 => break 'b686,
        688 => break 'b688,
        690 => break 'b690,
        691 => break 'b691,
        693 => break 'b693,
        696 => break 'b696,
        697 => break 'b697,
        698 => break 'b698,
        699 => break 'b699,
        701 => break 'b701,
        704 => break 'b704,
        707 => break 'b707,
        710 => break 'b710,
        712 => break 'b712,
        713 => break 'b713,
        714 => break 'b714,
        715 => break 'b715,
        718 => break 'b718,
        720 => break 'b720,
        721 => break 'b721,
        723 => break 'b723,
        724 => break 'b724,
        725 => break 'b725,
        726 => break 'b726,
        728 => break 'b728,
        729 => break 'b729,
        732 => break 'b732,
        734 => break 'b734,
        735 => break 'b735,
        738 => break 'b738,
        740 => break 'b740,
        741 => break 'b741,
        744 => break 'b744,
        745 => break 'b745,
        746 => break 'b746,
        747 => break 'b747,
        748 => break 'b748,
        750 => break 'b750,
        753 => break 'b753,
        755 => break 'b755,
        756 => break 'b756,
        759 => break 'b759,
        760 => break 'b760,
        761 => break 'b761,
        762 => break 'b762,
        764 => break 'b764,
        765 => break 'b765,
        768 => break 'b768,
        770 => break 'b770,
        771 => break 'b771,
        774 => break 'b774,
        775 => break 'b775,
        776 => break 'b776,
        777 => break 'b777,
        779 => break 'b779,
        780 => break 'b780,
        783 => break 'b783,
        785 => break 'b785,
        786 => break 'b786,
        788 => break 'b788,
        790 => break 'b790,
        791 => break 'b791,
        793 => break 'b793,
        796 => break 'b796,
        799 => break 'b799,
        800 => break 'b800,
        801 => break 'b801,
        802 => break 'b802,
        804 => break 'b804,
        805 => break 'b805,
        808 => break 'b808,
        810 => break 'b810,
        811 => break 'b811,
        814 => break 'b814,
        815 => break 'b815,
        816 => break 'b816,
        817 => break 'b817,
        819 => break 'b819,
        820 => break 'b820,
        821 => break 'b821,
        822 => break 'b822,
        824 => break 'b824,
        826 => break 'b826,
        827 => break 'b827,
        828 => break 'b828,
        829 => break 'b829,
        831 => break 'b831,
        834 => break 'b834,
        835 => break 'b835,
        836 => break 'b836,
        837 => break 'b837,
        840 => break 'b840,
        844 => break 'b844,
        845 => break 'b845,
        846 => break 'b846,
        847 => break 'b847,
        848 => break 'b848,
        850 => break 'b850,
        852 => break 'b852,
        853 => break 'b853,
        856 => break 'b856,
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
            if let Err(exit) = ctx.direct_result(93, Reg(29), value) { return exit; }
            break 'c93;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(93, FunctionId(5), (Reg(94), 1), (false, Reg(29)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(94, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 96 }; }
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
    break 'b127;
    }
    if let Err(exit) = ctx.instance_of(104, Reg(30), Reg(29), SymbolId(13)) { return exit; }
    match ctx.is_truthy(105, Reg(30)) {
        Ok(true) => { break 'b107; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b126;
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
    if let Err(exit) = ctx.load_const(117, Reg(95), ConstId(32)) { return exit; }
    if ctx.load_bool(Reg(96), true) { return CompiledExit::Destructors { ip: 119 }; }
    if let Err(exit) = ctx.call_native_direct(119, SymbolId(14), (Reg(94), 3), Reg(31), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(120, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 122 }; }
    if let Err(exit) = ctx.load_const(122, Reg(31), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(123, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 125 }; }
    break 'b127;
    }
    return ctx.interpret_at(126);
    }
    if ctx.load_int(Reg(31), 0i64) { return CompiledExit::Destructors { ip: 128 }; }
    if let Err(exit) = ctx.assign_reg(128, Reg(1), Reg(31)) { return exit; }
    break 'b176;
    }
    if let Err(exit) = ctx.load_const(130, Reg(97), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.move_reg(131, Reg(98), Reg(1)) { return exit; }
    'c132: {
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
            if let Err(exit) = ctx.direct_result(132, Reg(94), value) { return exit; }
            break 'c132;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(132, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(133, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(134, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 136 }; }
    if let Err(exit) = ctx.load_const(136, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(137, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 139 }; }
    if ctx.load_int(Reg(97), 5i64) { return CompiledExit::Destructors { ip: 140 }; }
    if let Err(exit) = ctx.load_const(140, Reg(98), ConstId(34)) { return exit; }
    'c141: {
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
            if let Err(exit) = ctx.direct_result(141, Reg(94), value) { return exit; }
            break 'c141;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(141, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(142, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(143, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 145 }; }
    if let Err(exit) = ctx.load_const(145, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(146, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 148 }; }
    if let Err(exit) = ctx.load_const(148, Reg(97), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.load_const(149, Reg(98), ConstId(34)) { return exit; }
    'c150: {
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
            if let Err(exit) = ctx.direct_result(150, Reg(94), value) { return exit; }
            break 'c150;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(150, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(151, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(152, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 154 }; }
    if let Err(exit) = ctx.load_const(154, Reg(32), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(155, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 157 }; }
    if let Err(exit) = ctx.load_const(157, Reg(97), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.move_reg(158, Reg(98), Reg(1)) { return exit; }
    'c159: {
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
            if let Err(exit) = ctx.direct_result(159, Reg(94), value) { return exit; }
            break 'c159;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(159, FunctionId(9), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(160, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(161, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 163 }; }
    if let Err(exit) = ctx.load_const(163, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(164, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 166 }; }
    if ctx.load_int(Reg(97), 3i64) { return CompiledExit::Destructors { ip: 167 }; }
    if let Err(exit) = ctx.load_const(167, Reg(98), ConstId(34)) { return exit; }
    'c168: {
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
            if let Err(exit) = ctx.direct_result(168, Reg(94), value) { return exit; }
            break 'c168;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(168, FunctionId(9), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(169, SymbolId(15), (Reg(94), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(170, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 172 }; }
    if let Err(exit) = ctx.load_const(172, Reg(32), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(173, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 175 }; }
    if let Err(exit) = ctx.inc_dec_local(175, IncDec::PostIncrement, Reg(33), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(176, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(130) { return exit; } state = 130; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(97), true) { return CompiledExit::Destructors { ip: 178 }; }
    if let Err(exit) = ctx.load_const(178, Reg(98), ConstId(36)) { return exit; }
    'c179: {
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
            if let Err(exit) = ctx.direct_result(179, Reg(94), value) { return exit; }
            break 'c179;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(179, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(180, SymbolId(15), (Reg(94), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(181, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 183 }; }
    if let Err(exit) = ctx.load_const(183, Reg(34), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(184, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 186 }; }
    if ctx.load_null(Reg(97)) { return CompiledExit::Destructors { ip: 187 }; }
    if let Err(exit) = ctx.load_const(187, Reg(98), ConstId(37)) { return exit; }
    'c188: {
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
            if let Err(exit) = ctx.direct_result(188, Reg(94), value) { return exit; }
            break 'c188;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(188, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(189, SymbolId(15), (Reg(94), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(190, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 192 }; }
    if let Err(exit) = ctx.load_const(192, Reg(34), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(193, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 195 }; }
    if let Err(exit) = ctx.load_const(195, Reg(97), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.load_const(196, Reg(98), ConstId(39)) { return exit; }
    'c197: {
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
            if let Err(exit) = ctx.direct_result(197, Reg(94), value) { return exit; }
            break 'c197;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(197, FunctionId(8), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(198, SymbolId(15), (Reg(94), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(199, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 201 }; }
    if let Err(exit) = ctx.load_const(201, Reg(34), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(202, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 204 }; }
    if let Err(exit) = ctx.assign_const(204, Reg(4), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.move_reg(205, Reg(94), Reg(4)) { return exit; }
    if ctx.load_int(Reg(95), 3i64) { return CompiledExit::Destructors { ip: 207 }; }
    'c207: {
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
            if let Err(exit) = ctx.direct_result(207, Reg(35), value) { return exit; }
            break 'c207;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(207, FunctionId(10), (Reg(94), 2), (false, Reg(35)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_take(208, Reg(5), Reg(35)) { return exit; }
    if let Err(exit) = ctx.move_reg(209, Reg(94), Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(210, SymbolId(15), (Reg(94), 1), Reg(36), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(211, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 213 }; }
    if let Err(exit) = ctx.load_const(213, Reg(36), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(214, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 216 }; }
    if let Err(exit) = ctx.move_reg(216, Reg(94), Reg(5)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(217, SymbolId(15), (Reg(94), 1), Reg(36), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(218, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 220 }; }
    if let Err(exit) = ctx.load_const(220, Reg(36), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(221, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 223 }; }
    if let Err(exit) = ctx.load_const(223, Reg(94), ConstId(40)) { return exit; }
    'c224: {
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
            if let Err(exit) = ctx.direct_result(224, Reg(36), value) { return exit; }
            break 'c224;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(224, FunctionId(11), (Reg(94), 1), (false, Reg(36)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(225, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 227 }; }
    if let Err(exit) = ctx.load_const(227, Reg(36), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(228, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 230 }; }
    if let Err(exit) = ctx.assign_const(230, Reg(6), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.new_array(231, Reg(37), 2) { return exit; }
    if let Err(exit) = ctx.make_reference(232, Reg(38), PathId(3)) { return exit; }
    }
    return ctx.interpret_at(233);
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 235 }; }
    if let Err(exit) = ctx.load_const(235, Reg(38), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.array_push(236, Reg(37), Reg(38)) { return exit; }
    if let Err(exit) = ctx.assign_take(237, Reg(7), Reg(37)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 239 }; }
    if let Err(exit) = ctx.move_reg(239, Reg(94), Reg(7)) { return exit; }
    if ctx.load_int(Reg(95), 0i64) { return CompiledExit::Destructors { ip: 241 }; }
    'c241: {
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
            if let Err(exit) = ctx.direct_result(241, Reg(39), value) { return exit; }
            break 'c241;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(241, FunctionId(12), (Reg(94), 2), (false, Reg(39)), phera_aot_u0_f13::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_take(242, Reg(8), Reg(39)) { return exit; }
    if let Err(exit) = ctx.move_reg(243, Reg(40), Reg(6)) { return exit; }
    if let Err(exit) = ctx.echo(244, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 246 }; }
    if let Err(exit) = ctx.load_const(246, Reg(40), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(247, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 249 }; }
    if let Err(exit) = ctx.move_reg(249, Reg(94), Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(250, SymbolId(15), (Reg(94), 1), Reg(40), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(251, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 253 }; }
    if let Err(exit) = ctx.load_const(253, Reg(40), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(254, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 256 }; }
    if let Err(exit) = ctx.new_array(256, Reg(40), 65535) { return exit; }
    if let Err(exit) = ctx.fetch_constant(257, Reg(41), SymbolId(21)) { return exit; }
    if let Err(exit) = ctx.load_const(258, Reg(42), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.array_set(259, Reg(40), Reg(41), Reg(42)) { return exit; }
    if ctx.clear_reg(Reg(41)) { return CompiledExit::Destructors { ip: 261 }; }
    if let Err(exit) = ctx.assign_take(261, Reg(9), Reg(40)) { return exit; }
    if ctx.clear_reg(Reg(42)) { return CompiledExit::Destructors { ip: 263 }; }
    if let Err(exit) = ctx.move_reg(263, Reg(97), Reg(9)) { return exit; }
    if let Err(exit) = ctx.load_const(264, Reg(98), ConstId(44)) { return exit; }
    'c265: {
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
            if let Err(exit) = ctx.direct_result(265, Reg(94), value) { return exit; }
            break 'c265;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(265, FunctionId(10), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(266, SymbolId(15), (Reg(94), 1), Reg(44), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(267, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 269 }; }
    if let Err(exit) = ctx.load_const(269, Reg(44), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(270, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 272 }; }
    break 'b293;
    }
    if let Err(exit) = ctx.instance_of(273, Reg(44), Reg(43), SymbolId(22)) { return exit; }
    match ctx.is_truthy(274, Reg(44)) {
        Ok(true) => { break 'b276; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b292;
    }
    if let Err(exit) = ctx.assign_take(276, Reg(3), Reg(43)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(277, BuiltinUnary::GetClass, Reg(45), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(278, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 280 }; }
    if let Err(exit) = ctx.load_const(280, Reg(45), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(281, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 283 }; }
    match ctx.call_method_at(283, MethodSiteId(1), Reg(45)) {
        Ok(284) => {}
        Ok(286) => { break 'b286; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(284, Reg(3), NameId(47)) {
        Ok(285) => {}
        Ok(286) => { break 'b286; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(285, Reg(45)) { return exit; }
    }
    if let Err(exit) = ctx.echo(286, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 288 }; }
    if let Err(exit) = ctx.load_const(288, Reg(45), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(289, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 291 }; }
    break 'b293;
    }
    return ctx.interpret_at(292);
    }
    match ctx.new_object(293, SymbolId(12)) {
        Ok(294) => {}
        Ok(295) => { break 'b295; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(294, Reg(45)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(295, Reg(10), Reg(45)) { return exit; }
    if ctx.load_int(Reg(46), 0i64) { return CompiledExit::Destructors { ip: 297 }; }
    if let Err(exit) = ctx.assign_reg(297, Reg(1), Reg(46)) { return exit; }
    break 'b325;
    }
    match ctx.init_method_call(299, Reg(10), NameId(48)) {
        Ok(300) => {}
        Ok(301) => { break 'b301; }
        Ok(302) => { break 'b302; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(300, Reg(47), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(301, Reg(48), ConstId(45)) { return exit; }
    }
    if let Err(exit) = ctx.concat(302, Reg(47), Reg(47), Reg(48)) { return exit; }
    if let Err(exit) = ctx.concat(303, Reg(47), Reg(47), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(304, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(305, Reg(47), phera_aot_u0_f19::<G>) { return exit; }
    }
    match ctx.init_method_call(306, Reg(47), NameId(49)) {
        Ok(307) => {}
        Ok(308) => { break 'b308; }
        Ok(309) => { break 'b309; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(307, Reg(48), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(308, Reg(49), ConstId(46)) { return exit; }
    }
    if let Err(exit) = ctx.concat(309, Reg(48), Reg(48), Reg(49)) { return exit; }
    if let Err(exit) = ctx.concat(310, Reg(48), Reg(48), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(311, Reg(48)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(312, Reg(48), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 314 }; }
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
            if let Err(exit) = ctx.direct_result(314, Reg(49), value) { return exit; }
            break 'b318;
        }
    }
    match ctx.call_method_known(314, MethodSiteId(2), Reg(49), phera_aot_u0_f23::<G>) {
        Ok(315) => {}
        Ok(318) => { break 'b318; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(315, Reg(48), NameId(16)) {
        Ok(316) => {}
        Ok(317) => { break 'b317; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 317 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(317, Reg(49), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 319 }; }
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
            if let Err(exit) = ctx.direct_result(319, Reg(47), value) { return exit; }
            break 'b323;
        }
    }
    match ctx.call_method_known(319, MethodSiteId(3), Reg(47), phera_aot_u0_f20::<G>) {
        Ok(320) => {}
        Ok(323) => { break 'b323; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(320, Reg(10), NameId(50)) {
        Ok(321) => {}
        Ok(322) => { break 'b322; }
        Ok(323) => { break 'b323; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(321, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(322, Reg(47), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 324 }; }
    if let Err(exit) = ctx.inc_dec_local(324, IncDec::PostIncrement, Reg(50), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(325, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(299) { return exit; } state = 299; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(326, (Reg(51), Reg(10)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(327, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 329 }; }
    if let Err(exit) = ctx.load_const(329, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(330, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 332 }; }
    if let Err(exit) = ctx.fetch_prop_at(332, (Reg(51), Reg(10)), PathId(5), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(333, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 335 }; }
    if let Err(exit) = ctx.load_const(335, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(336, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 338 }; }
    if let Err(exit) = ctx.fetch_prop_at(338, (Reg(51), Reg(10)), PathId(6), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(339, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 341 }; }
    if let Err(exit) = ctx.load_const(341, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(342, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 344 }; }
    if let Err(exit) = ctx.fetch_prop_at(344, (Reg(94), Reg(10)), PathId(7), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(95), true) { return CompiledExit::Destructors { ip: 346 }; }
    if let Err(exit) = ctx.call_native_direct(346, SymbolId(23), (Reg(94), 2), Reg(51), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(347, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 349 }; }
    if let Err(exit) = ctx.load_const(349, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(350, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 352 }; }
    if let Err(exit) = ctx.load_const(352, Reg(51), ConstId(47)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(353, Reg(51), value) { return exit; }
            break 'b357;
        }
    }
    match ctx.call_method_known(353, MethodSiteId(4), Reg(51), phera_aot_u0_f20::<G>) {
        Ok(354) => {}
        Ok(357) => { break 'b357; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(354, Reg(10), NameId(50)) {
        Ok(355) => {}
        Ok(356) => { break 'b356; }
        Ok(357) => { break 'b357; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(355, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(356, Reg(51), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 358 }; }
    match ctx.init_method_call(358, Reg(10), NameId(51)) {
        Ok(359) => {}
        Ok(360) => { break 'b360; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(359, SymbolId(12)) {
        Ok(360) => {}
        Ok(361) => { break 'b361; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(360, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(361, Reg(51)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(362, Reg(51), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 364 }; }
    if ctx.load_null(Reg(51)) { return CompiledExit::Destructors { ip: 365 }; }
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
            if let Err(exit) = ctx.direct_result(365, Reg(51), value) { return exit; }
            break 'b369;
        }
    }
    match ctx.call_method_known(365, MethodSiteId(5), Reg(51), phera_aot_u0_f21::<G>) {
        Ok(366) => {}
        Ok(369) => { break 'b369; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(366, Reg(10), NameId(51)) {
        Ok(367) => {}
        Ok(368) => { break 'b368; }
        Ok(369) => { break 'b369; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(367, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(368, Reg(51), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 370 }; }
    if let Err(exit) = ctx.fetch_prop_at(370, (Reg(94), Reg(10)), PathId(8), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(95), true) { return CompiledExit::Destructors { ip: 372 }; }
    if let Err(exit) = ctx.call_native_direct(372, SymbolId(23), (Reg(94), 2), Reg(51), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(373, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 375 }; }
    if let Err(exit) = ctx.load_const(375, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(376, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 378 }; }
    if let Err(exit) = ctx.fetch_prop_at(378, (Reg(94), Reg(10)), PathId(9), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(95), true) { return CompiledExit::Destructors { ip: 380 }; }
    if let Err(exit) = ctx.call_native_direct(380, SymbolId(23), (Reg(94), 2), Reg(51), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(381, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 383 }; }
    if let Err(exit) = ctx.load_const(383, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(384, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 386 }; }
    if let Err(exit) = ctx.load_const(386, Reg(52), ConstId(5)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(387, Reg(52), value) { return exit; }
            break 'b391;
        }
    }
    match ctx.call_method_known(387, MethodSiteId(6), Reg(52), phera_aot_u0_f22::<G>) {
        Ok(388) => {}
        Ok(391) => { break 'b391; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(388, Reg(10), NameId(49)) {
        Ok(389) => {}
        Ok(390) => { break 'b390; }
        Ok(391) => { break 'b391; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(389, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(390, Reg(52), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 392 }; }
    break 'b413;
    }
    if let Err(exit) = ctx.instance_of(393, Reg(52), Reg(51), SymbolId(13)) { return exit; }
    match ctx.is_truthy(394, Reg(52)) {
        Ok(true) => { break 'b396; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b412;
    }
    if let Err(exit) = ctx.assign_take(396, Reg(3), Reg(51)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(397, BuiltinUnary::GetClass, Reg(53), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(398, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 400 }; }
    if let Err(exit) = ctx.load_const(400, Reg(53), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(401, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 403 }; }
    match ctx.call_method_at(403, MethodSiteId(7), Reg(53)) {
        Ok(404) => {}
        Ok(406) => { break 'b406; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(404, Reg(3), NameId(47)) {
        Ok(405) => {}
        Ok(406) => { break 'b406; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(405, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.echo(406, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 408 }; }
    if let Err(exit) = ctx.load_const(408, Reg(53), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(409, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 411 }; }
    break 'b413;
    }
    return ctx.interpret_at(412);
    }
    if ctx.load_int(Reg(53), 42i64) { return CompiledExit::Destructors { ip: 414 }; }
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
            if let Err(exit) = ctx.direct_result(414, Reg(53), value) { return exit; }
            break 'b418;
        }
    }
    match ctx.call_method_known(414, MethodSiteId(8), Reg(53), phera_aot_u0_f22::<G>) {
        Ok(415) => {}
        Ok(418) => { break 'b418; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(415, Reg(10), NameId(49)) {
        Ok(416) => {}
        Ok(417) => { break 'b417; }
        Ok(418) => { break 'b418; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(416, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(417, Reg(53), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 419 }; }
    match ctx.init_call(419, SymbolId(24)) {
        Ok(420) => {}
        Ok(421) => { break 'b421; }
        Ok(422) => { break 'b422; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(420, PathId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(421, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 423 }; }
    if let Err(exit) = ctx.load_const(423, Reg(54), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.load_const(424, Reg(99), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.load_const(425, Reg(100), ConstId(50)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(426, Reg(54), value) { return exit; }
            break 'b432;
        }
    }
    match ctx.call_method_known(426, MethodSiteId(9), Reg(54), phera_aot_u0_f24::<G>) {
        Ok(427) => {}
        Ok(432) => { break 'b432; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(427, Reg(10), NameId(52)) {
        Ok(428) => {}
        Ok(429) => { break 'b429; }
        Ok(432) => { break 'b432; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(428, Reg(54)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(429, Reg(99)) { return exit; }
    if let Err(exit) = ctx.send_value(430, Reg(100)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(431, Reg(54), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 433 }; }
    break 'b454;
    }
    if let Err(exit) = ctx.instance_of(434, Reg(54), Reg(53), SymbolId(13)) { return exit; }
    match ctx.is_truthy(435, Reg(54)) {
        Ok(true) => { break 'b437; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b453;
    }
    if let Err(exit) = ctx.assign_take(437, Reg(3), Reg(53)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(438, BuiltinUnary::GetClass, Reg(55), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(439, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 441 }; }
    if let Err(exit) = ctx.load_const(441, Reg(55), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(442, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 444 }; }
    match ctx.call_method_at(444, MethodSiteId(10), Reg(55)) {
        Ok(445) => {}
        Ok(447) => { break 'b447; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(445, Reg(3), NameId(47)) {
        Ok(446) => {}
        Ok(447) => { break 'b447; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(446, Reg(55)) { return exit; }
    }
    if let Err(exit) = ctx.echo(447, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 449 }; }
    if let Err(exit) = ctx.load_const(449, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(450, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 452 }; }
    break 'b454;
    }
    return ctx.interpret_at(453);
    }
    if let Err(exit) = ctx.fetch_prop_at(454, (Reg(55), Reg(10)), PathId(11), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(455, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 457 }; }
    if let Err(exit) = ctx.load_const(457, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(458, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 460 }; }
    if let Err(exit) = ctx.fetch_prop_at(460, (Reg(55), Reg(10)), PathId(12), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(461, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 463 }; }
    if let Err(exit) = ctx.load_const(463, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(464, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 466 }; }
    if let Err(exit) = ctx.fetch_prop_at(466, (Reg(55), Reg(10)), PathId(13), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(467, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 469 }; }
    if let Err(exit) = ctx.load_const(469, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(470, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 472 }; }
    if let Err(exit) = ctx.load_const(472, Reg(55), ConstId(48)) { return exit; }
    if ctx.load_int(Reg(101), 7i64) { return CompiledExit::Destructors { ip: 474 }; }
    if let Err(exit) = ctx.load_const(474, Reg(102), ConstId(51)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(475, Reg(55), value) { return exit; }
            break 'b481;
        }
    }
    match ctx.call_method_known(475, MethodSiteId(11), Reg(55), phera_aot_u0_f24::<G>) {
        Ok(476) => {}
        Ok(481) => { break 'b481; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(476, Reg(10), NameId(52)) {
        Ok(477) => {}
        Ok(478) => { break 'b478; }
        Ok(481) => { break 'b481; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(477, Reg(55)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(478, Reg(101)) { return exit; }
    if let Err(exit) = ctx.send_value(479, Reg(102)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(480, Reg(55), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 482 }; }
    if let Err(exit) = ctx.fetch_prop_at(482, (Reg(55), Reg(10)), PathId(14), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(483, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 485 }; }
    if let Err(exit) = ctx.load_const(485, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(486, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 488 }; }
    if let Err(exit) = ctx.fetch_prop_at(488, (Reg(55), Reg(10)), PathId(15), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(489, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 491 }; }
    if let Err(exit) = ctx.load_const(491, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(492, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 494 }; }
    if let Err(exit) = ctx.fetch_prop_at(494, (Reg(55), Reg(10)), PathId(16), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(495, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 497 }; }
    if let Err(exit) = ctx.load_const(497, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(498, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 500 }; }
    if let Err(exit) = ctx.fetch_prop_at(500, (Reg(11), Reg(10)), PathId(17), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_int(Reg(56), 0i64) { return CompiledExit::Destructors { ip: 502 }; }
    if let Err(exit) = ctx.assign_reg(502, Reg(1), Reg(56)) { return exit; }
    break 'b521;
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
            if let Err(exit) = ctx.direct_result(504, Reg(57), value) { return exit; }
            break 'b507;
        }
    }
    match ctx.call_method_known(504, MethodSiteId(12), Reg(57), phera_aot_u0_f25::<G>) {
        Ok(505) => {}
        Ok(507) => { break 'b507; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(505, Reg(10), NameId(53)) {
        Ok(506) => {}
        Ok(507) => { break 'b507; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(506, Reg(57), phera_aot_u0_f25::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 508 }; }
    match ctx.call_method_known(508, MethodSiteId(13), Reg(57), phera_aot_u0_f26::<G>) {
        Ok(509) => {}
        Ok(511) => { break 'b511; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(509, Reg(10), NameId(54)) {
        Ok(510) => {}
        Ok(511) => { break 'b511; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(510, Reg(57), phera_aot_u0_f26::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 512 }; }
    match ctx.init_method_call(512, Reg(10), NameId(55)) {
        Ok(513) => {}
        Ok(514) => { break 'b514; }
        Ok(515) => { break 'b515; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(513, Reg(57), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(514, Reg(58), ConstId(52)) { return exit; }
    }
    if let Err(exit) = ctx.concat(515, Reg(57), Reg(57), Reg(58)) { return exit; }
    if let Err(exit) = ctx.concat(516, Reg(57), Reg(57), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(517, Reg(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(518, Reg(57), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(519, phera_bytecode::RegisterSet { first: Reg(57), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(520, IncDec::PostIncrement, Reg(59), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(521, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(504) { return exit; } state = 504; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(522, (Reg(60), Reg(10)), PathId(18), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(523, BinaryOp::Subtract, Reg(60), Reg(60), Reg(11)) { return exit; }
    if let Err(exit) = ctx.echo(524, Reg(60)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(525, Reg(60), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(526, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 528 }; }
    if let Err(exit) = ctx.fetch_prop_at(528, (Reg(60), Reg(10)), PathId(19), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(529, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 531 }; }
    if let Err(exit) = ctx.load_const(531, Reg(60), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(532, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 534 }; }
    if ctx.load_int(Reg(60), 0i64) { return CompiledExit::Destructors { ip: 535 }; }
    if let Err(exit) = ctx.assign_reg(535, Reg(1), Reg(60)) { return exit; }
    break 'b546;
    }
    match ctx.init_method_call(537, Reg(10), NameId(56)) {
        Ok(538) => {}
        Ok(539) => { break 'b539; }
        Ok(540) => { break 'b540; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(538, Reg(61), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(539, Reg(62), ConstId(53)) { return exit; }
    }
    if let Err(exit) = ctx.concat(540, Reg(61), Reg(61), Reg(62)) { return exit; }
    if let Err(exit) = ctx.concat(541, Reg(61), Reg(61), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(542, Reg(61)) { return exit; }
    if let Err(exit) = ctx.call_prepared(543, Reg(61)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(544, phera_bytecode::RegisterSet { first: Reg(61), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(545, IncDec::PostIncrement, Reg(63), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(546, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(537) { return exit; } state = 537; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(547, (Reg(64), Reg(10)), PathId(20), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(548, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 550 }; }
    if let Err(exit) = ctx.load_const(550, Reg(64), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(551, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 553 }; }
    if let Err(exit) = ctx.fetch_prop_at(553, (Reg(64), Reg(10)), PathId(21), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(554, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 556 }; }
    if let Err(exit) = ctx.load_const(556, Reg(64), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(557, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 559 }; }
    match ctx.init_call(559, SymbolId(24)) {
        Ok(560) => {}
        Ok(561) => { break 'b561; }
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
            if let Err(exit) = ctx.direct_result(560, Reg(64), value) { return exit; }
            break 'b563;
        }
    }
    match ctx.call_method_known(560, MethodSiteId(14), Reg(64), phera_aot_u0_f29::<G>) {
        Ok(561) => {}
        Ok(563) => { break 'b563; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(561, Reg(10), NameId(57)) {
        Ok(562) => {}
        Ok(563) => { break 'b563; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(562, Reg(64), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(563, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(564, PathId(22)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(565, Reg(64), value) { return exit; }
            break 'b568;
        }
    }
    match ctx.call_method_known(565, MethodSiteId(15), Reg(64), phera_aot_u0_f30::<G>) {
        Ok(566) => {}
        Ok(568) => { break 'b568; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(566, Reg(10), NameId(58)) {
        Ok(567) => {}
        Ok(568) => { break 'b568; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(567, Reg(64), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(568, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(569, PathId(23)) { return exit; }
    match ctx.call_method_at(570, MethodSiteId(16), Reg(64)) {
        Ok(571) => {}
        Ok(573) => { break 'b573; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(571, Reg(10), NameId(59)) {
        Ok(572) => {}
        Ok(573) => { break 'b573; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(572, Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.identical(573, Reg(64), (Reg(64), Reg(10)), false) { return exit; }
    if let Err(exit) = ctx.send_value(574, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(575, PathId(24)) { return exit; }
    if let Err(exit) = ctx.call_prepared(576, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 578 }; }
    if let Err(exit) = ctx.move_reg(578, Reg(64), Reg(10)) { return exit; }
    if let Err(exit) = ctx.clone_object(579, Reg(65), Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(580, Reg(12), Reg(65)) { return exit; }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 582 }; }
    if let Err(exit) = ctx.fetch_prop_at(582, (Reg(66), Reg(12)), PathId(25), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(583, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 585 }; }
    if let Err(exit) = ctx.load_const(585, Reg(66), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(586, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 588 }; }
    if let Err(exit) = ctx.fetch_prop_at(588, (Reg(66), Reg(10)), PathId(26), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(589, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 591 }; }
    if let Err(exit) = ctx.load_const(591, Reg(66), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(592, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 594 }; }
    if let Err(exit) = ctx.unset_path(594, PathId(27)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(595, Reg(66), ConstId(54)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(596, Reg(66), value) { return exit; }
            break 'b600;
        }
    }
    match ctx.call_method_known(596, MethodSiteId(17), Reg(66), phera_aot_u0_f19::<G>) {
        Ok(597) => {}
        Ok(600) => { break 'b600; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(597, Reg(10), NameId(48)) {
        Ok(598) => {}
        Ok(599) => { break 'b599; }
        Ok(600) => { break 'b600; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(598, Reg(66)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(599, Reg(66), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 601 }; }
    if let Err(exit) = ctx.fetch_prop_at(601, (Reg(66), Reg(10)), PathId(28), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(602, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 604 }; }
    if let Err(exit) = ctx.load_const(604, Reg(66), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(605, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 607 }; }
    if let Err(exit) = ctx.make_reference(607, Reg(93), PathId(29)) { return exit; }
    }
    return ctx.interpret_at(608);
    }
    if ctx.clear_reg(Reg(93)) { return CompiledExit::Destructors { ip: 610 }; }
    if let Err(exit) = ctx.move_reg(610, Reg(67), Reg(13)) { return exit; }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 612 }; }
    if let Err(exit) = ctx.load_const(612, Reg(67), ConstId(55)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(613, Reg(67), value) { return exit; }
            break 'b617;
        }
    }
    match ctx.call_method_known(613, MethodSiteId(18), Reg(67), phera_aot_u0_f19::<G>) {
        Ok(614) => {}
        Ok(617) => { break 'b617; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(614, Reg(10), NameId(48)) {
        Ok(615) => {}
        Ok(616) => { break 'b616; }
        Ok(617) => { break 'b617; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(615, Reg(67)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(616, Reg(67), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 618 }; }
    if let Err(exit) = ctx.move_reg(618, Reg(67), Reg(13)) { return exit; }
    if let Err(exit) = ctx.echo(619, Reg(67)) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 621 }; }
    if let Err(exit) = ctx.load_const(621, Reg(67), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(622, Reg(67)) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 624 }; }
    if let Err(exit) = ctx.unset_path(624, PathId(31)) { return exit; }
    }
    match ctx.new_object(625, SymbolId(12)) {
        Ok(626) => {}
        Ok(627) => { break 'b627; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(626, Reg(67)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(627, Reg(14), Reg(67)) { return exit; }
    if ctx.load_int(Reg(68), 0i64) { return CompiledExit::Destructors { ip: 629 }; }
    if let Err(exit) = ctx.assign_reg(629, Reg(1), Reg(68)) { return exit; }
    break 'b639;
    }
    if let Err(exit) = ctx.move_reg(631, Reg(94), Reg(14)) { return exit; }
    if let Err(exit) = ctx.load_const(632, Reg(95), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.load_const(633, Reg(70), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.concat(634, Reg(95), Reg(95), Reg(70)) { return exit; }
    if let Err(exit) = ctx.concat(635, Reg(95), Reg(95), Reg(1)) { return exit; }
    'c636: {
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
            if let Err(exit) = ctx.direct_result(636, Reg(69), value) { return exit; }
            break 'c636;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(636, FunctionId(32), (Reg(94), 2), (false, Reg(69)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.clear_set(637, phera_bytecode::RegisterSet { first: Reg(69), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(638, IncDec::PostIncrement, Reg(71), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(639, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(631) { return exit; } state = 631; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(640, (Reg(72), Reg(14)), PathId(32), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(641, Reg(72)) { return exit; }
    }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 643 }; }
    if let Err(exit) = ctx.load_const(643, Reg(72), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(644, Reg(72)) { return exit; }
    }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 646 }; }
    if ctx.load_int(Reg(72), 0i64) { return CompiledExit::Destructors { ip: 647 }; }
    if let Err(exit) = ctx.assign_reg(647, Reg(1), Reg(72)) { return exit; }
    break 'b688;
    }
    match ctx.new_object(649, SymbolId(26)) {
        Ok(650) => {}
        Ok(651) => { break 'b651; }
        Ok(654) => { break 'b654; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(650, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(651, ConstId(1)) { return exit; }
    if let Err(exit) = ctx.send_const(652, ConstId(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(653, Reg(73), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(654, Reg(15), Reg(73)) { return exit; }
    match ctx.new_object(655, SymbolId(26)) {
        Ok(656) => {}
        Ok(657) => { break 'b657; }
        Ok(659) => { break 'b659; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(74), 10i64) { return CompiledExit::Destructors { ip: 657 }; }
    }
    if let Err(exit) = ctx.send_value(657, Reg(74)) { return exit; }
    if let Err(exit) = ctx.send_local(658, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.new_array(659, Reg(74), 1) { return exit; }
    if let Err(exit) = ctx.move_reg(660, Reg(75), Reg(1)) { return exit; }
    if let Err(exit) = ctx.array_push(661, Reg(74), Reg(75)) { return exit; }
    if let Err(exit) = ctx.send_take(662, Reg(74)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(663, Reg(74), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(664, Reg(16), Reg(74)) { return exit; }
    if ctx.clear_reg(Reg(75)) { return CompiledExit::Destructors { ip: 666 }; }
    if let Err(exit) = ctx.fetch_prop_at(666, (Reg(76), Reg(16)), PathId(33), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(667, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 669 }; }
    if let Err(exit) = ctx.load_const(669, Reg(76), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(670, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 672 }; }
    if let Err(exit) = ctx.fetch_prop_at(672, (Reg(76), Reg(16)), PathId(34), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(673, (Reg(77), Reg(76)), PathId(35), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 675 }; }
    if let Err(exit) = ctx.echo(675, Reg(77)) { return exit; }
    }
    if ctx.clear_reg(Reg(77)) { return CompiledExit::Destructors { ip: 677 }; }
    if let Err(exit) = ctx.load_const(677, Reg(76), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(678, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 680 }; }
    if let Err(exit) = ctx.fetch_prop_at(680, (Reg(94), Reg(16)), PathId(36), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(681, SymbolId(15), (Reg(94), 1), Reg(76), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(682, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 684 }; }
    if let Err(exit) = ctx.load_const(684, Reg(76), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(685, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 687 }; }
    if let Err(exit) = ctx.inc_dec_local(687, IncDec::PostIncrement, Reg(78), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(688, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(649) { return exit; } state = 649; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(689, SymbolId(27)) {
        Ok(690) => {}
        Ok(691) => { break 'b691; }
        Ok(693) => { break 'b693; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(79), 1i64) { return CompiledExit::Destructors { ip: 691 }; }
    }
    if let Err(exit) = ctx.send_value(691, Reg(79)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(692, Reg(79), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(693, Reg(17), Reg(79)) { return exit; }
    if ctx.load_int(Reg(81), 2i64) { return CompiledExit::Destructors { ip: 695 }; }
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
            if let Err(exit) = ctx.direct_result(695, Reg(81), value) { return exit; }
            break 'b699;
        }
    }
    match ctx.call_method_known(695, MethodSiteId(19), Reg(81), phera_aot_u0_f37::<G>) {
        Ok(696) => {}
        Ok(699) => { break 'b699; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(696, Reg(17), NameId(61)) {
        Ok(697) => {}
        Ok(698) => { break 'b698; }
        Ok(699) => { break 'b699; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(697, Reg(81)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(698, Reg(81), phera_aot_u0_f37::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 700 }; }
    break 'b721;
    }
    if let Err(exit) = ctx.instance_of(701, Reg(81), Reg(80), SymbolId(22)) { return exit; }
    match ctx.is_truthy(702, Reg(81)) {
        Ok(true) => { break 'b704; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b720;
    }
    if let Err(exit) = ctx.assign_take(704, Reg(3), Reg(80)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(705, BuiltinUnary::GetClass, Reg(82), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(706, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 708 }; }
    if let Err(exit) = ctx.load_const(708, Reg(82), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(709, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 711 }; }
    match ctx.call_method_at(711, MethodSiteId(20), Reg(82)) {
        Ok(712) => {}
        Ok(714) => { break 'b714; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(712, Reg(3), NameId(47)) {
        Ok(713) => {}
        Ok(714) => { break 'b714; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(713, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.echo(714, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 716 }; }
    if let Err(exit) = ctx.load_const(716, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(717, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 719 }; }
    break 'b721;
    }
    return ctx.interpret_at(720);
    }
    if let Err(exit) = ctx.load_const(721, Reg(82), ConstId(58)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(722, Reg(82), value) { return exit; }
            break 'b726;
        }
    }
    match ctx.call_method_known(722, MethodSiteId(21), Reg(82), phera_aot_u0_f38::<G>) {
        Ok(723) => {}
        Ok(726) => { break 'b726; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(723, Reg(17), NameId(62)) {
        Ok(724) => {}
        Ok(725) => { break 'b725; }
        Ok(726) => { break 'b726; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(724, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(725, Reg(82), phera_aot_u0_f38::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 727 }; }
    if let Err(exit) = ctx.fetch_prop_at(727, (Reg(82), Reg(17)), PathId(37), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(728, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 730 }; }
    if let Err(exit) = ctx.load_const(730, Reg(82), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(731, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 733 }; }
    if let Err(exit) = ctx.fetch_prop_at(733, (Reg(82), Reg(17)), PathId(38), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(734, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 736 }; }
    if let Err(exit) = ctx.load_const(736, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(737, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 739 }; }
    match ctx.new_object(739, SymbolId(28)) {
        Ok(740) => {}
        Ok(741) => { break 'b741; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(740, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(741, Reg(18), Reg(82)) { return exit; }
    if let Err(exit) = ctx.load_const(742, Reg(83), ConstId(59)) { return exit; }
    match ctx.call_method_at(743, MethodSiteId(22), Reg(83)) {
        Ok(744) => {}
        Ok(747) => { break 'b747; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(744, Reg(18), NameId(63)) {
        Ok(745) => {}
        Ok(746) => { break 'b746; }
        Ok(747) => { break 'b747; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(745, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(746, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(747, (Reg(84), Reg(83)), PathId(39), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(83)) { return CompiledExit::Destructors { ip: 749 }; }
    if let Err(exit) = ctx.echo(749, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 751 }; }
    if let Err(exit) = ctx.load_const(751, Reg(83), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(752, Reg(83)) { return exit; }
    }
    if ctx.clear_reg(Reg(83)) { return CompiledExit::Destructors { ip: 754 }; }
    match ctx.new_object(754, SymbolId(29)) {
        Ok(755) => {}
        Ok(756) => { break 'b756; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(755, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(756, Reg(19), Reg(83)) { return exit; }
    if let Err(exit) = ctx.load_const(757, Reg(85), ConstId(60)) { return exit; }
    match ctx.call_method_at(758, MethodSiteId(23), Reg(85)) {
        Ok(759) => {}
        Ok(762) => { break 'b762; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(759, Reg(19), NameId(63)) {
        Ok(760) => {}
        Ok(761) => { break 'b761; }
        Ok(762) => { break 'b762; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(760, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(761, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 763 }; }
    if let Err(exit) = ctx.fetch_prop_at(763, (Reg(85), Reg(19)), PathId(40), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(764, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 766 }; }
    if let Err(exit) = ctx.load_const(766, Reg(85), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(767, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 769 }; }
    match ctx.new_object(769, SymbolId(30)) {
        Ok(770) => {}
        Ok(771) => { break 'b771; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(770, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(771, Reg(20), Reg(85)) { return exit; }
    if let Err(exit) = ctx.load_const(772, Reg(86), ConstId(61)) { return exit; }
    match ctx.call_method_at(773, MethodSiteId(24), Reg(86)) {
        Ok(774) => {}
        Ok(777) => { break 'b777; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(774, Reg(20), NameId(63)) {
        Ok(775) => {}
        Ok(776) => { break 'b776; }
        Ok(777) => { break 'b777; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(775, Reg(86)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(776, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 778 }; }
    if let Err(exit) = ctx.fetch_prop_at(778, (Reg(86), Reg(20)), PathId(41), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(779, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 781 }; }
    if let Err(exit) = ctx.load_const(781, Reg(86), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(782, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 784 }; }
    match ctx.new_object(784, SymbolId(31)) {
        Ok(785) => {}
        Ok(786) => { break 'b786; }
        Ok(788) => { break 'b788; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_class_name(785, Reg(86), SymbolId(32)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(786, Reg(86)) { return exit; }
    if let Err(exit) = ctx.call_prepared(787, Reg(86)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(788, Reg(21), Reg(86)) { return exit; }
    match ctx.init_method_call(789, Reg(21), NameId(64)) {
        Ok(790) => {}
        Ok(791) => { break 'b791; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(790);
    }
    if let Err(exit) = ctx.send_take(791, Reg(87)) { return exit; }
    if let Err(exit) = ctx.call_prepared(792, Reg(87)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(793, Reg(22), Reg(87)) { return exit; }
    if let Err(exit) = ctx.load_const(794, Reg(88), ConstId(62)) { return exit; }
    if let Err(exit) = ctx.echo(795, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 797 }; }
    if ctx.load_int(Reg(88), 5i64) { return CompiledExit::Destructors { ip: 798 }; }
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
            if let Err(exit) = ctx.direct_result(798, Reg(88), value) { return exit; }
            break 'b802;
        }
    }
    match ctx.call_method_known(798, MethodSiteId(25), Reg(88), phera_aot_u0_f52::<G>) {
        Ok(799) => {}
        Ok(802) => { break 'b802; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(799, Reg(22), NameId(65)) {
        Ok(800) => {}
        Ok(801) => { break 'b801; }
        Ok(802) => { break 'b802; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(800, Reg(88)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(801, Reg(88), phera_aot_u0_f52::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 803 }; }
    if let Err(exit) = ctx.fetch_prop_at(803, (Reg(88), Reg(22)), PathId(42), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(804, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 806 }; }
    if let Err(exit) = ctx.load_const(806, Reg(88), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(807, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 809 }; }
    match ctx.new_object(809, SymbolId(33)) {
        Ok(810) => {}
        Ok(811) => { break 'b811; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(810, Reg(88)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(811, Reg(23), Reg(88)) { return exit; }
    if let Err(exit) = ctx.load_const(812, Reg(89), ConstId(42)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(813, Reg(89), value) { return exit; }
            break 'b817;
        }
    }
    match ctx.call_method_known(813, MethodSiteId(26), Reg(89), phera_aot_u0_f49::<G>) {
        Ok(814) => {}
        Ok(817) => { break 'b817; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(814, Reg(23), NameId(66)) {
        Ok(815) => {}
        Ok(816) => { break 'b816; }
        Ok(817) => { break 'b817; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(815, Reg(89)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(816, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 818 }; }
    match ctx.init_method_call(818, Reg(23), NameId(66)) {
        Ok(819) => {}
        Ok(820) => { break 'b820; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(819, SymbolId(34)) {
        Ok(820) => {}
        Ok(821) => { break 'b821; }
        Ok(822) => { break 'b822; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(820, ConstId(63)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(821, Reg(89), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(822, Reg(89)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(823, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 825 }; }
    match ctx.init_method_call(825, Reg(23), NameId(66)) {
        Ok(826) => {}
        Ok(827) => { break 'b827; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(826, SymbolId(34)) {
        Ok(827) => {}
        Ok(828) => { break 'b828; }
        Ok(829) => { break 'b829; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(827, ConstId(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(828, Reg(89), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(829, Reg(89)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(830, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 832 }; }
    if let Err(exit) = ctx.load_const(832, Reg(89), ConstId(65)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(833, Reg(89), value) { return exit; }
            break 'b837;
        }
    }
    match ctx.call_method_known(833, MethodSiteId(27), Reg(89), phera_aot_u0_f49::<G>) {
        Ok(834) => {}
        Ok(837) => { break 'b837; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(834, Reg(23), NameId(66)) {
        Ok(835) => {}
        Ok(836) => { break 'b836; }
        Ok(837) => { break 'b837; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(835, Reg(89)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(836, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 838 }; }
    if let Err(exit) = ctx.load_const(838, Reg(89), ConstId(66)) { return exit; }
    if let Err(exit) = ctx.echo(839, Reg(89)) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 841 }; }
    if ctx.load_int(Reg(89), 0i64) { return CompiledExit::Destructors { ip: 842 }; }
    if let Err(exit) = ctx.assign_reg(842, Reg(1), Reg(89)) { return exit; }
    break 'b850;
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
            if let Err(exit) = ctx.direct_result(844, Reg(90), value) { return exit; }
            break 'b848;
        }
    }
    match ctx.call_method_known(844, MethodSiteId(28), Reg(90), phera_aot_u0_f49::<G>) {
        Ok(845) => {}
        Ok(848) => { break 'b848; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(845, Reg(23), NameId(66)) {
        Ok(846) => {}
        Ok(847) => { break 'b847; }
        Ok(848) => { break 'b848; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(846, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(847, Reg(90), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(90)) { return CompiledExit::Destructors { ip: 849 }; }
    if let Err(exit) = ctx.inc_dec_local(849, IncDec::PostIncrement, Reg(91), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(850, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(844) { return exit; } state = 844; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(851, (Reg(92), Reg(23)), PathId(43), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(852, Reg(92)) { return exit; }
    }
    if ctx.clear_reg(Reg(92)) { return CompiledExit::Destructors { ip: 854 }; }
    if let Err(exit) = ctx.load_const(854, Reg(92), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(855, Reg(92)) { return exit; }
    }
    return ctx.return_at(856, None);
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
