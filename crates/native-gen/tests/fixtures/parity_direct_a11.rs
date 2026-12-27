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
    'b6: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(2), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.assign_path(2, PathId(0), Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 4 }; }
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
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set(&mut r2, value); }
    { let value = direct::copy(r0?); direct::set(&mut r3, value); }
    { direct::assign_index(&mut r2, r3.as_ref()?, r1?)?; }
    direct::clear(&mut r3);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b8: {    'b5: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        5 => break 'b5,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 2 }; }
    if let Err(exit) = ctx.assign_prop_at(2, (Reg(0), Reg(1)), PathId(1), true) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 4 }; }
    if let Err(exit) = ctx.assign_prop_at(4, (Reg(0), Reg(2)), PathId(2), true) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 6 }; }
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
    { let object = this?; let v0 = r0?; let v1 = r1?; let v2 = r2?; let w0 = ctx.direct_prop_write(f, PathId(0), object, v0)?; let w1 = ctx.direct_prop_write(f, PathId(1), object, v1)?; let w2 = ctx.direct_prop_write(f, PathId(2), object, v2)?; direct::commit_prop(object, w0); direct::commit_prop(object, w1); direct::commit_prop(object, w2);
    direct::clear(&mut r3);
    direct::clear(&mut r3);
    }
    direct::clear(&mut r3);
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
    'b10: {    'b7: {    'b6: {    'b5: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(2, &RESTARTS_U0_F33, fast_u0_f33_body::<G>); }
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
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(1)), PathId(0), false) { return exit; }
    }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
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
    { let object = r0?; let v0 = r1?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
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
    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_prop_at(0, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A11\run
pub fn phera_aot_u0_f53<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b850: {    'b847: {    'b846: {    'b844: {    'b842: {    'b841: {    'b840: {    'b839: {    'b838: {    'b834: {    'b831: {    'b830: {    'b829: {    'b828: {    'b825: {    'b823: {    'b822: {    'b821: {    'b820: {    'b818: {    'b816: {    'b815: {    'b814: {    'b813: {    'b811: {    'b810: {    'b809: {    'b808: {    'b805: {    'b804: {    'b802: {    'b799: {    'b798: {    'b796: {    'b795: {    'b794: {    'b793: {    'b790: {    'b787: {    'b785: {    'b784: {    'b782: {    'b781: {    'b780: {    'b778: {    'b775: {    'b774: {    'b772: {    'b771: {    'b770: {    'b769: {    'b766: {    'b765: {    'b763: {    'b760: {    'b759: {    'b757: {    'b756: {    'b755: {    'b754: {    'b751: {    'b750: {    'b748: {    'b745: {    'b743: {    'b742: {    'b741: {    'b740: {    'b739: {    'b736: {    'b735: {    'b733: {    'b730: {    'b729: {    'b727: {    'b724: {    'b723: {    'b721: {    'b720: {    'b719: {    'b718: {    'b716: {    'b715: {    'b713: {    'b710: {    'b709: {    'b708: {    'b707: {    'b705: {    'b702: {    'b699: {    'b697: {    'b695: {    'b694: {    'b693: {    'b692: {    'b689: {    'b687: {    'b686: {    'b684: {    'b682: {    'b679: {    'b678: {    'b677: {    'b675: {    'b672: {    'b670: {    'b669: {    'b667: {    'b664: {    'b663: {    'b660: {    'b655: {    'b653: {    'b652: {    'b650: {    'b647: {    'b646: {    'b645: {    'b641: {    'b638: {    'b637: {    'b635: {    'b634: {    'b633: {    'b627: {    'b623: {    'b622: {    'b621: {    'b619: {    'b616: {    'b613: {    'b612: {    'b611: {    'b610: {    'b605: {    'b604: {    'b602: {    'b599: {    'b598: {    'b596: {    'b595: {    'b594: {    'b593: {    'b591: {    'b589: {    'b586: {    'b585: {    'b583: {    'b580: {    'b579: {    'b576: {    'b573: {    'b569: {    'b568: {    'b567: {    'b564: {    'b563: {    'b562: {    'b559: {    'b558: {    'b557: {    'b556: {    'b554: {    'b551: {    'b550: {    'b548: {    'b545: {    'b544: {    'b542: {    'b541: {    'b540: {    'b536: {    'b535: {    'b534: {    'b533: {    'b529: {    'b526: {    'b525: {    'b523: {    'b521: {    'b519: {    'b517: {    'b516: {    'b515: {    'b511: {    'b510: {    'b509: {    'b507: {    'b506: {    'b505: {    'b503: {    'b502: {    'b501: {    'b500: {    'b497: {    'b495: {    'b492: {    'b491: {    'b489: {    'b486: {    'b485: {    'b483: {    'b480: {    'b479: {    'b477: {    'b474: {    'b473: {    'b472: {    'b467: {    'b464: {    'b463: {    'b461: {    'b458: {    'b457: {    'b455: {    'b452: {    'b451: {    'b450: {    'b449: {    'b447: {    'b444: {    'b443: {    'b442: {    'b441: {    'b439: {    'b436: {    'b433: {    'b431: {    'b429: {    'b426: {    'b425: {    'b424: {    'b419: {    'b418: {    'b417: {    'b415: {    'b414: {    'b413: {    'b412: {    'b410: {    'b409: {    'b407: {    'b404: {    'b403: {    'b402: {    'b401: {    'b399: {    'b396: {    'b393: {    'b391: {    'b389: {    'b388: {    'b387: {    'b386: {    'b383: {    'b380: {    'b379: {    'b377: {    'b375: {    'b372: {    'b371: {    'b369: {    'b367: {    'b366: {    'b365: {    'b364: {    'b361: {    'b359: {    'b358: {    'b357: {    'b355: {    'b354: {    'b353: {    'b352: {    'b349: {    'b346: {    'b345: {    'b343: {    'b341: {    'b338: {    'b337: {    'b335: {    'b332: {    'b331: {    'b329: {    'b326: {    'b325: {    'b323: {    'b321: {    'b320: {    'b319: {    'b318: {    'b316: {    'b315: {    'b314: {    'b313: {    'b311: {    'b307: {    'b306: {    'b305: {    'b304: {    'b300: {    'b299: {    'b298: {    'b297: {    'b293: {    'b292: {    'b291: {    'b290: {    'b288: {    'b285: {    'b284: {    'b283: {    'b282: {    'b280: {    'b277: {    'b274: {    'b272: {    'b270: {    'b267: {    'b266: {    'b265: {    'b254: {    'b251: {    'b250: {    'b247: {    'b244: {    'b241: {    'b233: {    'b232: {    'b228: {    'b225: {    'b224: {    'b221: {    'b218: {    'b217: {    'b214: {    'b211: {    'b210: {    'b207: {    'b202: {    'b199: {    'b198: {    'b197: {    'b193: {    'b190: {    'b189: {    'b188: {    'b184: {    'b181: {    'b180: {    'b179: {    'b175: {    'b173: {    'b170: {    'b169: {    'b168: {    'b164: {    'b161: {    'b160: {    'b159: {    'b155: {    'b152: {    'b151: {    'b150: {    'b146: {    'b143: {    'b142: {    'b141: {    'b137: {    'b134: {    'b133: {    'b132: {    'b129: {    'b126: {    'b125: {    'b123: {    'b120: {    'b119: {    'b116: {    'b115: {    'b114: {    'b112: {    'b109: {    'b106: {    'b104: {    'b102: {    'b98: {    'b95: {    'b94: {    'b93: {    'b92: {    'b90: {    'b88: {    'b87: {    'b83: {    'b81: {    'b80: {    'b77: {    'b76: {    'b72: {    'b70: {    'b68: {    'b65: {    'b64: {    'b60: {    'b57: {    'b56: {    'b53: {    'b50: {    'b49: {    'b47: {    'b44: {    'b43: {    'b40: {    'b37: {    'b36: {    'b33: {    'b30: {    'b29: {    'b25: {    'b22: {    'b21: {    'b17: {    'b14: {    'b13: {    'b9: {    'b6: {    'b5: {    'b4: {    'b0: {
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
        106 => break 'b106,
        109 => break 'b109,
        112 => break 'b112,
        114 => break 'b114,
        115 => break 'b115,
        116 => break 'b116,
        119 => break 'b119,
        120 => break 'b120,
        123 => break 'b123,
        125 => break 'b125,
        126 => break 'b126,
        129 => break 'b129,
        132 => break 'b132,
        133 => break 'b133,
        134 => break 'b134,
        137 => break 'b137,
        141 => break 'b141,
        142 => break 'b142,
        143 => break 'b143,
        146 => break 'b146,
        150 => break 'b150,
        151 => break 'b151,
        152 => break 'b152,
        155 => break 'b155,
        159 => break 'b159,
        160 => break 'b160,
        161 => break 'b161,
        164 => break 'b164,
        168 => break 'b168,
        169 => break 'b169,
        170 => break 'b170,
        173 => break 'b173,
        175 => break 'b175,
        179 => break 'b179,
        180 => break 'b180,
        181 => break 'b181,
        184 => break 'b184,
        188 => break 'b188,
        189 => break 'b189,
        190 => break 'b190,
        193 => break 'b193,
        197 => break 'b197,
        198 => break 'b198,
        199 => break 'b199,
        202 => break 'b202,
        207 => break 'b207,
        210 => break 'b210,
        211 => break 'b211,
        214 => break 'b214,
        217 => break 'b217,
        218 => break 'b218,
        221 => break 'b221,
        224 => break 'b224,
        225 => break 'b225,
        228 => break 'b228,
        232 => break 'b232,
        233 => break 'b233,
        241 => break 'b241,
        244 => break 'b244,
        247 => break 'b247,
        250 => break 'b250,
        251 => break 'b251,
        254 => break 'b254,
        265 => break 'b265,
        266 => break 'b266,
        267 => break 'b267,
        270 => break 'b270,
        272 => break 'b272,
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
        297 => break 'b297,
        298 => break 'b298,
        299 => break 'b299,
        300 => break 'b300,
        304 => break 'b304,
        305 => break 'b305,
        306 => break 'b306,
        307 => break 'b307,
        311 => break 'b311,
        313 => break 'b313,
        314 => break 'b314,
        315 => break 'b315,
        316 => break 'b316,
        318 => break 'b318,
        319 => break 'b319,
        320 => break 'b320,
        321 => break 'b321,
        323 => break 'b323,
        325 => break 'b325,
        326 => break 'b326,
        329 => break 'b329,
        331 => break 'b331,
        332 => break 'b332,
        335 => break 'b335,
        337 => break 'b337,
        338 => break 'b338,
        341 => break 'b341,
        343 => break 'b343,
        345 => break 'b345,
        346 => break 'b346,
        349 => break 'b349,
        352 => break 'b352,
        353 => break 'b353,
        354 => break 'b354,
        355 => break 'b355,
        357 => break 'b357,
        358 => break 'b358,
        359 => break 'b359,
        361 => break 'b361,
        364 => break 'b364,
        365 => break 'b365,
        366 => break 'b366,
        367 => break 'b367,
        369 => break 'b369,
        371 => break 'b371,
        372 => break 'b372,
        375 => break 'b375,
        377 => break 'b377,
        379 => break 'b379,
        380 => break 'b380,
        383 => break 'b383,
        386 => break 'b386,
        387 => break 'b387,
        388 => break 'b388,
        389 => break 'b389,
        391 => break 'b391,
        393 => break 'b393,
        396 => break 'b396,
        399 => break 'b399,
        401 => break 'b401,
        402 => break 'b402,
        403 => break 'b403,
        404 => break 'b404,
        407 => break 'b407,
        409 => break 'b409,
        410 => break 'b410,
        412 => break 'b412,
        413 => break 'b413,
        414 => break 'b414,
        415 => break 'b415,
        417 => break 'b417,
        418 => break 'b418,
        419 => break 'b419,
        424 => break 'b424,
        425 => break 'b425,
        426 => break 'b426,
        429 => break 'b429,
        431 => break 'b431,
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
        511 => break 'b511,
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
        536 => break 'b536,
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
        655 => break 'b655,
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
        699 => break 'b699,
        702 => break 'b702,
        705 => break 'b705,
        707 => break 'b707,
        708 => break 'b708,
        709 => break 'b709,
        710 => break 'b710,
        713 => break 'b713,
        715 => break 'b715,
        716 => break 'b716,
        718 => break 'b718,
        719 => break 'b719,
        720 => break 'b720,
        721 => break 'b721,
        723 => break 'b723,
        724 => break 'b724,
        727 => break 'b727,
        729 => break 'b729,
        730 => break 'b730,
        733 => break 'b733,
        735 => break 'b735,
        736 => break 'b736,
        739 => break 'b739,
        740 => break 'b740,
        741 => break 'b741,
        742 => break 'b742,
        743 => break 'b743,
        745 => break 'b745,
        748 => break 'b748,
        750 => break 'b750,
        751 => break 'b751,
        754 => break 'b754,
        755 => break 'b755,
        756 => break 'b756,
        757 => break 'b757,
        759 => break 'b759,
        760 => break 'b760,
        763 => break 'b763,
        765 => break 'b765,
        766 => break 'b766,
        769 => break 'b769,
        770 => break 'b770,
        771 => break 'b771,
        772 => break 'b772,
        774 => break 'b774,
        775 => break 'b775,
        778 => break 'b778,
        780 => break 'b780,
        781 => break 'b781,
        782 => break 'b782,
        784 => break 'b784,
        785 => break 'b785,
        787 => break 'b787,
        790 => break 'b790,
        793 => break 'b793,
        794 => break 'b794,
        795 => break 'b795,
        796 => break 'b796,
        798 => break 'b798,
        799 => break 'b799,
        802 => break 'b802,
        804 => break 'b804,
        805 => break 'b805,
        808 => break 'b808,
        809 => break 'b809,
        810 => break 'b810,
        811 => break 'b811,
        813 => break 'b813,
        814 => break 'b814,
        815 => break 'b815,
        816 => break 'b816,
        818 => break 'b818,
        820 => break 'b820,
        821 => break 'b821,
        822 => break 'b822,
        823 => break 'b823,
        825 => break 'b825,
        828 => break 'b828,
        829 => break 'b829,
        830 => break 'b830,
        831 => break 'b831,
        834 => break 'b834,
        838 => break 'b838,
        839 => break 'b839,
        840 => break 'b840,
        841 => break 'b841,
        842 => break 'b842,
        844 => break 'b844,
        846 => break 'b846,
        847 => break 'b847,
        850 => break 'b850,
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
    if let Err(exit) = ctx.move_reg(10, Reg(90), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(91), ConstId(25)) { return exit; }
    'c12: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 2, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(12, Reg(26), value) { return exit; }
            break 'c12;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(12, FunctionId(2), (Reg(90), 2), (false, Reg(26)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(13, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.load_const(15, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(16, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 18 }; }
    if let Err(exit) = ctx.move_reg(18, Reg(90), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(19, Reg(91), ConstId(26)) { return exit; }
    'c20: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 2, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(20, Reg(26), value) { return exit; }
            break 'c20;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(20, FunctionId(2), (Reg(90), 2), (false, Reg(26)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(21, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 23 }; }
    if let Err(exit) = ctx.load_const(23, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(24, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.move_reg(26, Reg(90), Reg(0)) { return exit; }
    if ctx.load_int(Reg(91), 7i64) { return CompiledExit::Destructors { ip: 28 }; }
    'c28: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 2, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(28, Reg(26), value) { return exit; }
            break 'c28;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(28, FunctionId(3), (Reg(90), 2), (false, Reg(26)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(29, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 31 }; }
    if let Err(exit) = ctx.load_const(31, Reg(26), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(32, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 34 }; }
    if ctx.load_int(Reg(90), 3i64) { return CompiledExit::Destructors { ip: 35 }; }
    'c35: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            if let Err(exit) = ctx.direct_result(35, Reg(26), value) { return exit; }
            break 'c35;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(35, FunctionId(4), (Reg(90), 1), (false, Reg(26)), phera_aot_u0_f5::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(36, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 38 }; }
    if let Err(exit) = ctx.load_const(38, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(39, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 41 }; }
    if let Err(exit) = ctx.load_const(41, Reg(90), ConstId(27)) { return exit; }
    'c42: {
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(4), 1, phera_aot_u0_f5::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            if let Err(exit) = ctx.direct_result(42, Reg(26), value) { return exit; }
            break 'c42;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(42, FunctionId(4), (Reg(90), 1), (false, Reg(26)), phera_aot_u0_f5::<G>) { return exit; }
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
    if let Err(exit) = ctx.call_direct_compiled(48, FunctionId(6), (Reg(90), 0), (false, Reg(26)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(49, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 51 }; }
    if let Err(exit) = ctx.load_const(51, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(52, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 54 }; }
    if let Err(exit) = ctx.load_const(54, Reg(90), ConstId(28)) { return exit; }
    'c55: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 1, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            if let Err(exit) = ctx.direct_result(55, Reg(26), value) { return exit; }
            break 'c55;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(55, FunctionId(6), (Reg(90), 1), (false, Reg(26)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(56, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 58 }; }
    if let Err(exit) = ctx.load_const(58, Reg(26), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(59, Reg(26)) { return exit; }
    }
    if ctx.clear_reg(Reg(26)) { return CompiledExit::Destructors { ip: 61 }; }
    if let Err(exit) = ctx.load_const(61, Reg(90), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.load_const(62, Reg(91), ConstId(6)) { return exit; }
    'c63: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(63, Reg(26), value) { return exit; }
            break 'c63;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(63, FunctionId(7), (Reg(90), 2), (false, Reg(26)), phera_aot_u0_f8::<G>) { return exit; }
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
    if let Err(exit) = ctx.call_prepared(92, Reg(90)) { return exit; }
    }
    'c93: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            if let Err(exit) = ctx.direct_result(93, Reg(29), value) { return exit; }
            break 'c93;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(93, FunctionId(5), (Reg(90), 1), (false, Reg(29)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(94, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 96 }; }
    if let Err(exit) = ctx.load_const(96, Reg(29), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(97, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 99 }; }
    if let Err(exit) = ctx.load_const(99, Reg(90), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.load_const(100, Reg(91), ConstId(5)) { return exit; }
    'c101: {
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(7), 2, phera_aot_u0_f8::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(101, Reg(30), value) { return exit; }
            break 'c101;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(101, FunctionId(7), (Reg(90), 2), (false, Reg(30)), phera_aot_u0_f8::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(30)) { return CompiledExit::Destructors { ip: 103 }; }
    break 'b126;
    }
    match ctx.instance_of_branch(104, (Reg(29), SymbolId(13)), Target(106), true) {
        Ok(105) => {}
        Ok(106) => { break 'b106; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b125;
    }
    if let Err(exit) = ctx.assign_take(106, Reg(3), Reg(29)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(107, BuiltinUnary::GetClass, Reg(31), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(108, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 110 }; }
    if let Err(exit) = ctx.load_const(110, Reg(31), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(111, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 113 }; }
    match ctx.call_method_at(113, MethodSiteId(0), Reg(90)) {
        Ok(114) => {}
        Ok(116) => { break 'b116; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(114, Reg(3), NameId(47)) {
        Ok(115) => {}
        Ok(116) => { break 'b116; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(115, Reg(90)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(116, Reg(91), ConstId(32)) { return exit; }
    if ctx.load_bool(Reg(92), true) { return CompiledExit::Destructors { ip: 118 }; }
    if let Err(exit) = ctx.call_native_direct(118, SymbolId(14), (Reg(90), 3), Reg(31), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(119, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 121 }; }
    if let Err(exit) = ctx.load_const(121, Reg(31), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(122, Reg(31)) { return exit; }
    }
    if ctx.clear_reg(Reg(31)) { return CompiledExit::Destructors { ip: 124 }; }
    break 'b126;
    }
    return ctx.interpret_at(125);
    }
    if ctx.load_int(Reg(31), 0i64) { return CompiledExit::Destructors { ip: 127 }; }
    if let Err(exit) = ctx.assign_reg(127, Reg(1), Reg(31)) { return exit; }
    break 'b175;
    }
    if let Err(exit) = ctx.load_const(129, Reg(93), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.move_reg(130, Reg(94), Reg(1)) { return exit; }
    'c131: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(131, Reg(90), value) { return exit; }
            break 'c131;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(131, FunctionId(8), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(132, SymbolId(15), (Reg(90), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(133, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 135 }; }
    if let Err(exit) = ctx.load_const(135, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(136, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 138 }; }
    if ctx.load_int(Reg(93), 5i64) { return CompiledExit::Destructors { ip: 139 }; }
    if let Err(exit) = ctx.load_const(139, Reg(94), ConstId(34)) { return exit; }
    'c140: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(140, Reg(90), value) { return exit; }
            break 'c140;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(140, FunctionId(8), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(141, SymbolId(15), (Reg(90), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(142, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 144 }; }
    if let Err(exit) = ctx.load_const(144, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(145, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 147 }; }
    if let Err(exit) = ctx.load_const(147, Reg(93), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.load_const(148, Reg(94), ConstId(34)) { return exit; }
    'c149: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(149, Reg(90), value) { return exit; }
            break 'c149;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(149, FunctionId(8), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(150, SymbolId(15), (Reg(90), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(151, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 153 }; }
    if let Err(exit) = ctx.load_const(153, Reg(32), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(154, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 156 }; }
    if let Err(exit) = ctx.load_const(156, Reg(93), ConstId(33)) { return exit; }
    if let Err(exit) = ctx.move_reg(157, Reg(94), Reg(1)) { return exit; }
    'c158: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 2, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(158, Reg(90), value) { return exit; }
            break 'c158;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(158, FunctionId(9), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(159, SymbolId(15), (Reg(90), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(160, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 162 }; }
    if let Err(exit) = ctx.load_const(162, Reg(32), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(163, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 165 }; }
    if ctx.load_int(Reg(93), 3i64) { return CompiledExit::Destructors { ip: 166 }; }
    if let Err(exit) = ctx.load_const(166, Reg(94), ConstId(34)) { return exit; }
    'c167: {
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 2, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(167, Reg(90), value) { return exit; }
            break 'c167;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(167, FunctionId(9), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f10::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(168, SymbolId(15), (Reg(90), 1), Reg(32), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(169, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 171 }; }
    if let Err(exit) = ctx.load_const(171, Reg(32), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(172, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 174 }; }
    if let Err(exit) = ctx.inc_dec_local(174, IncDec::PostIncrement, Reg(33), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(175, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(129) { return exit; } state = 129; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.load_bool(Reg(93), true) { return CompiledExit::Destructors { ip: 177 }; }
    if let Err(exit) = ctx.load_const(177, Reg(94), ConstId(36)) { return exit; }
    'c178: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(178, Reg(90), value) { return exit; }
            break 'c178;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(178, FunctionId(8), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(179, SymbolId(15), (Reg(90), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(180, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 182 }; }
    if let Err(exit) = ctx.load_const(182, Reg(34), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(183, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 185 }; }
    if ctx.load_null(Reg(93)) { return CompiledExit::Destructors { ip: 186 }; }
    if let Err(exit) = ctx.load_const(186, Reg(94), ConstId(37)) { return exit; }
    'c187: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(187, Reg(90), value) { return exit; }
            break 'c187;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(187, FunctionId(8), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(188, SymbolId(15), (Reg(90), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(189, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 191 }; }
    if let Err(exit) = ctx.load_const(191, Reg(34), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(192, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 194 }; }
    if let Err(exit) = ctx.load_const(194, Reg(93), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.load_const(195, Reg(94), ConstId(39)) { return exit; }
    'c196: {
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 2, phera_aot_u0_f9::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(196, Reg(90), value) { return exit; }
            break 'c196;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(196, FunctionId(8), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(197, SymbolId(15), (Reg(90), 1), Reg(34), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(198, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 200 }; }
    if let Err(exit) = ctx.load_const(200, Reg(34), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(201, Reg(34)) { return exit; }
    }
    if ctx.clear_reg(Reg(34)) { return CompiledExit::Destructors { ip: 203 }; }
    if let Err(exit) = ctx.assign_const(203, Reg(4), ConstId(40)) { return exit; }
    if let Err(exit) = ctx.move_reg(204, Reg(90), Reg(4)) { return exit; }
    if ctx.load_int(Reg(91), 3i64) { return CompiledExit::Destructors { ip: 206 }; }
    'c206: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(206, Reg(35), value) { return exit; }
            break 'c206;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(206, FunctionId(10), (Reg(90), 2), (false, Reg(35)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_take(207, Reg(5), Reg(35)) { return exit; }
    if let Err(exit) = ctx.move_reg(208, Reg(90), Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(209, SymbolId(15), (Reg(90), 1), Reg(36), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(210, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 212 }; }
    if let Err(exit) = ctx.load_const(212, Reg(36), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(213, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 215 }; }
    if let Err(exit) = ctx.move_reg(215, Reg(90), Reg(5)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(216, SymbolId(15), (Reg(90), 1), Reg(36), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(217, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 219 }; }
    if let Err(exit) = ctx.load_const(219, Reg(36), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(220, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 222 }; }
    if let Err(exit) = ctx.load_const(222, Reg(90), ConstId(40)) { return exit; }
    'c223: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            if let Err(exit) = ctx.direct_result(223, Reg(36), value) { return exit; }
            break 'c223;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(223, FunctionId(11), (Reg(90), 1), (false, Reg(36)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(224, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 226 }; }
    if let Err(exit) = ctx.load_const(226, Reg(36), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(227, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 229 }; }
    if let Err(exit) = ctx.assign_const(229, Reg(6), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.new_array(230, Reg(37), 2) { return exit; }
    if let Err(exit) = ctx.make_reference(231, Reg(38), PathId(3)) { return exit; }
    }
    return ctx.interpret_at(232);
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 234 }; }
    if let Err(exit) = ctx.load_const(234, Reg(38), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.array_push(235, Reg(37), Reg(38)) { return exit; }
    if let Err(exit) = ctx.assign_take(236, Reg(7), Reg(37)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 238 }; }
    if let Err(exit) = ctx.move_reg(238, Reg(90), Reg(7)) { return exit; }
    if ctx.load_int(Reg(91), 0i64) { return CompiledExit::Destructors { ip: 240 }; }
    'c240: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 2, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(240, Reg(39), value) { return exit; }
            break 'c240;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(240, FunctionId(12), (Reg(90), 2), (false, Reg(39)), phera_aot_u0_f13::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_take(241, Reg(8), Reg(39)) { return exit; }
    if let Err(exit) = ctx.move_reg(242, Reg(40), Reg(6)) { return exit; }
    if let Err(exit) = ctx.echo(243, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 245 }; }
    if let Err(exit) = ctx.load_const(245, Reg(40), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(246, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 248 }; }
    if let Err(exit) = ctx.move_reg(248, Reg(90), Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(249, SymbolId(15), (Reg(90), 1), Reg(40), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(250, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 252 }; }
    if let Err(exit) = ctx.load_const(252, Reg(40), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(253, Reg(40)) { return exit; }
    }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 255 }; }
    if let Err(exit) = ctx.new_array(255, Reg(40), 65535) { return exit; }
    if let Err(exit) = ctx.fetch_constant(256, Reg(41), SymbolId(21)) { return exit; }
    if let Err(exit) = ctx.load_const(257, Reg(42), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.array_set(258, Reg(40), Reg(41), Reg(42)) { return exit; }
    if ctx.clear_reg(Reg(41)) { return CompiledExit::Destructors { ip: 260 }; }
    if let Err(exit) = ctx.assign_take(260, Reg(9), Reg(40)) { return exit; }
    if ctx.clear_reg(Reg(42)) { return CompiledExit::Destructors { ip: 262 }; }
    if let Err(exit) = ctx.move_reg(262, Reg(93), Reg(9)) { return exit; }
    if let Err(exit) = ctx.load_const(263, Reg(94), ConstId(44)) { return exit; }
    'c264: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(93)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(94)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(93));
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result(264, Reg(90), value) { return exit; }
            break 'c264;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(264, FunctionId(10), (Reg(93), 2), (false, Reg(90)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(265, SymbolId(15), (Reg(90), 1), Reg(44), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(266, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 268 }; }
    if let Err(exit) = ctx.load_const(268, Reg(44), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(269, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 271 }; }
    break 'b291;
    }
    match ctx.instance_of_branch(272, (Reg(43), SymbolId(22)), Target(274), true) {
        Ok(273) => {}
        Ok(274) => { break 'b274; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b290;
    }
    if let Err(exit) = ctx.assign_take(274, Reg(3), Reg(43)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(275, BuiltinUnary::GetClass, Reg(44), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(276, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 278 }; }
    if let Err(exit) = ctx.load_const(278, Reg(44), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(279, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 281 }; }
    match ctx.call_method_at(281, MethodSiteId(1), Reg(44)) {
        Ok(282) => {}
        Ok(284) => { break 'b284; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(282, Reg(3), NameId(47)) {
        Ok(283) => {}
        Ok(284) => { break 'b284; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(283, Reg(44)) { return exit; }
    }
    if let Err(exit) = ctx.echo(284, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 286 }; }
    if let Err(exit) = ctx.load_const(286, Reg(44), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(287, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 289 }; }
    break 'b291;
    }
    return ctx.interpret_at(290);
    }
    match ctx.new_object(291, SymbolId(12)) {
        Ok(292) => {}
        Ok(293) => { break 'b293; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(292, Reg(44)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(293, Reg(10), Reg(44)) { return exit; }
    if ctx.load_int(Reg(45), 0i64) { return CompiledExit::Destructors { ip: 295 }; }
    if let Err(exit) = ctx.assign_reg(295, Reg(1), Reg(45)) { return exit; }
    break 'b323;
    }
    match ctx.init_method_call(297, Reg(10), NameId(48)) {
        Ok(298) => {}
        Ok(299) => { break 'b299; }
        Ok(300) => { break 'b300; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(298, Reg(46), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(299, Reg(47), ConstId(45)) { return exit; }
    }
    if let Err(exit) = ctx.concat(300, Reg(46), Reg(46), Reg(47)) { return exit; }
    if let Err(exit) = ctx.concat(301, Reg(46), Reg(46), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(302, Reg(46)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(303, Reg(46), phera_aot_u0_f19::<G>) { return exit; }
    }
    match ctx.init_method_call(304, Reg(46), NameId(49)) {
        Ok(305) => {}
        Ok(306) => { break 'b306; }
        Ok(307) => { break 'b307; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(305, Reg(47), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(306, Reg(48), ConstId(46)) { return exit; }
    }
    if let Err(exit) = ctx.concat(307, Reg(47), Reg(47), Reg(48)) { return exit; }
    if let Err(exit) = ctx.concat(308, Reg(47), Reg(47), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(309, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(310, Reg(47), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 312 }; }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(47)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f23::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f23::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(47));
            if let Err(exit) = ctx.direct_result(312, Reg(48), value) { return exit; }
            break 'b316;
        }
    }
    match ctx.call_method_known(312, MethodSiteId(2), Reg(48), phera_aot_u0_f23::<G>) {
        Ok(313) => {}
        Ok(316) => { break 'b316; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(313, Reg(47), NameId(16)) {
        Ok(314) => {}
        Ok(315) => { break 'b315; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 315 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(315, Reg(48), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 317 }; }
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
            if let Err(exit) = ctx.direct_result(317, Reg(46), value) { return exit; }
            break 'b321;
        }
    }
    match ctx.call_method_known(317, MethodSiteId(3), Reg(46), phera_aot_u0_f20::<G>) {
        Ok(318) => {}
        Ok(321) => { break 'b321; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(318, Reg(10), NameId(50)) {
        Ok(319) => {}
        Ok(320) => { break 'b320; }
        Ok(321) => { break 'b321; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(319, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(320, Reg(46), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 322 }; }
    if let Err(exit) = ctx.inc_dec_local(322, IncDec::PostIncrement, Reg(49), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(323, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(297) { return exit; } state = 297; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(324, (Reg(50), Reg(10)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(325, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 327 }; }
    if let Err(exit) = ctx.load_const(327, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(328, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 330 }; }
    if let Err(exit) = ctx.fetch_prop_at(330, (Reg(50), Reg(10)), PathId(5), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(331, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 333 }; }
    if let Err(exit) = ctx.load_const(333, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(334, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 336 }; }
    if let Err(exit) = ctx.fetch_prop_at(336, (Reg(50), Reg(10)), PathId(6), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(337, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 339 }; }
    if let Err(exit) = ctx.load_const(339, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(340, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 342 }; }
    if let Err(exit) = ctx.fetch_prop_at(342, (Reg(90), Reg(10)), PathId(7), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(91), true) { return CompiledExit::Destructors { ip: 344 }; }
    if let Err(exit) = ctx.call_native_direct(344, SymbolId(23), (Reg(90), 2), Reg(50), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(345, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 347 }; }
    if let Err(exit) = ctx.load_const(347, Reg(50), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(348, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 350 }; }
    if let Err(exit) = ctx.load_const(350, Reg(50), ConstId(47)) { return exit; }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 1, phera_aot_u0_f20::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(50)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f20::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(351, Reg(50), value) { return exit; }
            break 'b355;
        }
    }
    match ctx.call_method_known(351, MethodSiteId(4), Reg(50), phera_aot_u0_f20::<G>) {
        Ok(352) => {}
        Ok(355) => { break 'b355; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(352, Reg(10), NameId(50)) {
        Ok(353) => {}
        Ok(354) => { break 'b354; }
        Ok(355) => { break 'b355; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(353, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(354, Reg(50), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 356 }; }
    match ctx.init_method_call(356, Reg(10), NameId(51)) {
        Ok(357) => {}
        Ok(358) => { break 'b358; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(357, SymbolId(12)) {
        Ok(358) => {}
        Ok(359) => { break 'b359; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(358, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(359, Reg(50)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(360, Reg(50), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 362 }; }
    if ctx.load_null(Reg(50)) { return CompiledExit::Destructors { ip: 363 }; }
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 1, phera_aot_u0_f21::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(50)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f21::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(363, Reg(50), value) { return exit; }
            break 'b367;
        }
    }
    match ctx.call_method_known(363, MethodSiteId(5), Reg(50), phera_aot_u0_f21::<G>) {
        Ok(364) => {}
        Ok(367) => { break 'b367; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(364, Reg(10), NameId(51)) {
        Ok(365) => {}
        Ok(366) => { break 'b366; }
        Ok(367) => { break 'b367; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(365, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(366, Reg(50), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 368 }; }
    if let Err(exit) = ctx.fetch_prop_at(368, (Reg(90), Reg(10)), PathId(8), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(91), true) { return CompiledExit::Destructors { ip: 370 }; }
    if let Err(exit) = ctx.call_native_direct(370, SymbolId(23), (Reg(90), 2), Reg(50), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(371, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 373 }; }
    if let Err(exit) = ctx.load_const(373, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(374, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 376 }; }
    if let Err(exit) = ctx.fetch_prop_at(376, (Reg(90), Reg(10)), PathId(9), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(91), true) { return CompiledExit::Destructors { ip: 378 }; }
    if let Err(exit) = ctx.call_native_direct(378, SymbolId(23), (Reg(90), 2), Reg(50), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(379, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 381 }; }
    if let Err(exit) = ctx.load_const(381, Reg(50), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(382, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 384 }; }
    if let Err(exit) = ctx.load_const(384, Reg(51), ConstId(5)) { return exit; }
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), &receiver, 1, phera_aot_u0_f22::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f22::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(385, Reg(51), value) { return exit; }
            break 'b389;
        }
    }
    match ctx.call_method_known(385, MethodSiteId(6), Reg(51), phera_aot_u0_f22::<G>) {
        Ok(386) => {}
        Ok(389) => { break 'b389; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(386, Reg(10), NameId(49)) {
        Ok(387) => {}
        Ok(388) => { break 'b388; }
        Ok(389) => { break 'b389; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(387, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(388, Reg(51), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 390 }; }
    break 'b410;
    }
    match ctx.instance_of_branch(391, (Reg(50), SymbolId(13)), Target(393), true) {
        Ok(392) => {}
        Ok(393) => { break 'b393; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b409;
    }
    if let Err(exit) = ctx.assign_take(393, Reg(3), Reg(50)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(394, BuiltinUnary::GetClass, Reg(51), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(395, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 397 }; }
    if let Err(exit) = ctx.load_const(397, Reg(51), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(398, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 400 }; }
    match ctx.call_method_at(400, MethodSiteId(7), Reg(51)) {
        Ok(401) => {}
        Ok(403) => { break 'b403; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(401, Reg(3), NameId(47)) {
        Ok(402) => {}
        Ok(403) => { break 'b403; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(402, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(403, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 405 }; }
    if let Err(exit) = ctx.load_const(405, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(406, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 408 }; }
    break 'b410;
    }
    return ctx.interpret_at(409);
    }
    if ctx.load_int(Reg(51), 42i64) { return CompiledExit::Destructors { ip: 411 }; }
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), &receiver, 1, phera_aot_u0_f22::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f22::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(411, Reg(51), value) { return exit; }
            break 'b415;
        }
    }
    match ctx.call_method_known(411, MethodSiteId(8), Reg(51), phera_aot_u0_f22::<G>) {
        Ok(412) => {}
        Ok(415) => { break 'b415; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(412, Reg(10), NameId(49)) {
        Ok(413) => {}
        Ok(414) => { break 'b414; }
        Ok(415) => { break 'b415; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(413, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(414, Reg(51), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 416 }; }
    match ctx.init_call(416, SymbolId(24)) {
        Ok(417) => {}
        Ok(418) => { break 'b418; }
        Ok(419) => { break 'b419; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(417, PathId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(418, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 420 }; }
    if let Err(exit) = ctx.load_const(420, Reg(52), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.load_const(421, Reg(95), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.load_const(422, Reg(96), ConstId(50)) { return exit; }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), &receiver, 3, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(52)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(95)) else { direct::discard(receiver); break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(96)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(423, Reg(52), value) { return exit; }
            break 'b429;
        }
    }
    match ctx.call_method_known(423, MethodSiteId(9), Reg(52), phera_aot_u0_f24::<G>) {
        Ok(424) => {}
        Ok(429) => { break 'b429; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(424, Reg(10), NameId(52)) {
        Ok(425) => {}
        Ok(426) => { break 'b426; }
        Ok(429) => { break 'b429; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(425, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(426, Reg(95)) { return exit; }
    if let Err(exit) = ctx.send_value(427, Reg(96)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(428, Reg(52), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 430 }; }
    break 'b450;
    }
    match ctx.instance_of_branch(431, (Reg(51), SymbolId(13)), Target(433), true) {
        Ok(432) => {}
        Ok(433) => { break 'b433; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b449;
    }
    if let Err(exit) = ctx.assign_take(433, Reg(3), Reg(51)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(434, BuiltinUnary::GetClass, Reg(52), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(435, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 437 }; }
    if let Err(exit) = ctx.load_const(437, Reg(52), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(438, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 440 }; }
    match ctx.call_method_at(440, MethodSiteId(10), Reg(52)) {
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
    if let Err(exit) = ctx.call_prepared(442, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.echo(443, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 445 }; }
    if let Err(exit) = ctx.load_const(445, Reg(52), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(446, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 448 }; }
    break 'b450;
    }
    return ctx.interpret_at(449);
    }
    if let Err(exit) = ctx.fetch_prop_at(450, (Reg(52), Reg(10)), PathId(11), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(451, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 453 }; }
    if let Err(exit) = ctx.load_const(453, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(454, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 456 }; }
    if let Err(exit) = ctx.fetch_prop_at(456, (Reg(52), Reg(10)), PathId(12), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(457, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 459 }; }
    if let Err(exit) = ctx.load_const(459, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(460, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 462 }; }
    if let Err(exit) = ctx.fetch_prop_at(462, (Reg(52), Reg(10)), PathId(13), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(463, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 465 }; }
    if let Err(exit) = ctx.load_const(465, Reg(52), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(466, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 468 }; }
    if let Err(exit) = ctx.load_const(468, Reg(52), ConstId(48)) { return exit; }
    if ctx.load_int(Reg(97), 7i64) { return CompiledExit::Destructors { ip: 470 }; }
    if let Err(exit) = ctx.load_const(470, Reg(98), ConstId(51)) { return exit; }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(11), &receiver, 3, phera_aot_u0_f24::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(52)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(97)) else { direct::discard(receiver); break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(98)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f24::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(471, Reg(52), value) { return exit; }
            break 'b477;
        }
    }
    match ctx.call_method_known(471, MethodSiteId(11), Reg(52), phera_aot_u0_f24::<G>) {
        Ok(472) => {}
        Ok(477) => { break 'b477; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(472, Reg(10), NameId(52)) {
        Ok(473) => {}
        Ok(474) => { break 'b474; }
        Ok(477) => { break 'b477; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(473, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(474, Reg(97)) { return exit; }
    if let Err(exit) = ctx.send_value(475, Reg(98)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(476, Reg(52), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 478 }; }
    if let Err(exit) = ctx.fetch_prop_at(478, (Reg(52), Reg(10)), PathId(14), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(479, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 481 }; }
    if let Err(exit) = ctx.load_const(481, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(482, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 484 }; }
    if let Err(exit) = ctx.fetch_prop_at(484, (Reg(52), Reg(10)), PathId(15), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(485, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 487 }; }
    if let Err(exit) = ctx.load_const(487, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(488, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 490 }; }
    if let Err(exit) = ctx.fetch_prop_at(490, (Reg(52), Reg(10)), PathId(16), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(491, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 493 }; }
    if let Err(exit) = ctx.load_const(493, Reg(52), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(494, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 496 }; }
    if let Err(exit) = ctx.fetch_prop_at(496, (Reg(11), Reg(10)), PathId(17), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_int(Reg(53), 0i64) { return CompiledExit::Destructors { ip: 498 }; }
    if let Err(exit) = ctx.assign_reg(498, Reg(1), Reg(53)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(500, Reg(54), value) { return exit; }
            break 'b503;
        }
    }
    match ctx.call_method_known(500, MethodSiteId(12), Reg(54), phera_aot_u0_f25::<G>) {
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
    if let Err(exit) = ctx.call_prepared_known(502, Reg(54), phera_aot_u0_f25::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 504 }; }
    match ctx.call_method_known(504, MethodSiteId(13), Reg(54), phera_aot_u0_f26::<G>) {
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
    if let Err(exit) = ctx.call_prepared_known(506, Reg(54), phera_aot_u0_f26::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 508 }; }
    match ctx.init_method_call(508, Reg(10), NameId(55)) {
        Ok(509) => {}
        Ok(510) => { break 'b510; }
        Ok(511) => { break 'b511; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(509, Reg(54), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(510, Reg(55), ConstId(52)) { return exit; }
    }
    if let Err(exit) = ctx.concat(511, Reg(54), Reg(54), Reg(55)) { return exit; }
    if let Err(exit) = ctx.concat(512, Reg(54), Reg(54), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(513, Reg(54)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(514, Reg(54), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(515, phera_bytecode::RegisterSet { first: Reg(54), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(516, IncDec::PostIncrement, Reg(56), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(517, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(500) { return exit; } state = 500; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(518, (Reg(57), Reg(10)), PathId(18), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(519, BinaryOp::Subtract, Reg(57), Reg(57), Reg(11)) { return exit; }
    if let Err(exit) = ctx.echo(520, Reg(57)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(521, Reg(57), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(522, Reg(57)) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 524 }; }
    if let Err(exit) = ctx.fetch_prop_at(524, (Reg(57), Reg(10)), PathId(19), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(525, Reg(57)) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 527 }; }
    if let Err(exit) = ctx.load_const(527, Reg(57), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(528, Reg(57)) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 530 }; }
    if ctx.load_int(Reg(57), 0i64) { return CompiledExit::Destructors { ip: 531 }; }
    if let Err(exit) = ctx.assign_reg(531, Reg(1), Reg(57)) { return exit; }
    break 'b542;
    }
    match ctx.init_method_call(533, Reg(10), NameId(56)) {
        Ok(534) => {}
        Ok(535) => { break 'b535; }
        Ok(536) => { break 'b536; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(534, Reg(58), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(535, Reg(59), ConstId(53)) { return exit; }
    }
    if let Err(exit) = ctx.concat(536, Reg(58), Reg(58), Reg(59)) { return exit; }
    if let Err(exit) = ctx.concat(537, Reg(58), Reg(58), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(538, Reg(58)) { return exit; }
    if let Err(exit) = ctx.call_prepared(539, Reg(58)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(540, phera_bytecode::RegisterSet { first: Reg(58), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(541, IncDec::PostIncrement, Reg(60), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(542, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(533) { return exit; } state = 533; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(543, (Reg(61), Reg(10)), PathId(20), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(544, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 546 }; }
    if let Err(exit) = ctx.load_const(546, Reg(61), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(547, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 549 }; }
    if let Err(exit) = ctx.fetch_prop_at(549, (Reg(61), Reg(10)), PathId(21), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(550, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 552 }; }
    if let Err(exit) = ctx.load_const(552, Reg(61), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(553, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 555 }; }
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
            if let Err(exit) = ctx.direct_result(556, Reg(61), value) { return exit; }
            break 'b559;
        }
    }
    match ctx.call_method_known(556, MethodSiteId(14), Reg(61), phera_aot_u0_f29::<G>) {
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
    if let Err(exit) = ctx.call_prepared_known(558, Reg(61), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(559, Reg(61)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(561, Reg(61), value) { return exit; }
            break 'b564;
        }
    }
    match ctx.call_method_known(561, MethodSiteId(15), Reg(61), phera_aot_u0_f30::<G>) {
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
    if let Err(exit) = ctx.call_prepared_known(563, Reg(61), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(564, Reg(61)) { return exit; }
    if let Err(exit) = ctx.send_path(565, PathId(23)) { return exit; }
    match ctx.call_method_at(566, MethodSiteId(16), Reg(61)) {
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
    if let Err(exit) = ctx.call_prepared(568, Reg(61)) { return exit; }
    }
    if let Err(exit) = ctx.identical(569, Reg(61), (Reg(61), Reg(10)), false) { return exit; }
    if let Err(exit) = ctx.send_value(570, Reg(61)) { return exit; }
    if let Err(exit) = ctx.send_path(571, PathId(24)) { return exit; }
    if let Err(exit) = ctx.call_prepared(572, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 574 }; }
    if let Err(exit) = ctx.move_reg(574, Reg(61), Reg(10)) { return exit; }
    if let Err(exit) = ctx.clone_object(575, Reg(62), Reg(61)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(576, Reg(12), Reg(62)) { return exit; }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 578 }; }
    if let Err(exit) = ctx.fetch_prop_at(578, (Reg(63), Reg(12)), PathId(25), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(579, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 581 }; }
    if let Err(exit) = ctx.load_const(581, Reg(63), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(582, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 584 }; }
    if let Err(exit) = ctx.fetch_prop_at(584, (Reg(63), Reg(10)), PathId(26), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(585, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 587 }; }
    if let Err(exit) = ctx.load_const(587, Reg(63), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(588, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 590 }; }
    if let Err(exit) = ctx.unset_path(590, PathId(27)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(591, Reg(63), ConstId(54)) { return exit; }
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(17), &receiver, 1, phera_aot_u0_f19::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(63)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f19::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(592, Reg(63), value) { return exit; }
            break 'b596;
        }
    }
    match ctx.call_method_known(592, MethodSiteId(17), Reg(63), phera_aot_u0_f19::<G>) {
        Ok(593) => {}
        Ok(596) => { break 'b596; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(593, Reg(10), NameId(48)) {
        Ok(594) => {}
        Ok(595) => { break 'b595; }
        Ok(596) => { break 'b596; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(594, Reg(63)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(595, Reg(63), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 597 }; }
    if let Err(exit) = ctx.fetch_prop_at(597, (Reg(63), Reg(10)), PathId(28), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(598, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 600 }; }
    if let Err(exit) = ctx.load_const(600, Reg(63), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(601, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 603 }; }
    if let Err(exit) = ctx.make_reference(603, Reg(89), PathId(29)) { return exit; }
    }
    return ctx.interpret_at(604);
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 606 }; }
    if let Err(exit) = ctx.move_reg(606, Reg(64), Reg(13)) { return exit; }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 608 }; }
    if let Err(exit) = ctx.load_const(608, Reg(64), ConstId(55)) { return exit; }
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(18), &receiver, 1, phera_aot_u0_f19::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(64)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f19::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(609, Reg(64), value) { return exit; }
            break 'b613;
        }
    }
    match ctx.call_method_known(609, MethodSiteId(18), Reg(64), phera_aot_u0_f19::<G>) {
        Ok(610) => {}
        Ok(613) => { break 'b613; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(610, Reg(10), NameId(48)) {
        Ok(611) => {}
        Ok(612) => { break 'b612; }
        Ok(613) => { break 'b613; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(611, Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(612, Reg(64), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 614 }; }
    if let Err(exit) = ctx.move_reg(614, Reg(64), Reg(13)) { return exit; }
    if let Err(exit) = ctx.echo(615, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 617 }; }
    if let Err(exit) = ctx.load_const(617, Reg(64), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(618, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 620 }; }
    if let Err(exit) = ctx.unset_path(620, PathId(31)) { return exit; }
    }
    match ctx.new_object(621, SymbolId(12)) {
        Ok(622) => {}
        Ok(623) => { break 'b623; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(622, Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(623, Reg(14), Reg(64)) { return exit; }
    if ctx.load_int(Reg(65), 0i64) { return CompiledExit::Destructors { ip: 625 }; }
    if let Err(exit) = ctx.assign_reg(625, Reg(1), Reg(65)) { return exit; }
    break 'b635;
    }
    if let Err(exit) = ctx.move_reg(627, Reg(90), Reg(14)) { return exit; }
    if let Err(exit) = ctx.load_const(628, Reg(91), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.load_const(629, Reg(67), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.concat(630, Reg(91), Reg(91), Reg(67)) { return exit; }
    if let Err(exit) = ctx.concat(631, Reg(91), Reg(91), Reg(1)) { return exit; }
    'c632: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 2, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(90)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(91)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(90));
            ctx.direct_consume(Reg(91));
            if let Err(exit) = ctx.direct_result(632, Reg(66), value) { return exit; }
            break 'c632;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(632, FunctionId(32), (Reg(90), 2), (false, Reg(66)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.clear_set(633, phera_bytecode::RegisterSet { first: Reg(66), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(634, IncDec::PostIncrement, Reg(68), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(635, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(627) { return exit; } state = 627; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(636, (Reg(69), Reg(14)), PathId(32), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(637, Reg(69)) { return exit; }
    }
    if ctx.clear_reg(Reg(69)) { return CompiledExit::Destructors { ip: 639 }; }
    if let Err(exit) = ctx.load_const(639, Reg(69), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(640, Reg(69)) { return exit; }
    }
    if ctx.clear_reg(Reg(69)) { return CompiledExit::Destructors { ip: 642 }; }
    if ctx.load_int(Reg(69), 0i64) { return CompiledExit::Destructors { ip: 643 }; }
    if let Err(exit) = ctx.assign_reg(643, Reg(1), Reg(69)) { return exit; }
    break 'b684;
    }
    match ctx.new_object(645, SymbolId(26)) {
        Ok(646) => {}
        Ok(647) => { break 'b647; }
        Ok(650) => { break 'b650; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(646, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(647, ConstId(1)) { return exit; }
    if let Err(exit) = ctx.send_const(648, ConstId(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(649, Reg(70), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(650, Reg(15), Reg(70)) { return exit; }
    match ctx.new_object(651, SymbolId(26)) {
        Ok(652) => {}
        Ok(653) => { break 'b653; }
        Ok(655) => { break 'b655; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(71), 10i64) { return CompiledExit::Destructors { ip: 653 }; }
    }
    if let Err(exit) = ctx.send_value(653, Reg(71)) { return exit; }
    if let Err(exit) = ctx.send_local(654, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.new_array(655, Reg(71), 1) { return exit; }
    if let Err(exit) = ctx.move_reg(656, Reg(72), Reg(1)) { return exit; }
    if let Err(exit) = ctx.array_push(657, Reg(71), Reg(72)) { return exit; }
    if let Err(exit) = ctx.send_take(658, Reg(71)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(659, Reg(71), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(660, Reg(16), Reg(71)) { return exit; }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 662 }; }
    if let Err(exit) = ctx.fetch_prop_at(662, (Reg(73), Reg(16)), PathId(33), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(663, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 665 }; }
    if let Err(exit) = ctx.load_const(665, Reg(73), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(666, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 668 }; }
    if let Err(exit) = ctx.fetch_prop_at(668, (Reg(73), Reg(16)), PathId(34), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(669, (Reg(74), Reg(73)), PathId(35), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 671 }; }
    if let Err(exit) = ctx.echo(671, Reg(74)) { return exit; }
    }
    if ctx.clear_reg(Reg(74)) { return CompiledExit::Destructors { ip: 673 }; }
    if let Err(exit) = ctx.load_const(673, Reg(73), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(674, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 676 }; }
    if let Err(exit) = ctx.fetch_prop_at(676, (Reg(90), Reg(16)), PathId(36), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(677, SymbolId(15), (Reg(90), 1), Reg(73), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(678, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 680 }; }
    if let Err(exit) = ctx.load_const(680, Reg(73), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(681, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 683 }; }
    if let Err(exit) = ctx.inc_dec_local(683, IncDec::PostIncrement, Reg(75), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(684, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(645) { return exit; } state = 645; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(685, SymbolId(27)) {
        Ok(686) => {}
        Ok(687) => { break 'b687; }
        Ok(689) => { break 'b689; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(76), 1i64) { return CompiledExit::Destructors { ip: 687 }; }
    }
    if let Err(exit) = ctx.send_value(687, Reg(76)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(688, Reg(76), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(689, Reg(17), Reg(76)) { return exit; }
    if ctx.load_int(Reg(78), 2i64) { return CompiledExit::Destructors { ip: 691 }; }
    if !G && !RESTARTS_U0_F37.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(17)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(19), &receiver, 1, phera_aot_u0_f37::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(78)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f37::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(691, Reg(78), value) { return exit; }
            break 'b695;
        }
    }
    match ctx.call_method_known(691, MethodSiteId(19), Reg(78), phera_aot_u0_f37::<G>) {
        Ok(692) => {}
        Ok(695) => { break 'b695; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(692, Reg(17), NameId(61)) {
        Ok(693) => {}
        Ok(694) => { break 'b694; }
        Ok(695) => { break 'b695; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(693, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(694, Reg(78), phera_aot_u0_f37::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 696 }; }
    break 'b716;
    }
    match ctx.instance_of_branch(697, (Reg(77), SymbolId(22)), Target(699), true) {
        Ok(698) => {}
        Ok(699) => { break 'b699; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b715;
    }
    if let Err(exit) = ctx.assign_take(699, Reg(3), Reg(77)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(700, BuiltinUnary::GetClass, Reg(78), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(701, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 703 }; }
    if let Err(exit) = ctx.load_const(703, Reg(78), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(704, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 706 }; }
    match ctx.call_method_at(706, MethodSiteId(20), Reg(78)) {
        Ok(707) => {}
        Ok(709) => { break 'b709; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(707, Reg(3), NameId(47)) {
        Ok(708) => {}
        Ok(709) => { break 'b709; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(708, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.echo(709, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 711 }; }
    if let Err(exit) = ctx.load_const(711, Reg(78), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(712, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 714 }; }
    break 'b716;
    }
    return ctx.interpret_at(715);
    }
    if let Err(exit) = ctx.load_const(716, Reg(78), ConstId(58)) { return exit; }
    if !G && !RESTARTS_U0_F38.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(17)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(21), &receiver, 1, phera_aot_u0_f38::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(78)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f38::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(717, Reg(78), value) { return exit; }
            break 'b721;
        }
    }
    match ctx.call_method_known(717, MethodSiteId(21), Reg(78), phera_aot_u0_f38::<G>) {
        Ok(718) => {}
        Ok(721) => { break 'b721; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(718, Reg(17), NameId(62)) {
        Ok(719) => {}
        Ok(720) => { break 'b720; }
        Ok(721) => { break 'b721; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(719, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(720, Reg(78), phera_aot_u0_f38::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 722 }; }
    if let Err(exit) = ctx.fetch_prop_at(722, (Reg(78), Reg(17)), PathId(37), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(723, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 725 }; }
    if let Err(exit) = ctx.load_const(725, Reg(78), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(726, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 728 }; }
    if let Err(exit) = ctx.fetch_prop_at(728, (Reg(78), Reg(17)), PathId(38), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(729, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 731 }; }
    if let Err(exit) = ctx.load_const(731, Reg(78), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(732, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 734 }; }
    match ctx.new_object(734, SymbolId(28)) {
        Ok(735) => {}
        Ok(736) => { break 'b736; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(735, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(736, Reg(18), Reg(78)) { return exit; }
    if let Err(exit) = ctx.load_const(737, Reg(79), ConstId(59)) { return exit; }
    match ctx.call_method_at(738, MethodSiteId(22), Reg(79)) {
        Ok(739) => {}
        Ok(742) => { break 'b742; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(739, Reg(18), NameId(63)) {
        Ok(740) => {}
        Ok(741) => { break 'b741; }
        Ok(742) => { break 'b742; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(740, Reg(79)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(741, Reg(79)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(742, (Reg(80), Reg(79)), PathId(39), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(79)) { return CompiledExit::Destructors { ip: 744 }; }
    if let Err(exit) = ctx.echo(744, Reg(80)) { return exit; }
    }
    if ctx.clear_reg(Reg(80)) { return CompiledExit::Destructors { ip: 746 }; }
    if let Err(exit) = ctx.load_const(746, Reg(79), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(747, Reg(79)) { return exit; }
    }
    if ctx.clear_reg(Reg(79)) { return CompiledExit::Destructors { ip: 749 }; }
    match ctx.new_object(749, SymbolId(29)) {
        Ok(750) => {}
        Ok(751) => { break 'b751; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(750, Reg(79)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(751, Reg(19), Reg(79)) { return exit; }
    if let Err(exit) = ctx.load_const(752, Reg(81), ConstId(60)) { return exit; }
    match ctx.call_method_at(753, MethodSiteId(23), Reg(81)) {
        Ok(754) => {}
        Ok(757) => { break 'b757; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(754, Reg(19), NameId(63)) {
        Ok(755) => {}
        Ok(756) => { break 'b756; }
        Ok(757) => { break 'b757; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(755, Reg(81)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(756, Reg(81)) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 758 }; }
    if let Err(exit) = ctx.fetch_prop_at(758, (Reg(81), Reg(19)), PathId(40), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(759, Reg(81)) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 761 }; }
    if let Err(exit) = ctx.load_const(761, Reg(81), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(762, Reg(81)) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 764 }; }
    match ctx.new_object(764, SymbolId(30)) {
        Ok(765) => {}
        Ok(766) => { break 'b766; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(765, Reg(81)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(766, Reg(20), Reg(81)) { return exit; }
    if let Err(exit) = ctx.load_const(767, Reg(82), ConstId(61)) { return exit; }
    match ctx.call_method_at(768, MethodSiteId(24), Reg(82)) {
        Ok(769) => {}
        Ok(772) => { break 'b772; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(769, Reg(20), NameId(63)) {
        Ok(770) => {}
        Ok(771) => { break 'b771; }
        Ok(772) => { break 'b772; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(770, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(771, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 773 }; }
    if let Err(exit) = ctx.fetch_prop_at(773, (Reg(82), Reg(20)), PathId(41), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(774, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 776 }; }
    if let Err(exit) = ctx.load_const(776, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(777, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 779 }; }
    match ctx.new_object(779, SymbolId(31)) {
        Ok(780) => {}
        Ok(781) => { break 'b781; }
        Ok(782) => { break 'b782; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(780, ConstId(62)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(781, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(782, Reg(21), Reg(82)) { return exit; }
    match ctx.init_method_call(783, Reg(21), NameId(64)) {
        Ok(784) => {}
        Ok(785) => { break 'b785; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(784);
    }
    if let Err(exit) = ctx.send_take(785, Reg(83)) { return exit; }
    if let Err(exit) = ctx.call_prepared(786, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(787, Reg(22), Reg(83)) { return exit; }
    if let Err(exit) = ctx.load_const(788, Reg(84), ConstId(63)) { return exit; }
    if let Err(exit) = ctx.echo(789, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 791 }; }
    if ctx.load_int(Reg(84), 5i64) { return CompiledExit::Destructors { ip: 792 }; }
    if !G && !RESTARTS_U0_F52.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(22)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(25), &receiver, 1, phera_aot_u0_f52::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(84)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f52::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(792, Reg(84), value) { return exit; }
            break 'b796;
        }
    }
    match ctx.call_method_known(792, MethodSiteId(25), Reg(84), phera_aot_u0_f52::<G>) {
        Ok(793) => {}
        Ok(796) => { break 'b796; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(793, Reg(22), NameId(65)) {
        Ok(794) => {}
        Ok(795) => { break 'b795; }
        Ok(796) => { break 'b796; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(794, Reg(84)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(795, Reg(84), phera_aot_u0_f52::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 797 }; }
    if let Err(exit) = ctx.fetch_prop_at(797, (Reg(84), Reg(22)), PathId(42), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(798, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 800 }; }
    if let Err(exit) = ctx.load_const(800, Reg(84), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(801, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 803 }; }
    match ctx.new_object(803, SymbolId(32)) {
        Ok(804) => {}
        Ok(805) => { break 'b805; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(804, Reg(84)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(805, Reg(23), Reg(84)) { return exit; }
    if let Err(exit) = ctx.load_const(806, Reg(85), ConstId(42)) { return exit; }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(26), &receiver, 1, phera_aot_u0_f49::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(85)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f49::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(807, Reg(85), value) { return exit; }
            break 'b811;
        }
    }
    match ctx.call_method_known(807, MethodSiteId(26), Reg(85), phera_aot_u0_f49::<G>) {
        Ok(808) => {}
        Ok(811) => { break 'b811; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(808, Reg(23), NameId(66)) {
        Ok(809) => {}
        Ok(810) => { break 'b810; }
        Ok(811) => { break 'b811; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(809, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(810, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 812 }; }
    match ctx.init_method_call(812, Reg(23), NameId(66)) {
        Ok(813) => {}
        Ok(814) => { break 'b814; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(813, SymbolId(33)) {
        Ok(814) => {}
        Ok(815) => { break 'b815; }
        Ok(816) => { break 'b816; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(814, ConstId(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(815, Reg(85), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(816, Reg(85)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(817, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 819 }; }
    match ctx.init_method_call(819, Reg(23), NameId(66)) {
        Ok(820) => {}
        Ok(821) => { break 'b821; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(820, SymbolId(33)) {
        Ok(821) => {}
        Ok(822) => { break 'b822; }
        Ok(823) => { break 'b823; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(821, ConstId(65)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(822, Reg(85), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(823, Reg(85)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(824, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 826 }; }
    if let Err(exit) = ctx.load_const(826, Reg(85), ConstId(66)) { return exit; }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(27), &receiver, 1, phera_aot_u0_f49::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(85)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f49::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(827, Reg(85), value) { return exit; }
            break 'b831;
        }
    }
    match ctx.call_method_known(827, MethodSiteId(27), Reg(85), phera_aot_u0_f49::<G>) {
        Ok(828) => {}
        Ok(831) => { break 'b831; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(828, Reg(23), NameId(66)) {
        Ok(829) => {}
        Ok(830) => { break 'b830; }
        Ok(831) => { break 'b831; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(829, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(830, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 832 }; }
    if let Err(exit) = ctx.load_const(832, Reg(85), ConstId(67)) { return exit; }
    if let Err(exit) = ctx.echo(833, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 835 }; }
    if ctx.load_int(Reg(85), 0i64) { return CompiledExit::Destructors { ip: 836 }; }
    if let Err(exit) = ctx.assign_reg(836, Reg(1), Reg(85)) { return exit; }
    break 'b844;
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
            if let Err(exit) = ctx.direct_result(838, Reg(86), value) { return exit; }
            break 'b842;
        }
    }
    match ctx.call_method_known(838, MethodSiteId(28), Reg(86), phera_aot_u0_f49::<G>) {
        Ok(839) => {}
        Ok(842) => { break 'b842; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(839, Reg(23), NameId(66)) {
        Ok(840) => {}
        Ok(841) => { break 'b841; }
        Ok(842) => { break 'b842; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(840, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(841, Reg(86), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 843 }; }
    if let Err(exit) = ctx.inc_dec_local(843, IncDec::PostIncrement, Reg(87), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(844, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(838) { return exit; } state = 838; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(845, (Reg(88), Reg(23)), PathId(43), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(846, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 848 }; }
    if let Err(exit) = ctx.load_const(848, Reg(88), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(849, Reg(88)) { return exit; }
    }
    return ctx.return_at(850, None);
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
