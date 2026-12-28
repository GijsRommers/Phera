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
    'b840: {    'b837: {    'b836: {    'b834: {    'b832: {    'b831: {    'b830: {    'b829: {    'b828: {    'b824: {    'b821: {    'b820: {    'b819: {    'b818: {    'b815: {    'b813: {    'b812: {    'b811: {    'b810: {    'b808: {    'b806: {    'b805: {    'b804: {    'b803: {    'b801: {    'b800: {    'b799: {    'b798: {    'b795: {    'b794: {    'b792: {    'b789: {    'b788: {    'b786: {    'b785: {    'b784: {    'b783: {    'b780: {    'b777: {    'b775: {    'b774: {    'b772: {    'b771: {    'b770: {    'b768: {    'b765: {    'b764: {    'b762: {    'b761: {    'b760: {    'b759: {    'b756: {    'b755: {    'b753: {    'b750: {    'b749: {    'b747: {    'b746: {    'b745: {    'b744: {    'b741: {    'b740: {    'b738: {    'b735: {    'b733: {    'b732: {    'b731: {    'b730: {    'b729: {    'b726: {    'b725: {    'b723: {    'b720: {    'b719: {    'b717: {    'b714: {    'b713: {    'b711: {    'b710: {    'b709: {    'b708: {    'b706: {    'b705: {    'b703: {    'b700: {    'b699: {    'b698: {    'b697: {    'b695: {    'b692: {    'b689: {    'b687: {    'b685: {    'b684: {    'b683: {    'b682: {    'b679: {    'b677: {    'b676: {    'b674: {    'b672: {    'b669: {    'b668: {    'b667: {    'b665: {    'b662: {    'b660: {    'b659: {    'b657: {    'b654: {    'b653: {    'b650: {    'b645: {    'b643: {    'b642: {    'b640: {    'b637: {    'b636: {    'b635: {    'b631: {    'b628: {    'b627: {    'b625: {    'b623: {    'b619: {    'b615: {    'b614: {    'b613: {    'b611: {    'b608: {    'b605: {    'b604: {    'b603: {    'b602: {    'b597: {    'b596: {    'b594: {    'b591: {    'b590: {    'b588: {    'b587: {    'b586: {    'b585: {    'b583: {    'b581: {    'b578: {    'b577: {    'b575: {    'b572: {    'b571: {    'b568: {    'b565: {    'b561: {    'b560: {    'b559: {    'b556: {    'b555: {    'b554: {    'b551: {    'b550: {    'b549: {    'b548: {    'b546: {    'b543: {    'b542: {    'b540: {    'b537: {    'b536: {    'b534: {    'b532: {    'b529: {    'b528: {    'b527: {    'b523: {    'b520: {    'b519: {    'b517: {    'b515: {    'b513: {    'b511: {    'b509: {    'b506: {    'b505: {    'b503: {    'b502: {    'b501: {    'b499: {    'b498: {    'b497: {    'b496: {    'b493: {    'b491: {    'b488: {    'b487: {    'b485: {    'b482: {    'b481: {    'b479: {    'b476: {    'b475: {    'b473: {    'b470: {    'b469: {    'b468: {    'b463: {    'b460: {    'b459: {    'b457: {    'b454: {    'b453: {    'b451: {    'b448: {    'b447: {    'b446: {    'b445: {    'b443: {    'b440: {    'b439: {    'b438: {    'b437: {    'b435: {    'b432: {    'b429: {    'b427: {    'b425: {    'b422: {    'b421: {    'b420: {    'b415: {    'b414: {    'b413: {    'b411: {    'b410: {    'b409: {    'b408: {    'b406: {    'b405: {    'b403: {    'b400: {    'b399: {    'b398: {    'b397: {    'b395: {    'b392: {    'b389: {    'b387: {    'b385: {    'b384: {    'b383: {    'b382: {    'b379: {    'b376: {    'b375: {    'b373: {    'b371: {    'b368: {    'b367: {    'b365: {    'b363: {    'b362: {    'b361: {    'b360: {    'b357: {    'b355: {    'b354: {    'b353: {    'b351: {    'b350: {    'b349: {    'b348: {    'b345: {    'b342: {    'b341: {    'b339: {    'b337: {    'b334: {    'b333: {    'b331: {    'b328: {    'b327: {    'b325: {    'b322: {    'b321: {    'b319: {    'b317: {    'b316: {    'b315: {    'b314: {    'b312: {    'b311: {    'b310: {    'b309: {    'b307: {    'b304: {    'b303: {    'b302: {    'b299: {    'b298: {    'b297: {    'b293: {    'b292: {    'b291: {    'b290: {    'b288: {    'b285: {    'b284: {    'b283: {    'b282: {    'b280: {    'b277: {    'b274: {    'b272: {    'b270: {    'b267: {    'b266: {    'b265: {    'b254: {    'b251: {    'b250: {    'b247: {    'b244: {    'b241: {    'b233: {    'b232: {    'b228: {    'b225: {    'b224: {    'b221: {    'b218: {    'b217: {    'b214: {    'b211: {    'b210: {    'b207: {    'b202: {    'b199: {    'b198: {    'b197: {    'b193: {    'b190: {    'b189: {    'b188: {    'b184: {    'b181: {    'b180: {    'b179: {    'b175: {    'b173: {    'b170: {    'b169: {    'b168: {    'b164: {    'b161: {    'b160: {    'b159: {    'b155: {    'b152: {    'b151: {    'b150: {    'b146: {    'b143: {    'b142: {    'b141: {    'b137: {    'b134: {    'b133: {    'b132: {    'b129: {    'b126: {    'b125: {    'b123: {    'b120: {    'b119: {    'b116: {    'b115: {    'b114: {    'b112: {    'b109: {    'b106: {    'b104: {    'b102: {    'b98: {    'b95: {    'b94: {    'b93: {    'b92: {    'b90: {    'b88: {    'b87: {    'b83: {    'b81: {    'b80: {    'b77: {    'b76: {    'b72: {    'b70: {    'b68: {    'b65: {    'b64: {    'b60: {    'b57: {    'b56: {    'b53: {    'b50: {    'b49: {    'b47: {    'b44: {    'b43: {    'b40: {    'b37: {    'b36: {    'b33: {    'b30: {    'b29: {    'b25: {    'b22: {    'b21: {    'b17: {    'b14: {    'b13: {    'b9: {    'b6: {    'b5: {    'b4: {    'b0: {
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
        302 => break 'b302,
        303 => break 'b303,
        304 => break 'b304,
        307 => break 'b307,
        309 => break 'b309,
        310 => break 'b310,
        311 => break 'b311,
        312 => break 'b312,
        314 => break 'b314,
        315 => break 'b315,
        316 => break 'b316,
        317 => break 'b317,
        319 => break 'b319,
        321 => break 'b321,
        322 => break 'b322,
        325 => break 'b325,
        327 => break 'b327,
        328 => break 'b328,
        331 => break 'b331,
        333 => break 'b333,
        334 => break 'b334,
        337 => break 'b337,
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
        367 => break 'b367,
        368 => break 'b368,
        371 => break 'b371,
        373 => break 'b373,
        375 => break 'b375,
        376 => break 'b376,
        379 => break 'b379,
        382 => break 'b382,
        383 => break 'b383,
        384 => break 'b384,
        385 => break 'b385,
        387 => break 'b387,
        389 => break 'b389,
        392 => break 'b392,
        395 => break 'b395,
        397 => break 'b397,
        398 => break 'b398,
        399 => break 'b399,
        400 => break 'b400,
        403 => break 'b403,
        405 => break 'b405,
        406 => break 'b406,
        408 => break 'b408,
        409 => break 'b409,
        410 => break 'b410,
        411 => break 'b411,
        413 => break 'b413,
        414 => break 'b414,
        415 => break 'b415,
        420 => break 'b420,
        421 => break 'b421,
        422 => break 'b422,
        425 => break 'b425,
        427 => break 'b427,
        429 => break 'b429,
        432 => break 'b432,
        435 => break 'b435,
        437 => break 'b437,
        438 => break 'b438,
        439 => break 'b439,
        440 => break 'b440,
        443 => break 'b443,
        445 => break 'b445,
        446 => break 'b446,
        447 => break 'b447,
        448 => break 'b448,
        451 => break 'b451,
        453 => break 'b453,
        454 => break 'b454,
        457 => break 'b457,
        459 => break 'b459,
        460 => break 'b460,
        463 => break 'b463,
        468 => break 'b468,
        469 => break 'b469,
        470 => break 'b470,
        473 => break 'b473,
        475 => break 'b475,
        476 => break 'b476,
        479 => break 'b479,
        481 => break 'b481,
        482 => break 'b482,
        485 => break 'b485,
        487 => break 'b487,
        488 => break 'b488,
        491 => break 'b491,
        493 => break 'b493,
        496 => break 'b496,
        497 => break 'b497,
        498 => break 'b498,
        499 => break 'b499,
        501 => break 'b501,
        502 => break 'b502,
        503 => break 'b503,
        505 => break 'b505,
        506 => break 'b506,
        509 => break 'b509,
        511 => break 'b511,
        513 => break 'b513,
        515 => break 'b515,
        517 => break 'b517,
        519 => break 'b519,
        520 => break 'b520,
        523 => break 'b523,
        527 => break 'b527,
        528 => break 'b528,
        529 => break 'b529,
        532 => break 'b532,
        534 => break 'b534,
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
        554 => break 'b554,
        555 => break 'b555,
        556 => break 'b556,
        559 => break 'b559,
        560 => break 'b560,
        561 => break 'b561,
        565 => break 'b565,
        568 => break 'b568,
        571 => break 'b571,
        572 => break 'b572,
        575 => break 'b575,
        577 => break 'b577,
        578 => break 'b578,
        581 => break 'b581,
        583 => break 'b583,
        585 => break 'b585,
        586 => break 'b586,
        587 => break 'b587,
        588 => break 'b588,
        590 => break 'b590,
        591 => break 'b591,
        594 => break 'b594,
        596 => break 'b596,
        597 => break 'b597,
        602 => break 'b602,
        603 => break 'b603,
        604 => break 'b604,
        605 => break 'b605,
        608 => break 'b608,
        611 => break 'b611,
        613 => break 'b613,
        614 => break 'b614,
        615 => break 'b615,
        619 => break 'b619,
        623 => break 'b623,
        625 => break 'b625,
        627 => break 'b627,
        628 => break 'b628,
        631 => break 'b631,
        635 => break 'b635,
        636 => break 'b636,
        637 => break 'b637,
        640 => break 'b640,
        642 => break 'b642,
        643 => break 'b643,
        645 => break 'b645,
        650 => break 'b650,
        653 => break 'b653,
        654 => break 'b654,
        657 => break 'b657,
        659 => break 'b659,
        660 => break 'b660,
        662 => break 'b662,
        665 => break 'b665,
        667 => break 'b667,
        668 => break 'b668,
        669 => break 'b669,
        672 => break 'b672,
        674 => break 'b674,
        676 => break 'b676,
        677 => break 'b677,
        679 => break 'b679,
        682 => break 'b682,
        683 => break 'b683,
        684 => break 'b684,
        685 => break 'b685,
        687 => break 'b687,
        689 => break 'b689,
        692 => break 'b692,
        695 => break 'b695,
        697 => break 'b697,
        698 => break 'b698,
        699 => break 'b699,
        700 => break 'b700,
        703 => break 'b703,
        705 => break 'b705,
        706 => break 'b706,
        708 => break 'b708,
        709 => break 'b709,
        710 => break 'b710,
        711 => break 'b711,
        713 => break 'b713,
        714 => break 'b714,
        717 => break 'b717,
        719 => break 'b719,
        720 => break 'b720,
        723 => break 'b723,
        725 => break 'b725,
        726 => break 'b726,
        729 => break 'b729,
        730 => break 'b730,
        731 => break 'b731,
        732 => break 'b732,
        733 => break 'b733,
        735 => break 'b735,
        738 => break 'b738,
        740 => break 'b740,
        741 => break 'b741,
        744 => break 'b744,
        745 => break 'b745,
        746 => break 'b746,
        747 => break 'b747,
        749 => break 'b749,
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
        772 => break 'b772,
        774 => break 'b774,
        775 => break 'b775,
        777 => break 'b777,
        780 => break 'b780,
        783 => break 'b783,
        784 => break 'b784,
        785 => break 'b785,
        786 => break 'b786,
        788 => break 'b788,
        789 => break 'b789,
        792 => break 'b792,
        794 => break 'b794,
        795 => break 'b795,
        798 => break 'b798,
        799 => break 'b799,
        800 => break 'b800,
        801 => break 'b801,
        803 => break 'b803,
        804 => break 'b804,
        805 => break 'b805,
        806 => break 'b806,
        808 => break 'b808,
        810 => break 'b810,
        811 => break 'b811,
        812 => break 'b812,
        813 => break 'b813,
        815 => break 'b815,
        818 => break 'b818,
        819 => break 'b819,
        820 => break 'b820,
        821 => break 'b821,
        824 => break 'b824,
        828 => break 'b828,
        829 => break 'b829,
        830 => break 'b830,
        831 => break 'b831,
        832 => break 'b832,
        834 => break 'b834,
        836 => break 'b836,
        837 => break 'b837,
        840 => break 'b840,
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
    break 'b319;
    }
    match ctx.init_method_call(297, Reg(10), NameId(48)) {
        Ok(298) => {}
        Ok(299) => { break 'b299; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(298, Reg(46), ConstId(45)) { return exit; }
    }
    if let Err(exit) = ctx.concat(299, Reg(46), Reg(46), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(300, Reg(46)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(301, Reg(46), phera_aot_u0_f19::<G>) { return exit; }
    }
    match ctx.init_method_call(302, Reg(46), NameId(49)) {
        Ok(303) => {}
        Ok(304) => { break 'b304; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(303, Reg(47), ConstId(46)) { return exit; }
    }
    if let Err(exit) = ctx.concat(304, Reg(47), Reg(47), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(305, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(306, Reg(47), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 308 }; }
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
            if let Err(exit) = ctx.direct_result(308, Reg(48), value) { return exit; }
            break 'b312;
        }
    }
    match ctx.call_method_known(308, MethodSiteId(2), Reg(48), phera_aot_u0_f23::<G>) {
        Ok(309) => {}
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(309, Reg(47), NameId(16)) {
        Ok(310) => {}
        Ok(311) => { break 'b311; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 311 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(311, Reg(48), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 313 }; }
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
            if let Err(exit) = ctx.direct_result(313, Reg(46), value) { return exit; }
            break 'b317;
        }
    }
    match ctx.call_method_known(313, MethodSiteId(3), Reg(46), phera_aot_u0_f20::<G>) {
        Ok(314) => {}
        Ok(317) => { break 'b317; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(314, Reg(10), NameId(50)) {
        Ok(315) => {}
        Ok(316) => { break 'b316; }
        Ok(317) => { break 'b317; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(315, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(316, Reg(46), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 318 }; }
    if let Err(exit) = ctx.inc_dec_local(318, IncDec::PostIncrement, Reg(49), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(319, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(297) { return exit; } state = 297; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(320, (Reg(50), Reg(10)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(321, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 323 }; }
    if let Err(exit) = ctx.load_const(323, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(324, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 326 }; }
    if let Err(exit) = ctx.fetch_prop_at(326, (Reg(50), Reg(10)), PathId(5), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(327, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 329 }; }
    if let Err(exit) = ctx.load_const(329, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(330, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 332 }; }
    if let Err(exit) = ctx.fetch_prop_at(332, (Reg(50), Reg(10)), PathId(6), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(333, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 335 }; }
    if let Err(exit) = ctx.load_const(335, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(336, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 338 }; }
    if let Err(exit) = ctx.fetch_prop_at(338, (Reg(90), Reg(10)), PathId(7), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(91), true) { return CompiledExit::Destructors { ip: 340 }; }
    if let Err(exit) = ctx.call_native_direct(340, SymbolId(23), (Reg(90), 2), Reg(50), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(341, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 343 }; }
    if let Err(exit) = ctx.load_const(343, Reg(50), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(344, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 346 }; }
    if let Err(exit) = ctx.load_const(346, Reg(50), ConstId(47)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(347, Reg(50), value) { return exit; }
            break 'b351;
        }
    }
    match ctx.call_method_known(347, MethodSiteId(4), Reg(50), phera_aot_u0_f20::<G>) {
        Ok(348) => {}
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(348, Reg(10), NameId(50)) {
        Ok(349) => {}
        Ok(350) => { break 'b350; }
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(349, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(350, Reg(50), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 352 }; }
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
    if let Err(exit) = ctx.call_prepared(354, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(355, Reg(50)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(356, Reg(50), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 358 }; }
    if ctx.load_null(Reg(50)) { return CompiledExit::Destructors { ip: 359 }; }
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
            if let Err(exit) = ctx.direct_result(359, Reg(50), value) { return exit; }
            break 'b363;
        }
    }
    match ctx.call_method_known(359, MethodSiteId(5), Reg(50), phera_aot_u0_f21::<G>) {
        Ok(360) => {}
        Ok(363) => { break 'b363; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(360, Reg(10), NameId(51)) {
        Ok(361) => {}
        Ok(362) => { break 'b362; }
        Ok(363) => { break 'b363; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(361, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(362, Reg(50), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 364 }; }
    if let Err(exit) = ctx.fetch_prop_at(364, (Reg(90), Reg(10)), PathId(8), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(91), true) { return CompiledExit::Destructors { ip: 366 }; }
    if let Err(exit) = ctx.call_native_direct(366, SymbolId(23), (Reg(90), 2), Reg(50), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(367, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 369 }; }
    if let Err(exit) = ctx.load_const(369, Reg(50), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(370, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 372 }; }
    if let Err(exit) = ctx.fetch_prop_at(372, (Reg(90), Reg(10)), PathId(9), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_bool(Reg(91), true) { return CompiledExit::Destructors { ip: 374 }; }
    if let Err(exit) = ctx.call_native_direct(374, SymbolId(23), (Reg(90), 2), Reg(50), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(375, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 377 }; }
    if let Err(exit) = ctx.load_const(377, Reg(50), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(378, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 380 }; }
    if let Err(exit) = ctx.load_const(380, Reg(51), ConstId(5)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(381, Reg(51), value) { return exit; }
            break 'b385;
        }
    }
    match ctx.call_method_known(381, MethodSiteId(6), Reg(51), phera_aot_u0_f22::<G>) {
        Ok(382) => {}
        Ok(385) => { break 'b385; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(382, Reg(10), NameId(49)) {
        Ok(383) => {}
        Ok(384) => { break 'b384; }
        Ok(385) => { break 'b385; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(383, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(384, Reg(51), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 386 }; }
    break 'b406;
    }
    match ctx.instance_of_branch(387, (Reg(50), SymbolId(13)), Target(389), true) {
        Ok(388) => {}
        Ok(389) => { break 'b389; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b405;
    }
    if let Err(exit) = ctx.assign_take(389, Reg(3), Reg(50)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(390, BuiltinUnary::GetClass, Reg(51), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(391, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 393 }; }
    if let Err(exit) = ctx.load_const(393, Reg(51), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(394, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 396 }; }
    match ctx.call_method_at(396, MethodSiteId(7), Reg(51)) {
        Ok(397) => {}
        Ok(399) => { break 'b399; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(397, Reg(3), NameId(47)) {
        Ok(398) => {}
        Ok(399) => { break 'b399; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(398, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(399, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 401 }; }
    if let Err(exit) = ctx.load_const(401, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(402, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 404 }; }
    break 'b406;
    }
    return ctx.interpret_at(405);
    }
    if ctx.load_int(Reg(51), 42i64) { return CompiledExit::Destructors { ip: 407 }; }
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
            if let Err(exit) = ctx.direct_result(407, Reg(51), value) { return exit; }
            break 'b411;
        }
    }
    match ctx.call_method_known(407, MethodSiteId(8), Reg(51), phera_aot_u0_f22::<G>) {
        Ok(408) => {}
        Ok(411) => { break 'b411; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(408, Reg(10), NameId(49)) {
        Ok(409) => {}
        Ok(410) => { break 'b410; }
        Ok(411) => { break 'b411; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(409, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(410, Reg(51), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 412 }; }
    match ctx.init_call(412, SymbolId(24)) {
        Ok(413) => {}
        Ok(414) => { break 'b414; }
        Ok(415) => { break 'b415; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(413, PathId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(414, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 416 }; }
    if let Err(exit) = ctx.load_const(416, Reg(52), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.load_const(417, Reg(95), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.load_const(418, Reg(96), ConstId(50)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(419, Reg(52), value) { return exit; }
            break 'b425;
        }
    }
    match ctx.call_method_known(419, MethodSiteId(9), Reg(52), phera_aot_u0_f24::<G>) {
        Ok(420) => {}
        Ok(425) => { break 'b425; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(420, Reg(10), NameId(52)) {
        Ok(421) => {}
        Ok(422) => { break 'b422; }
        Ok(425) => { break 'b425; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(421, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(422, Reg(95)) { return exit; }
    if let Err(exit) = ctx.send_value(423, Reg(96)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(424, Reg(52), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 426 }; }
    break 'b446;
    }
    match ctx.instance_of_branch(427, (Reg(51), SymbolId(13)), Target(429), true) {
        Ok(428) => {}
        Ok(429) => { break 'b429; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b445;
    }
    if let Err(exit) = ctx.assign_take(429, Reg(3), Reg(51)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(430, BuiltinUnary::GetClass, Reg(52), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(431, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 433 }; }
    if let Err(exit) = ctx.load_const(433, Reg(52), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(434, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 436 }; }
    match ctx.call_method_at(436, MethodSiteId(10), Reg(52)) {
        Ok(437) => {}
        Ok(439) => { break 'b439; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(437, Reg(3), NameId(47)) {
        Ok(438) => {}
        Ok(439) => { break 'b439; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(438, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.echo(439, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 441 }; }
    if let Err(exit) = ctx.load_const(441, Reg(52), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(442, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 444 }; }
    break 'b446;
    }
    return ctx.interpret_at(445);
    }
    if let Err(exit) = ctx.fetch_prop_at(446, (Reg(52), Reg(10)), PathId(11), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(447, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 449 }; }
    if let Err(exit) = ctx.load_const(449, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(450, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 452 }; }
    if let Err(exit) = ctx.fetch_prop_at(452, (Reg(52), Reg(10)), PathId(12), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(453, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 455 }; }
    if let Err(exit) = ctx.load_const(455, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(456, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 458 }; }
    if let Err(exit) = ctx.fetch_prop_at(458, (Reg(52), Reg(10)), PathId(13), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(459, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 461 }; }
    if let Err(exit) = ctx.load_const(461, Reg(52), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(462, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 464 }; }
    if let Err(exit) = ctx.load_const(464, Reg(52), ConstId(48)) { return exit; }
    if ctx.load_int(Reg(97), 7i64) { return CompiledExit::Destructors { ip: 466 }; }
    if let Err(exit) = ctx.load_const(466, Reg(98), ConstId(51)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(467, Reg(52), value) { return exit; }
            break 'b473;
        }
    }
    match ctx.call_method_known(467, MethodSiteId(11), Reg(52), phera_aot_u0_f24::<G>) {
        Ok(468) => {}
        Ok(473) => { break 'b473; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(468, Reg(10), NameId(52)) {
        Ok(469) => {}
        Ok(470) => { break 'b470; }
        Ok(473) => { break 'b473; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(469, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(470, Reg(97)) { return exit; }
    if let Err(exit) = ctx.send_value(471, Reg(98)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(472, Reg(52), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 474 }; }
    if let Err(exit) = ctx.fetch_prop_at(474, (Reg(52), Reg(10)), PathId(14), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(475, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 477 }; }
    if let Err(exit) = ctx.load_const(477, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(478, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 480 }; }
    if let Err(exit) = ctx.fetch_prop_at(480, (Reg(52), Reg(10)), PathId(15), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(481, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 483 }; }
    if let Err(exit) = ctx.load_const(483, Reg(52), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(484, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 486 }; }
    if let Err(exit) = ctx.fetch_prop_at(486, (Reg(52), Reg(10)), PathId(16), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(487, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 489 }; }
    if let Err(exit) = ctx.load_const(489, Reg(52), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(490, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 492 }; }
    if let Err(exit) = ctx.fetch_prop_at(492, (Reg(11), Reg(10)), PathId(17), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_int(Reg(53), 0i64) { return CompiledExit::Destructors { ip: 494 }; }
    if let Err(exit) = ctx.assign_reg(494, Reg(1), Reg(53)) { return exit; }
    break 'b511;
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
            if let Err(exit) = ctx.direct_result(496, Reg(54), value) { return exit; }
            break 'b499;
        }
    }
    match ctx.call_method_known(496, MethodSiteId(12), Reg(54), phera_aot_u0_f25::<G>) {
        Ok(497) => {}
        Ok(499) => { break 'b499; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(497, Reg(10), NameId(53)) {
        Ok(498) => {}
        Ok(499) => { break 'b499; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(498, Reg(54), phera_aot_u0_f25::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 500 }; }
    match ctx.call_method_known(500, MethodSiteId(13), Reg(54), phera_aot_u0_f26::<G>) {
        Ok(501) => {}
        Ok(503) => { break 'b503; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(501, Reg(10), NameId(54)) {
        Ok(502) => {}
        Ok(503) => { break 'b503; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(502, Reg(54), phera_aot_u0_f26::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 504 }; }
    match ctx.init_method_call(504, Reg(10), NameId(55)) {
        Ok(505) => {}
        Ok(506) => { break 'b506; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(505, Reg(54), ConstId(52)) { return exit; }
    }
    if let Err(exit) = ctx.concat(506, Reg(54), Reg(54), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(507, Reg(54)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(508, Reg(54), phera_aot_u0_f27::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 510 }; }
    if let Err(exit) = ctx.inc_dec_local(510, IncDec::PostIncrement, Reg(56), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(511, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(496) { return exit; } state = 496; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(512, (Reg(57), Reg(10)), PathId(18), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(513, BinaryOp::Subtract, Reg(57), Reg(57), Reg(11)) { return exit; }
    if let Err(exit) = ctx.echo(514, Reg(57)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(515, Reg(57), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(516, Reg(57)) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 518 }; }
    if let Err(exit) = ctx.fetch_prop_at(518, (Reg(57), Reg(10)), PathId(19), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(519, Reg(57)) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 521 }; }
    if let Err(exit) = ctx.load_const(521, Reg(57), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(522, Reg(57)) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 524 }; }
    if ctx.load_int(Reg(57), 0i64) { return CompiledExit::Destructors { ip: 525 }; }
    if let Err(exit) = ctx.assign_reg(525, Reg(1), Reg(57)) { return exit; }
    break 'b534;
    }
    match ctx.init_method_call(527, Reg(10), NameId(56)) {
        Ok(528) => {}
        Ok(529) => { break 'b529; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(528, Reg(58), ConstId(53)) { return exit; }
    }
    if let Err(exit) = ctx.concat(529, Reg(58), Reg(58), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(530, Reg(58)) { return exit; }
    if let Err(exit) = ctx.call_prepared(531, Reg(58)) { return exit; }
    }
    if ctx.clear_reg(Reg(58)) { return CompiledExit::Destructors { ip: 533 }; }
    if let Err(exit) = ctx.inc_dec_local(533, IncDec::PostIncrement, Reg(60), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(534, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(527) { return exit; } state = 527; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(535, (Reg(61), Reg(10)), PathId(20), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(536, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 538 }; }
    if let Err(exit) = ctx.load_const(538, Reg(61), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(539, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 541 }; }
    if let Err(exit) = ctx.fetch_prop_at(541, (Reg(61), Reg(10)), PathId(21), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(542, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 544 }; }
    if let Err(exit) = ctx.load_const(544, Reg(61), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(545, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 547 }; }
    match ctx.init_call(547, SymbolId(24)) {
        Ok(548) => {}
        Ok(549) => { break 'b549; }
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
            if let Err(exit) = ctx.direct_result(548, Reg(61), value) { return exit; }
            break 'b551;
        }
    }
    match ctx.call_method_known(548, MethodSiteId(14), Reg(61), phera_aot_u0_f29::<G>) {
        Ok(549) => {}
        Ok(551) => { break 'b551; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(549, Reg(10), NameId(57)) {
        Ok(550) => {}
        Ok(551) => { break 'b551; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(550, Reg(61), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(551, Reg(61)) { return exit; }
    if let Err(exit) = ctx.send_path(552, PathId(22)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(553, Reg(61), value) { return exit; }
            break 'b556;
        }
    }
    match ctx.call_method_known(553, MethodSiteId(15), Reg(61), phera_aot_u0_f30::<G>) {
        Ok(554) => {}
        Ok(556) => { break 'b556; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(554, Reg(10), NameId(58)) {
        Ok(555) => {}
        Ok(556) => { break 'b556; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(555, Reg(61), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(556, Reg(61)) { return exit; }
    if let Err(exit) = ctx.send_path(557, PathId(23)) { return exit; }
    match ctx.call_method_at(558, MethodSiteId(16), Reg(61)) {
        Ok(559) => {}
        Ok(561) => { break 'b561; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(559, Reg(10), NameId(59)) {
        Ok(560) => {}
        Ok(561) => { break 'b561; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(560, Reg(61)) { return exit; }
    }
    if let Err(exit) = ctx.identical(561, Reg(61), (Reg(61), Reg(10)), false) { return exit; }
    if let Err(exit) = ctx.send_value(562, Reg(61)) { return exit; }
    if let Err(exit) = ctx.send_path(563, PathId(24)) { return exit; }
    if let Err(exit) = ctx.call_prepared(564, Reg(61)) { return exit; }
    }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 566 }; }
    if let Err(exit) = ctx.move_reg(566, Reg(61), Reg(10)) { return exit; }
    if let Err(exit) = ctx.clone_object(567, Reg(62), Reg(61)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(568, Reg(12), Reg(62)) { return exit; }
    if ctx.clear_reg(Reg(61)) { return CompiledExit::Destructors { ip: 570 }; }
    if let Err(exit) = ctx.fetch_prop_at(570, (Reg(63), Reg(12)), PathId(25), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(571, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 573 }; }
    if let Err(exit) = ctx.load_const(573, Reg(63), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(574, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 576 }; }
    if let Err(exit) = ctx.fetch_prop_at(576, (Reg(63), Reg(10)), PathId(26), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(577, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 579 }; }
    if let Err(exit) = ctx.load_const(579, Reg(63), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(580, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 582 }; }
    if let Err(exit) = ctx.unset_path(582, PathId(27)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(583, Reg(63), ConstId(54)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(584, Reg(63), value) { return exit; }
            break 'b588;
        }
    }
    match ctx.call_method_known(584, MethodSiteId(17), Reg(63), phera_aot_u0_f19::<G>) {
        Ok(585) => {}
        Ok(588) => { break 'b588; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(585, Reg(10), NameId(48)) {
        Ok(586) => {}
        Ok(587) => { break 'b587; }
        Ok(588) => { break 'b588; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(586, Reg(63)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(587, Reg(63), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 589 }; }
    if let Err(exit) = ctx.fetch_prop_at(589, (Reg(63), Reg(10)), PathId(28), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(590, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 592 }; }
    if let Err(exit) = ctx.load_const(592, Reg(63), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(593, Reg(63)) { return exit; }
    }
    if ctx.clear_reg(Reg(63)) { return CompiledExit::Destructors { ip: 595 }; }
    if let Err(exit) = ctx.make_reference(595, Reg(89), PathId(29)) { return exit; }
    }
    return ctx.interpret_at(596);
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 598 }; }
    if let Err(exit) = ctx.move_reg(598, Reg(64), Reg(13)) { return exit; }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 600 }; }
    if let Err(exit) = ctx.load_const(600, Reg(64), ConstId(55)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(601, Reg(64), value) { return exit; }
            break 'b605;
        }
    }
    match ctx.call_method_known(601, MethodSiteId(18), Reg(64), phera_aot_u0_f19::<G>) {
        Ok(602) => {}
        Ok(605) => { break 'b605; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(602, Reg(10), NameId(48)) {
        Ok(603) => {}
        Ok(604) => { break 'b604; }
        Ok(605) => { break 'b605; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(603, Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(604, Reg(64), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 606 }; }
    if let Err(exit) = ctx.move_reg(606, Reg(64), Reg(13)) { return exit; }
    if let Err(exit) = ctx.echo(607, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 609 }; }
    if let Err(exit) = ctx.load_const(609, Reg(64), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(610, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 612 }; }
    if let Err(exit) = ctx.unset_path(612, PathId(31)) { return exit; }
    }
    match ctx.new_object(613, SymbolId(12)) {
        Ok(614) => {}
        Ok(615) => { break 'b615; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(614, Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(615, Reg(14), Reg(64)) { return exit; }
    if ctx.load_int(Reg(65), 0i64) { return CompiledExit::Destructors { ip: 617 }; }
    if let Err(exit) = ctx.assign_reg(617, Reg(1), Reg(65)) { return exit; }
    break 'b625;
    }
    if let Err(exit) = ctx.move_reg(619, Reg(90), Reg(14)) { return exit; }
    if let Err(exit) = ctx.load_const(620, Reg(66), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.concat(621, Reg(91), Reg(66), Reg(1)) { return exit; }
    'c622: {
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
            if let Err(exit) = ctx.direct_result(622, Reg(66), value) { return exit; }
            break 'c622;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(622, FunctionId(32), (Reg(90), 2), (false, Reg(66)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 624 }; }
    if let Err(exit) = ctx.inc_dec_local(624, IncDec::PostIncrement, Reg(68), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(625, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(619) { return exit; } state = 619; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(626, (Reg(69), Reg(14)), PathId(32), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(627, Reg(69)) { return exit; }
    }
    if ctx.clear_reg(Reg(69)) { return CompiledExit::Destructors { ip: 629 }; }
    if let Err(exit) = ctx.load_const(629, Reg(69), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(630, Reg(69)) { return exit; }
    }
    if ctx.clear_reg(Reg(69)) { return CompiledExit::Destructors { ip: 632 }; }
    if ctx.load_int(Reg(69), 0i64) { return CompiledExit::Destructors { ip: 633 }; }
    if let Err(exit) = ctx.assign_reg(633, Reg(1), Reg(69)) { return exit; }
    break 'b674;
    }
    match ctx.new_object(635, SymbolId(26)) {
        Ok(636) => {}
        Ok(637) => { break 'b637; }
        Ok(640) => { break 'b640; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(636, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(637, ConstId(1)) { return exit; }
    if let Err(exit) = ctx.send_const(638, ConstId(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(639, Reg(70), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(640, Reg(15), Reg(70)) { return exit; }
    match ctx.new_object(641, SymbolId(26)) {
        Ok(642) => {}
        Ok(643) => { break 'b643; }
        Ok(645) => { break 'b645; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(71), 10i64) { return CompiledExit::Destructors { ip: 643 }; }
    }
    if let Err(exit) = ctx.send_value(643, Reg(71)) { return exit; }
    if let Err(exit) = ctx.send_local(644, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.new_array(645, Reg(71), 1) { return exit; }
    if let Err(exit) = ctx.move_reg(646, Reg(72), Reg(1)) { return exit; }
    if let Err(exit) = ctx.array_push(647, Reg(71), Reg(72)) { return exit; }
    if let Err(exit) = ctx.send_take(648, Reg(71)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(649, Reg(71), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(650, Reg(16), Reg(71)) { return exit; }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 652 }; }
    if let Err(exit) = ctx.fetch_prop_at(652, (Reg(73), Reg(16)), PathId(33), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(653, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 655 }; }
    if let Err(exit) = ctx.load_const(655, Reg(73), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(656, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 658 }; }
    if let Err(exit) = ctx.fetch_prop_at(658, (Reg(73), Reg(16)), PathId(34), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(659, (Reg(74), Reg(73)), PathId(35), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 661 }; }
    if let Err(exit) = ctx.echo(661, Reg(74)) { return exit; }
    }
    if ctx.clear_reg(Reg(74)) { return CompiledExit::Destructors { ip: 663 }; }
    if let Err(exit) = ctx.load_const(663, Reg(73), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(664, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 666 }; }
    if let Err(exit) = ctx.fetch_prop_at(666, (Reg(90), Reg(16)), PathId(36), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(667, SymbolId(15), (Reg(90), 1), Reg(73), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(668, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 670 }; }
    if let Err(exit) = ctx.load_const(670, Reg(73), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(671, Reg(73)) { return exit; }
    }
    if ctx.clear_reg(Reg(73)) { return CompiledExit::Destructors { ip: 673 }; }
    if let Err(exit) = ctx.inc_dec_local(673, IncDec::PostIncrement, Reg(75), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(674, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(635) { return exit; } state = 635; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(675, SymbolId(27)) {
        Ok(676) => {}
        Ok(677) => { break 'b677; }
        Ok(679) => { break 'b679; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(76), 1i64) { return CompiledExit::Destructors { ip: 677 }; }
    }
    if let Err(exit) = ctx.send_value(677, Reg(76)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(678, Reg(76), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(679, Reg(17), Reg(76)) { return exit; }
    if ctx.load_int(Reg(78), 2i64) { return CompiledExit::Destructors { ip: 681 }; }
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
            if let Err(exit) = ctx.direct_result(681, Reg(78), value) { return exit; }
            break 'b685;
        }
    }
    match ctx.call_method_known(681, MethodSiteId(19), Reg(78), phera_aot_u0_f37::<G>) {
        Ok(682) => {}
        Ok(685) => { break 'b685; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(682, Reg(17), NameId(61)) {
        Ok(683) => {}
        Ok(684) => { break 'b684; }
        Ok(685) => { break 'b685; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(683, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(684, Reg(78), phera_aot_u0_f37::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 686 }; }
    break 'b706;
    }
    match ctx.instance_of_branch(687, (Reg(77), SymbolId(22)), Target(689), true) {
        Ok(688) => {}
        Ok(689) => { break 'b689; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b705;
    }
    if let Err(exit) = ctx.assign_take(689, Reg(3), Reg(77)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(690, BuiltinUnary::GetClass, Reg(78), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(691, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 693 }; }
    if let Err(exit) = ctx.load_const(693, Reg(78), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(694, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 696 }; }
    match ctx.call_method_at(696, MethodSiteId(20), Reg(78)) {
        Ok(697) => {}
        Ok(699) => { break 'b699; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(697, Reg(3), NameId(47)) {
        Ok(698) => {}
        Ok(699) => { break 'b699; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(698, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.echo(699, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 701 }; }
    if let Err(exit) = ctx.load_const(701, Reg(78), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(702, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 704 }; }
    break 'b706;
    }
    return ctx.interpret_at(705);
    }
    if let Err(exit) = ctx.load_const(706, Reg(78), ConstId(58)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(707, Reg(78), value) { return exit; }
            break 'b711;
        }
    }
    match ctx.call_method_known(707, MethodSiteId(21), Reg(78), phera_aot_u0_f38::<G>) {
        Ok(708) => {}
        Ok(711) => { break 'b711; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(708, Reg(17), NameId(62)) {
        Ok(709) => {}
        Ok(710) => { break 'b710; }
        Ok(711) => { break 'b711; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(709, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(710, Reg(78), phera_aot_u0_f38::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 712 }; }
    if let Err(exit) = ctx.fetch_prop_at(712, (Reg(78), Reg(17)), PathId(37), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(713, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 715 }; }
    if let Err(exit) = ctx.load_const(715, Reg(78), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(716, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 718 }; }
    if let Err(exit) = ctx.fetch_prop_at(718, (Reg(78), Reg(17)), PathId(38), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(719, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 721 }; }
    if let Err(exit) = ctx.load_const(721, Reg(78), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(722, Reg(78)) { return exit; }
    }
    if ctx.clear_reg(Reg(78)) { return CompiledExit::Destructors { ip: 724 }; }
    match ctx.new_object(724, SymbolId(28)) {
        Ok(725) => {}
        Ok(726) => { break 'b726; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(725, Reg(78)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(726, Reg(18), Reg(78)) { return exit; }
    if let Err(exit) = ctx.load_const(727, Reg(79), ConstId(59)) { return exit; }
    match ctx.call_method_at(728, MethodSiteId(22), Reg(79)) {
        Ok(729) => {}
        Ok(732) => { break 'b732; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(729, Reg(18), NameId(63)) {
        Ok(730) => {}
        Ok(731) => { break 'b731; }
        Ok(732) => { break 'b732; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(730, Reg(79)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(731, Reg(79)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(732, (Reg(80), Reg(79)), PathId(39), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(79)) { return CompiledExit::Destructors { ip: 734 }; }
    if let Err(exit) = ctx.echo(734, Reg(80)) { return exit; }
    }
    if ctx.clear_reg(Reg(80)) { return CompiledExit::Destructors { ip: 736 }; }
    if let Err(exit) = ctx.load_const(736, Reg(79), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(737, Reg(79)) { return exit; }
    }
    if ctx.clear_reg(Reg(79)) { return CompiledExit::Destructors { ip: 739 }; }
    match ctx.new_object(739, SymbolId(29)) {
        Ok(740) => {}
        Ok(741) => { break 'b741; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(740, Reg(79)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(741, Reg(19), Reg(79)) { return exit; }
    if let Err(exit) = ctx.load_const(742, Reg(81), ConstId(60)) { return exit; }
    match ctx.call_method_at(743, MethodSiteId(23), Reg(81)) {
        Ok(744) => {}
        Ok(747) => { break 'b747; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(744, Reg(19), NameId(63)) {
        Ok(745) => {}
        Ok(746) => { break 'b746; }
        Ok(747) => { break 'b747; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(745, Reg(81)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(746, Reg(81)) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 748 }; }
    if let Err(exit) = ctx.fetch_prop_at(748, (Reg(81), Reg(19)), PathId(40), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(749, Reg(81)) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 751 }; }
    if let Err(exit) = ctx.load_const(751, Reg(81), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(752, Reg(81)) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 754 }; }
    match ctx.new_object(754, SymbolId(30)) {
        Ok(755) => {}
        Ok(756) => { break 'b756; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(755, Reg(81)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(756, Reg(20), Reg(81)) { return exit; }
    if let Err(exit) = ctx.load_const(757, Reg(82), ConstId(61)) { return exit; }
    match ctx.call_method_at(758, MethodSiteId(24), Reg(82)) {
        Ok(759) => {}
        Ok(762) => { break 'b762; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(759, Reg(20), NameId(63)) {
        Ok(760) => {}
        Ok(761) => { break 'b761; }
        Ok(762) => { break 'b762; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(760, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(761, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 763 }; }
    if let Err(exit) = ctx.fetch_prop_at(763, (Reg(82), Reg(20)), PathId(41), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(764, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 766 }; }
    if let Err(exit) = ctx.load_const(766, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(767, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 769 }; }
    match ctx.new_object(769, SymbolId(31)) {
        Ok(770) => {}
        Ok(771) => { break 'b771; }
        Ok(772) => { break 'b772; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(770, ConstId(62)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(771, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(772, Reg(21), Reg(82)) { return exit; }
    match ctx.init_method_call(773, Reg(21), NameId(64)) {
        Ok(774) => {}
        Ok(775) => { break 'b775; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(774);
    }
    if let Err(exit) = ctx.send_take(775, Reg(83)) { return exit; }
    if let Err(exit) = ctx.call_prepared(776, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(777, Reg(22), Reg(83)) { return exit; }
    if let Err(exit) = ctx.load_const(778, Reg(84), ConstId(63)) { return exit; }
    if let Err(exit) = ctx.echo(779, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 781 }; }
    if ctx.load_int(Reg(84), 5i64) { return CompiledExit::Destructors { ip: 782 }; }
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
            if let Err(exit) = ctx.direct_result(782, Reg(84), value) { return exit; }
            break 'b786;
        }
    }
    match ctx.call_method_known(782, MethodSiteId(25), Reg(84), phera_aot_u0_f52::<G>) {
        Ok(783) => {}
        Ok(786) => { break 'b786; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(783, Reg(22), NameId(65)) {
        Ok(784) => {}
        Ok(785) => { break 'b785; }
        Ok(786) => { break 'b786; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(784, Reg(84)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(785, Reg(84), phera_aot_u0_f52::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 787 }; }
    if let Err(exit) = ctx.fetch_prop_at(787, (Reg(84), Reg(22)), PathId(42), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(788, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 790 }; }
    if let Err(exit) = ctx.load_const(790, Reg(84), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(791, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 793 }; }
    match ctx.new_object(793, SymbolId(32)) {
        Ok(794) => {}
        Ok(795) => { break 'b795; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(794, Reg(84)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(795, Reg(23), Reg(84)) { return exit; }
    if let Err(exit) = ctx.load_const(796, Reg(85), ConstId(42)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(797, Reg(85), value) { return exit; }
            break 'b801;
        }
    }
    match ctx.call_method_known(797, MethodSiteId(26), Reg(85), phera_aot_u0_f49::<G>) {
        Ok(798) => {}
        Ok(801) => { break 'b801; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(798, Reg(23), NameId(66)) {
        Ok(799) => {}
        Ok(800) => { break 'b800; }
        Ok(801) => { break 'b801; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(799, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(800, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 802 }; }
    match ctx.init_method_call(802, Reg(23), NameId(66)) {
        Ok(803) => {}
        Ok(804) => { break 'b804; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(803, SymbolId(33)) {
        Ok(804) => {}
        Ok(805) => { break 'b805; }
        Ok(806) => { break 'b806; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(804, ConstId(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(805, Reg(85), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(806, Reg(85)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(807, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 809 }; }
    match ctx.init_method_call(809, Reg(23), NameId(66)) {
        Ok(810) => {}
        Ok(811) => { break 'b811; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(810, SymbolId(33)) {
        Ok(811) => {}
        Ok(812) => { break 'b812; }
        Ok(813) => { break 'b813; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(811, ConstId(65)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(812, Reg(85), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(813, Reg(85)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(814, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 816 }; }
    if let Err(exit) = ctx.load_const(816, Reg(85), ConstId(66)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(817, Reg(85), value) { return exit; }
            break 'b821;
        }
    }
    match ctx.call_method_known(817, MethodSiteId(27), Reg(85), phera_aot_u0_f49::<G>) {
        Ok(818) => {}
        Ok(821) => { break 'b821; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(818, Reg(23), NameId(66)) {
        Ok(819) => {}
        Ok(820) => { break 'b820; }
        Ok(821) => { break 'b821; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(819, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(820, Reg(85), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 822 }; }
    if let Err(exit) = ctx.load_const(822, Reg(85), ConstId(67)) { return exit; }
    if let Err(exit) = ctx.echo(823, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 825 }; }
    if ctx.load_int(Reg(85), 0i64) { return CompiledExit::Destructors { ip: 826 }; }
    if let Err(exit) = ctx.assign_reg(826, Reg(1), Reg(85)) { return exit; }
    break 'b834;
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
            if let Err(exit) = ctx.direct_result(828, Reg(86), value) { return exit; }
            break 'b832;
        }
    }
    match ctx.call_method_known(828, MethodSiteId(28), Reg(86), phera_aot_u0_f49::<G>) {
        Ok(829) => {}
        Ok(832) => { break 'b832; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(829, Reg(23), NameId(66)) {
        Ok(830) => {}
        Ok(831) => { break 'b831; }
        Ok(832) => { break 'b832; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(830, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(831, Reg(86), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 833 }; }
    if let Err(exit) = ctx.inc_dec_local(833, IncDec::PostIncrement, Reg(87), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(834, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(828) { return exit; } state = 828; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(835, (Reg(88), Reg(23)), PathId(43), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(836, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 838 }; }
    if let Err(exit) = ctx.load_const(838, Reg(88), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(839, Reg(88)) { return exit; }
    }
    return ctx.return_at(840, None);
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
