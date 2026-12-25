//! Generated native AOT unit `parity_direct_a10.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, TypeMask};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, Iter, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: A10\Base::__construct
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f3::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(0), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 2 }; }
    }
    if let Err(exit) = ctx.assign_path_from_local(2, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(3, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: A10\Base::__construct (direct form)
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
    let mut r2: Option<Value> = None;
    'b2: {
    if r0.is_some() { break 'b2; }
    { let value = Value::Int(1i64); direct::set(&mut r0, value); }
    }
    { let object = this?; let v0 = r0.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
    direct::clear(&mut r2);
    return Some(Value::Null);
    return None;
}

// PHP: A10\Base::n
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F4, fast_u0_f4_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f4::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: A10\Base::n (direct form)
#[inline]
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\Base::label
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F5, fast_u0_f5_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f5::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: A10\Base::label (direct form)
#[inline]
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\Base::late
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_0(2, &RESTARTS_U0_F6, fast_u0_f6_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f6::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: A10\Base::late (direct form)
#[inline]
pub fn fast_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F6.give_up(); return None; }
    let value = fast_u0_f6_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\Stamp::format
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F10.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(6, &RESTARTS_U0_F10, fast_u0_f10_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f10::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(5)) { return exit; }
    match ctx.init_static_call(1, (SymbolId(1), SymbolId(2)), ClassBinding::Forward) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(2, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(3, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.concat(4, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(5, Some(Reg(1)));
    }
    return ctx.return_at(6, None);
}

pub(crate) static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: A10\Stamp::format (direct form)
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
    let mut s1_0: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set(&mut r1, value); }
    s1_0 = Some(direct::copy(r0?));
    { let value = ctx.direct_parent_native(f, (SymbolId(1), SymbolId(2)), this, &[s1_0.take()])?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: A10\sum_to
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F11, fast_u0_f11_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f11::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b7: {    'b5: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        5 => break 'b5,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if ctx.load_int(Reg(2), 1i64) { return CompiledExit::Destructors { ip: 2 }; }
    break 'b5;
    }
    if let Err(exit) = ctx.assign_op(3, BinaryOp::Add, (Reg(1), Reg(2)), false) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(4, IncDec::PostIncrement, Reg(4), Reg(2)) { return exit; }
    }
    match ctx.compare_branch(5, BinaryOp::LessEqual, Reg(2), Reg(0)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
    }
}

pub(crate) static RESTARTS_U0_F11: Restarts = Restarts::new();

// PHP: A10\sum_to (direct form)
#[inline]
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip5 = false;
    { let value = Value::Int(0i64); direct::set(&mut r1, value); }
    { let value = Value::Int(1i64); direct::set(&mut r2, value); }
    skip5 = true;
    'l3: loop {
    'b5: {
    if skip5 { skip5 = false; break 'b5; }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r2)?; direct::set(&mut r4, value); }
    }
    if direct::holds(BinaryOp::LessEqual, r2.as_ref()?, r0?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\digits
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F12.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(17, &RESTARTS_U0_F12, fast_u0_f12_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f12::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(17, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b17: {    'b15: {    'b13: {    'b10: {    'b9: {    'b8: {    'b7: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        13 => break 'b13,
        15 => break 'b15,
        17 => break 'b17,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_reg(1, Reg(1), Reg(2)) { return exit; }
    break 'b15;
    }
    match ctx.guard_builtin(3) {
        Ok(4) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(4, Reg(5), Reg(0)) { return exit; }
    if ctx.load_int(Reg(6), 10i64) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.call_native_direct(6, SymbolId(4), (Reg(5), 2), Reg(3), CallResult::Used) { return exit; }
    }
    break 'b13;
    }
    match ctx.init_call(8, SymbolId(3)) {
        Ok(9) => {}
        Ok(10) => { break 'b10; }
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(9, Reg(0)) { return exit; }
    }
    if ctx.load_int(Reg(4), 10i64) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.send_value(11, Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_prepared(12, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(13, Reg(0), Reg(3)) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(14, IncDec::PostIncrement, Reg(3), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(15, BinaryOp::Greater, Reg(0), 0i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(16, Some(Reg(1)));
    }
    return ctx.return_at(17, None);
    }
}

pub(crate) static RESTARTS_U0_F12: Restarts = Restarts::new();

// PHP: A10\digits (direct form)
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
    let mut r2: Option<Value> = None;
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    { let value = direct::copy(r2.as_ref()?); direct::set(&mut r1, value); }
    'b15: {
    break 'b15;
    }
    if direct::holds(BinaryOp::Greater, r0?, &Value::Int(0i64))? { return None; }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\halvings
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f13::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b5: {    'b1: {    'b0: {
    match state {
        0 => break 'b0,
        1 => break 'b1,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    }
    if let Err(exit) = ctx.binary_int(1, BinaryOp::ShiftRight, Reg(0), Reg(0), 1i32) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(2, IncDec::PostIncrement, Reg(2), Reg(1)) { return exit; }
    match ctx.compare_int_branch(3, BinaryOp::Greater, Reg(0), 1i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(1) { return exit; } state = 1; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(4, Some(Reg(1)));
    }
    return ctx.return_at(5, None);
    }
}

pub(crate) static RESTARTS_U0_F13: Restarts = Restarts::new();

// PHP: A10\halvings (direct form)
#[inline]
pub fn fast_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F13.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F13.give_up(); return None; }
    let value = fast_u0_f13_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F13.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f13_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    { let value = Value::Int(0i64); direct::set(&mut r1, value); }
    'l1: loop {
    { let value = direct::binary(BinaryOp::ShiftRight, r0.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r0, value); }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r1)?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Greater, r0.as_ref()?, &Value::Int(1i64))? { budget = budget.checked_sub(1)?; continue 'l1; }
    break 'l1; }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\grow
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f14::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)), l1.get());
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b6: {    'b4: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    break 'b4;
    }
    if let Err(exit) = ctx.binary_op(2, BinaryOp::Add, Reg(0), Reg(0), Reg(0)) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(3, IncDec::PostIncrement, Reg(4), Reg(2)) { return exit; }
    }
    match ctx.compare_branch(4, BinaryOp::Less, Reg(2), Reg(1)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(2) { return exit; } state = 2; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(5, Some(Reg(0)));
    }
    return ctx.return_at(6, None);
    }
}

pub(crate) static RESTARTS_U0_F14: Restarts = Restarts::new();

// PHP: A10\grow (direct form)
#[inline]
pub fn fast_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F14.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F14.give_up(); return None; }
    let value = fast_u0_f14_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F14.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f14_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip4 = false;
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    skip4 = true;
    'l2: loop {
    'b4: {
    if skip4 { skip4 = false; break 'b4; }
    { let value = direct::binary(BinaryOp::Add, r0.as_ref()?, r0.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r2)?; direct::set(&mut r4, value); }
    }
    if direct::holds(BinaryOp::Less, r2.as_ref()?, r1?)? { budget = budget.checked_sub(1)?; continue 'l2; }
    break 'l2; }
    return Some(direct::take(&mut r0)?);
    return None;
}

// PHP: A10\open_for
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F15.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(9, &RESTARTS_U0_F15, fast_u0_f15_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f15::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(9, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b9: {    'b8: {    'b5: {    'b4: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        8 => break 'b8,
        9 => break 'b9,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    }
    match ctx.compare_branch(2, BinaryOp::GreaterEqual, Reg(3), Reg(1)) {
        Ok(false) => { break 'b5; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    break 'b8;
    }
    break 'b5;
    }
    if ctx.load_int(Reg(4), 2i64) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.assign_op(6, BinaryOp::Add, (Reg(2), Reg(4)), false) { return exit; }
    if let Err(exit) = ctx.inc_local(7, Reg(3), 1i8) { return exit; }
    if let Some(exit) = ctx.check_yield(2) { return exit; } state = 2; continue 'dispatch;
    }
    return ctx.return_at(8, Some(Reg(2)));
    }
    return ctx.return_at(9, None);
    }
}

pub(crate) static RESTARTS_U0_F15: Restarts = Restarts::new();

// PHP: A10\open_for (direct form)
#[inline]
pub fn fast_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F15.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F15.give_up(); return None; }
    let value = fast_u0_f15_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F15.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f15_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    { let value = direct::copy(r0?); direct::set(&mut r3, value); }
    'b8: {
    'l2: loop {
    'b5: {
    if !direct::holds(BinaryOp::GreaterEqual, r3.as_ref()?, r1?)? { break 'b5; }
    break 'b8;
    }
    { let value = Value::Int(2i64); direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r4.as_ref()?)?; direct::set(&mut r2, value); }
    direct::step(&mut r3, 1)?;
    budget = budget.checked_sub(1)?; continue 'l2;
    break 'l2; }
    }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A10\count_up
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F16.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F16, fast_u0_f16_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f16::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b7: {    'b5: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        5 => break 'b5,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(1), Reg(0)) { return exit; }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    break 'b5;
    }
    if let Err(exit) = ctx.inc_dec_local(3, IncDec::PostIncrement, Reg(3), Reg(1)) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(4, IncDec::PostIncrement, Reg(4), Reg(2)) { return exit; }
    }
    match ctx.compare_int_branch(5, BinaryOp::Less, Reg(2), 4i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
    }
}

pub(crate) static RESTARTS_U0_F16: Restarts = Restarts::new();

// PHP: A10\count_up (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip5 = false;
    { let value = direct::copy(r0?); direct::set(&mut r1, value); }
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    skip5 = true;
    'l3: loop {
    'b5: {
    if skip5 { skip5 = false; break 'b5; }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r1)?; direct::set(&mut r3, value); }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r2)?; direct::set(&mut r4, value); }
    }
    if direct::holds(BinaryOp::Less, r2.as_ref()?, &Value::Int(4i64))? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\long_sum
pub fn phera_aot_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F17.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(8, &RESTARTS_U0_F17, fast_u0_f17_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f17::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b8: {    'b6: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    break 'b6;
    }
    if let Err(exit) = ctx.binary_int(3, BinaryOp::BitwiseAnd, Reg(3), Reg(2), 3i32) { return exit; }
    if let Err(exit) = ctx.assign_op(4, BinaryOp::Add, (Reg(1), Reg(3)), false) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(5, IncDec::PostIncrement, Reg(5), Reg(2)) { return exit; }
    }
    match ctx.compare_branch(6, BinaryOp::Less, Reg(2), Reg(0)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(7, Some(Reg(1)));
    }
    return ctx.return_at(8, None);
    }
}

pub(crate) static RESTARTS_U0_F17: Restarts = Restarts::new();

// PHP: A10\long_sum (direct form)
#[inline]
pub fn fast_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F17.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F17.give_up(); return None; }
    let value = fast_u0_f17_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F17.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f17_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip6 = false;
    { let value = Value::Int(0i64); direct::set(&mut r1, value); }
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    skip6 = true;
    'l3: loop {
    'b6: {
    if skip6 { skip6 = false; break 'b6; }
    { let value = direct::binary(BinaryOp::BitwiseAnd, r2.as_ref()?, &Value::Int(3i64))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r3.as_ref()?)?; direct::set(&mut r1, value); }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r2)?; direct::set(&mut r5, value); }
    }
    if direct::holds(BinaryOp::Less, r2.as_ref()?, r0?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\grid
pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let l2 = ctx.direct_lend(Reg(2));
        let value = fast_u0_f18::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get(), l2.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend(Reg(2), l2);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(19, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b19: {    'b17: {    'b15: {    'b12: {    'b7: {    'b5: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        5 => break 'b5,
        7 => break 'b7,
        12 => break 'b12,
        15 => break 'b15,
        17 => break 'b17,
        19 => break 'b19,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    break 'b17;
    }
    if ctx.load_int(Reg(5), 0i64) { return CompiledExit::Destructors { ip: 4 }; }
    break 'b15;
    }
    if let Err(exit) = ctx.move_reg(5, Reg(7), Reg(2)) { return exit; }
    if let Err(exit) = ctx.iter_start(6, IterId(8), Reg(7)) { return exit; }
    }
    match ctx.iter_next(7, IterId(8), Reg(6), Target(12)) {
        Ok(8) => {}
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.binary_op(8, BinaryOp::Multiply, Reg(9), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.binary_op(9, BinaryOp::Multiply, Reg(9), Reg(9), Reg(6)) { return exit; }
    if let Err(exit) = ctx.assign_op(10, BinaryOp::Add, (Reg(3), Reg(9)), false) { return exit; }
    if let Some(exit) = ctx.check_yield(7) { return exit; } state = 7; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(12, IterId(8)) { return exit; }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.inc_dec_local(14, IncDec::PostIncrement, Reg(10), Reg(5)) { return exit; }
    }
    match ctx.compare_branch(15, BinaryOp::Less, Reg(5), Reg(1)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.inc_dec_local(16, IncDec::PostIncrement, Reg(11), Reg(4)) { return exit; }
    }
    match ctx.compare_branch(17, BinaryOp::Less, Reg(4), Reg(0)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(18, Some(Reg(3)));
    }
    return ctx.return_at(19, None);
    }
}

pub(crate) static RESTARTS_U0_F18: Restarts = Restarts::new();

// PHP: A10\grid (direct form)
#[inline]
pub fn fast_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F18.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F18.give_up(); return None; }
    let value = fast_u0_f18_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F18.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f18_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>, a2: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<&Value> = a2;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut r10: Option<Value> = None;
    let mut r11: Option<Value> = None;
    let mut it8 = Iter::new();
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip15 = false;
    let mut skip17 = false;
    { let value = Value::Int(0i64); direct::set(&mut r3, value); }
    { let value = Value::Int(0i64); direct::set(&mut r4, value); }
    skip17 = true;
    'l3: loop {
    'b17: {
    if skip17 { skip17 = false; break 'b17; }
    { let value = Value::Int(0i64); direct::set(&mut r5, value); }
    skip15 = true;
    'l5: loop {
    'b15: {
    if skip15 { skip15 = false; break 'b15; }
    { let value = direct::copy(r2?); direct::set(&mut r7, value); }
    direct::iter_start(&mut it8, r7.as_ref()?)?;
    'b12: {
    'l7: loop {
    if !direct::iter_next(&mut it8, &mut r6)? { break 'b12; }
    { let value = direct::binary(BinaryOp::Multiply, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r9, value); }
    { let value = direct::binary(BinaryOp::Multiply, r9.as_ref()?, r6.as_ref()?)?; direct::set(&mut r9, value); }
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r9.as_ref()?)?; direct::set(&mut r3, value); }
    continue 'l7;
    break 'l7; }
    }
    direct::iter_end(&mut it8);
    direct::clear(&mut r7);
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r5)?; direct::set(&mut r10, value); }
    }
    if direct::holds(BinaryOp::Less, r5.as_ref()?, r1?)? { budget = budget.checked_sub(1)?; continue 'l5; }
    break 'l5; }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r4)?; direct::set(&mut r11, value); }
    }
    if direct::holds(BinaryOp::Less, r4.as_ref()?, r0?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take(&mut r3)?);
    return None;
}

// PHP: A10\cached_or_search
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F19.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(50, &RESTARTS_U0_F19, fast_u0_f19_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f19::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(50, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b50: {    'b48: {    'b47: {    'b46: {    'b43: {    'b40: {    'b37: {    'b36: {    'b35: {    'b34: {    'b30: {    'b29: {    'b28: {    'b21: {    'b18: {    'b16: {    'b15: {    'b14: {    'b9: {    'b7: {    'b6: {    'b5: {    'b0: {
    match state {
        0 => break 'b0,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        18 => break 'b18,
        21 => break 'b21,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        34 => break 'b34,
        35 => break 'b35,
        36 => break 'b36,
        37 => break 'b37,
        40 => break 'b40,
        43 => break 'b43,
        46 => break 'b46,
        47 => break 'b47,
        48 => break 'b48,
        50 => break 'b50,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(2), ConstId(6)) { return exit; }
    match ctx.guard_builtin(1) {
        Ok(2) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.array_key_exists(2, Reg(6), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(3, Reg(5), Reg(6)) { return exit; }
    break 'b9;
    }
    match ctx.init_call(5, SymbolId(5)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(6, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(7, Reg(2)) { return exit; }
    if let Err(exit) = ctx.call_prepared(8, Reg(5)) { return exit; }
    }
    match ctx.is_truthy(9, Reg(5)) {
        Ok(false) => { break 'b15; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.move_reg(11, Reg(5), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(12, Reg(6), (Reg(2), Reg(5)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(13, Some(Reg(6)));
    }
    break 'b16;
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 16 }; }
    }
    if ctx.load_int(Reg(8), 0i64) { return CompiledExit::Destructors { ip: 17 }; }
    if let Err(exit) = ctx.assign_reg(17, Reg(3), Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_index_at(18, Reg(10), (Reg(1), Reg(3)), PathId(1), FetchMode::Quiet) { return exit; }
    match ctx.is_null(19, Reg(10)) {
        Ok(false) => { break 'b21; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(10)) { return CompiledExit::Destructors { ip: 21 }; }
    }
    match ctx.compare_branch(21, BinaryOp::Identical, Reg(10), Reg(0)) {
        Ok(false) => { break 'b29; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 23 }; }
    if let Err(exit) = ctx.load_const(23, Reg(9), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(24, Reg(10), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(25, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.concat(26, Reg(9), Reg(9), Reg(3)) { return exit; }
    return ctx.return_at(27, Some(Reg(9)));
    }
    break 'b30;
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 30 }; }
    }
    if let Err(exit) = ctx.inc_dec_local(30, IncDec::PostIncrement, Reg(10), Reg(3)) { return exit; }
    match ctx.guard_builtin(31) {
        Ok(32) => {}
        Ok(34) => { break 'b34; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(32, BuiltinUnary::Count, Reg(12), Reg(1)) { return exit; }
    break 'b37;
    }
    match ctx.init_call(34, SymbolId(6)) {
        Ok(35) => {}
        Ok(36) => { break 'b36; }
        Ok(37) => { break 'b37; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(35, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(36, Reg(12)) { return exit; }
    }
    match ctx.compare_branch(37, BinaryOp::Less, Reg(3), Reg(12)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(18) { return exit; } state = 18; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 39 }; }
    break 'b48;
    }
    if let Err(exit) = ctx.instance_of(40, Reg(13), Reg(7), SymbolId(7)) { return exit; }
    match ctx.is_truthy(41, Reg(13)) {
        Ok(true) => { break 'b43; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b47;
    }
    if let Err(exit) = ctx.assign_take(43, Reg(4), Reg(7)) { return exit; }
    if let Err(exit) = ctx.load_const(44, Reg(14), ConstId(9)) { return exit; }
    return ctx.return_at(45, Some(Reg(14)));
    }
    break 'b48;
    }
    return ctx.interpret_at(47);
    }
    if let Err(exit) = ctx.load_const(48, Reg(15), ConstId(10)) { return exit; }
    return ctx.return_at(49, Some(Reg(15)));
    }
    return ctx.return_at(50, None);
    }
}

pub(crate) static RESTARTS_U0_F19: Restarts = Restarts::new();

// PHP: A10\cached_or_search (direct form)
pub fn fast_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F19.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F19.give_up(); return None; }
    let value = fast_u0_f19_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F19.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f19_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut r10: Option<Value> = None;
    let mut r12: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set(&mut r2, value); }
    if !ctx.direct_builtin(f, 1) { return None; }
    { let value = Value::Bool(direct::key_exists(r0?, r2.as_ref()?)?); direct::set(&mut r6, value); }
    { let value = direct::copy(r6.as_ref()?); direct::set(&mut r5, value); }
    'b9: {
    break 'b9;
    }
    'b15: {
    if !(direct::condition(r5.as_ref()?)?) { break 'b15; }
    direct::clear(&mut r5);
    { let value = direct::copy(r0?); direct::set(&mut r5, value); }
    { let value = direct::index(r2.as_ref()?, r5.as_ref()?, FetchMode::Read)?; direct::set(&mut r6, value); }
    return Some(direct::take(&mut r6)?);
    }
    direct::clear(&mut r5);
    { let value = Value::Int(0i64); direct::set(&mut r8, value); }
    { let value = direct::copy(r8.as_ref()?); direct::set(&mut r3, value); }
    'l18: loop {
    { let value = direct::index(r1?, r3.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r10, value); }
    'b21: {
    if !direct::is_null(r10.as_ref()?) { break 'b21; }
    { let value = Value::Null; direct::set(&mut r10, value); }
    }
    'b29: {
    if !direct::holds(BinaryOp::Identical, r10.as_ref()?, r0?)? { break 'b29; }
    direct::clear(&mut r10);
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set(&mut r9, value); }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r10, value); }
    { let value = direct::binary(BinaryOp::Concat, r9.as_ref()?, r10.as_ref()?)?; direct::set(&mut r9, value); }
    { let value = direct::binary(BinaryOp::Concat, r9.as_ref()?, r3.as_ref()?)?; direct::set(&mut r9, value); }
    return Some(direct::take(&mut r9)?);
    }
    direct::clear(&mut r10);
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r3)?; direct::set(&mut r10, value); }
    if !ctx.direct_builtin(f, 31) { return None; }
    { let value = direct::builtin(BuiltinUnary::Count, r1?)?; direct::set(&mut r12, value); }
    'b37: {
    break 'b37;
    }
    if direct::holds(BinaryOp::Less, r3.as_ref()?, r12.as_ref()?)? { budget = budget.checked_sub(1)?; continue 'l18; }
    break 'l18; }
    direct::clear(&mut r12);
    'b48: {
    break 'b48;
    }
    return Some(ctx.direct_const(f, ConstId(10))?);
    return None;
}

// PHP: A10\traits_of
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F20.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F20, fast_u0_f20_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f20::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(7, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b7: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_call(0, SymbolId(8)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(2, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(3, Reg(1), Reg(2)) { return exit; }
    match ctx.is_truthy(4, Reg(2)) {
        Ok(true) => { break 'b6; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(5, Reg(1), ConstId(11)) { return exit; }
    }
    return ctx.return_at(6, Some(Reg(1)));
    }
    return ctx.return_at(7, None);
}

pub(crate) static RESTARTS_U0_F20: Restarts = Restarts::new();

// PHP: A10\traits_of (direct form)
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
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0?));
    { let value = ctx.direct_named_native(f, (SymbolId(8), 0), &[s0_0.take()])?; direct::set(&mut r2, value); }
    { let value = direct::copy(r2.as_ref()?); direct::set(&mut r1, value); }
    'b6: {
    if direct::condition(r2.as_ref()?)? { break 'b6; }
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set(&mut r1, value); }
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\traits_recursive
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F21.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(17, &RESTARTS_U0_F21, fast_u0_f21_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f21::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(17, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b17: {    'b14: {    'b12: {    'b10: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match state {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        10 => break 'b10,
        12 => break 'b12,
        14 => break 'b14,
        17 => break 'b17,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    match ctx.init_call(0, SymbolId(8)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(2, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(3, Reg(3), Reg(4)) { return exit; }
    match ctx.is_truthy(4, Reg(4)) {
        Ok(true) => { break 'b6; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(5, Reg(3), ConstId(11)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(6, Reg(1), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.move_reg(8, Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.iter_start(9, IterId(7), Reg(6)) { return exit; }
    }
    match ctx.iter_next(10, IterId(7), Reg(2), Target(14)) {
        Ok(11) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c11: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(11, Reg(8), value) { return exit; }
            break 'c11;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(11, FunctionId(20), (Reg(2), 1), (true, Reg(8)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_op(12, BinaryOp::Add, (Reg(1), Reg(8)), true) { return exit; }
    if let Some(exit) = ctx.check_yield(10) { return exit; } state = 10; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(14, IterId(7)) { return exit; }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 16 }; }
    return ctx.return_at(16, Some(Reg(1)));
    }
    return ctx.return_at(17, None);
    }
}

pub(crate) static RESTARTS_U0_F21: Restarts = Restarts::new();

// PHP: A10\traits_recursive (direct form)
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
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    let mut it7 = Iter::new();
    s0_0 = Some(direct::copy(r0?));
    { let value = ctx.direct_named_native(f, (SymbolId(8), 0), &[s0_0.take()])?; direct::set(&mut r4, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r3, value); }
    'b6: {
    if direct::condition(r4.as_ref()?)? { break 'b6; }
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set(&mut r3, value); }
    }
    { let value = direct::take(&mut r3)?; direct::set(&mut r1, value); }
    direct::clear(&mut r4);
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r6, value); }
    direct::iter_start(&mut it7, r6.as_ref()?)?;
    'b14: {
    'l10: loop {
    if !direct::iter_next(&mut it7, &mut r2)? { break 'b14; }
    if RESTARTS_U0_F21.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>)?; let value = fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r2.as_ref()?))?; direct::set(&mut r8, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r8.as_ref()?)?; direct::set(&mut r1, value); }
    direct::clear(&mut r8);
    continue 'l10;
    break 'l10; }
    }
    direct::iter_end(&mut it7);
    direct::clear(&mut r6);
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\has_method
pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F22.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(5, &RESTARTS_U0_F22, fast_u0_f22_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f22::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_call(0, SymbolId(10)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(2, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(3, Reg(2)) { return exit; }
    }
    return ctx.return_at(4, Some(Reg(2)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F22: Restarts = Restarts::new();

// PHP: A10\has_method (direct form)
#[inline]
pub fn fast_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F22.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F22.give_up(); return None; }
    let value = fast_u0_f22_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F22.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f22_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    let mut s0_1: Option<Value> = None;
    s0_0 = Some(direct::copy(r0?));
    s0_1 = Some(direct::copy(r1?));
    { let value = ctx.direct_named_native(f, (SymbolId(10), 0), &[s0_0.take(), s0_1.take()])?; direct::set(&mut r2, value); }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A10\object_id
pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F23.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F23, fast_u0_f23_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f23::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::ObjectId, Reg(1), Reg(0)) { return exit; }
    break 'b6;
    }
    match ctx.init_call(3, SymbolId(11)) {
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

pub(crate) static RESTARTS_U0_F23: Restarts = Restarts::new();

// PHP: A10\object_id (direct form)
#[inline]
pub fn fast_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F23.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F23.give_up(); return None; }
    let value = fast_u0_f23_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F23.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f23_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::builtin(BuiltinUnary::ObjectId, r0?)?; direct::set(&mut r1, value); }
    'b6: {
    break 'b6;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\class_of
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F24.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F24, fast_u0_f24_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f24::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::GetClass, Reg(1), Reg(0)) { return exit; }
    break 'b6;
    }
    match ctx.init_call(3, SymbolId(12)) {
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

pub(crate) static RESTARTS_U0_F24: Restarts = Restarts::new();

// PHP: A10\class_of (direct form)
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
    let mut r1: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::builtin(BuiltinUnary::GetClass, r0?)?; direct::set(&mut r1, value); }
    'b6: {
    break 'b6;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\nullish
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F25.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(7, &RESTARTS_U0_F25, fast_u0_f25_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f25::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if let Err(exit) = ctx.builtin_unary(1, BuiltinUnary::TypeCheck(TypeMask(1)), Reg(1), Reg(0)) { return exit; }
    break 'b6;
    }
    match ctx.init_call(3, SymbolId(13)) {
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

pub(crate) static RESTARTS_U0_F25: Restarts = Restarts::new();

// PHP: A10\nullish (direct form)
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
    let mut r1: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = Value::Bool(direct::type_check(TypeMask(1), r0?)?); direct::set(&mut r1, value); }
    'b6: {
    break 'b6;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\keys_of
pub fn phera_aot_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F26.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(8, &RESTARTS_U0_F26, fast_u0_f26_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f26::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(1, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(15), (Reg(2), 1), Reg(1), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.call_prepared(6, Reg(1)) { return exit; }
    }
    return ctx.return_at(7, Some(Reg(1)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F26: Restarts = Restarts::new();

// PHP: A10\keys_of (direct form)
#[inline]
pub fn fast_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F26.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F26.give_up(); return None; }
    let value = fast_u0_f26_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F26.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f26_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::copy(r0?); direct::set(&mut r2, value); }
    { let value = ctx.direct_native(f, SymbolId(15), &[r2.take()])?; direct::set(&mut r1, value); }
    'b7: {
    break 'b7;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\shout
pub fn phera_aot_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F27.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(8, &RESTARTS_U0_F27, fast_u0_f27_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f27::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.guard_builtin(0) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(1, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(17), (Reg(2), 1), Reg(1), CallResult::Used) { return exit; }
    }
    break 'b7;
    }
    match ctx.init_call(4, SymbolId(16)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(5, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(6, Reg(1)) { return exit; }
    }
    return ctx.return_at(7, Some(Reg(1)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F27: Restarts = Restarts::new();

// PHP: A10\shout (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = direct::copy(r0?); direct::set(&mut r2, value); }
    { let value = ctx.direct_native(f, SymbolId(17), &[r2.take()])?; direct::set(&mut r1, value); }
    'b7: {
    break 'b7;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\seen
pub fn phera_aot_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F28.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(14, &RESTARTS_U0_F28, fast_u0_f28_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f28::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(14, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b14: {    'b11: {    'b10: {    'b9: {    'b8: {    'b7: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        14 => break 'b14,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.call_method_at(0, MethodSiteId(0), Reg(2)) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(35)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(2, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(3, Reg(2)) { return exit; }
    }
    match ctx.is_truthy(4, Reg(2)) {
        Ok(false) => { break 'b11; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 6 }; }
    match ctx.call_method_at(6, MethodSiteId(1), Reg(3)) {
        Ok(7) => {}
        Ok(10) => { break 'b10; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(7, Reg(0), NameId(36)) {
        Ok(8) => {}
        Ok(9) => { break 'b9; }
        Ok(10) => { break 'b10; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(8, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(9, Reg(3)) { return exit; }
    }
    return ctx.return_at(10, Some(Reg(3)));
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.load_const(12, Reg(4), ConstId(12)) { return exit; }
    return ctx.return_at(13, Some(Reg(4)));
    }
    return ctx.return_at(14, None);
}

pub(crate) static RESTARTS_U0_F28: Restarts = Restarts::new();

// PHP: A10\seen (direct form)
#[inline]
pub fn fast_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F28.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F28.give_up(); return None; }
    let value = fast_u0_f28_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F28.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f28_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    'b4: {
    { let value = ctx.direct_native_method(f, MethodSiteId(0), r0?, &[Some(direct::copy(r1?))])?; direct::set(&mut r2, value); }
    break 'b4;
    }
    'b11: {
    if !(direct::condition(r2.as_ref()?)?) { break 'b11; }
    direct::clear(&mut r2);
    'b10: {
    { let value = ctx.direct_native_method(f, MethodSiteId(1), r0?, &[Some(direct::copy(r1?))])?; direct::set(&mut r3, value); }
    break 'b10;
    }
    return Some(direct::take(&mut r3)?);
    }
    direct::clear(&mut r2);
    return Some(ctx.direct_const(f, ConstId(12))?);
    return None;
}

// PHP: A10\stored
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F29.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(5, &RESTARTS_U0_F29, fast_u0_f29_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f29::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.call_method_at(0, MethodSiteId(0), Reg(2)) {
        Ok(1) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(36)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(2, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(3, Reg(2)) { return exit; }
    }
    return ctx.return_at(4, Some(Reg(2)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F29: Restarts = Restarts::new();

// PHP: A10\stored (direct form)
#[inline]
pub fn fast_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F29.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F29.give_up(); return None; }
    let value = fast_u0_f29_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F29.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f29_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    'b4: {
    { let value = ctx.direct_native_method(f, MethodSiteId(0), r0?, &[Some(direct::copy(r1?))])?; direct::set(&mut r2, value); }
    break 'b4;
    }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A10\year_of
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F30.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(6, &RESTARTS_U0_F30, fast_u0_f30_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f30::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(13)) { return exit; }
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f10::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f10::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(1, Reg(1), value) { return exit; }
            break 'b5;
        }
    }
    match ctx.call_method_known(1, MethodSiteId(0), Reg(1), phera_aot_u0_f10::<G>) {
        Ok(2) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(2, Reg(0), NameId(4)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(3, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(4, Reg(1), phera_aot_u0_f10::<G>) { return exit; }
    }
    return ctx.return_at(5, Some(Reg(1)));
    }
    return ctx.return_at(6, None);
}

pub(crate) static RESTARTS_U0_F30: Restarts = Restarts::new();

// PHP: A10\year_of (direct form)
#[inline]
pub fn fast_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F30.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F30.give_up(); return None; }
    let value = fast_u0_f30_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F30.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f30_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(13))?; direct::set(&mut r1, value); }
    'b5: {
    if RESTARTS_U0_F10.off() { return None; }
    { let receiver = r0?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f10::<false>)?; let value = fast_u0_f10::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r1.as_ref()?))?; direct::set(&mut r1, value); }
    break 'b5;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\n_of
pub fn phera_aot_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F31.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F31, fast_u0_f31_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f31::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f4::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f4::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(1), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(1), phera_aot_u0_f4::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(0)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f4::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F31: Restarts = Restarts::new();

// PHP: A10\n_of (direct form)
#[inline]
pub fn fast_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F31.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F31.give_up(); return None; }
    let value = fast_u0_f31_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F31.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f31_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    'b3: {
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r0?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r1, value); }
    break 'b3;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\label_of
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F32.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(4, &RESTARTS_U0_F32, fast_u0_f32_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f32::<G>(ctx, f, this.get(), called, depth, l0.get());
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
    if !G && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f5::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f5::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(1), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(1), phera_aot_u0_f5::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(1)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f5::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F32: Restarts = Restarts::new();

// PHP: A10\label_of (direct form)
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
    let mut r1: Option<Value> = None;
    'b3: {
    if RESTARTS_U0_F5.off() { return None; }
    { let receiver = r0?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f5::<false>)?; let value = fast_u0_f5::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r1, value); }
    break 'b3;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\late_of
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
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(1), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(1), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(2)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f6::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F33: Restarts = Restarts::new();

// PHP: A10\late_of (direct form)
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
    let mut r1: Option<Value> = None;
    'b3: {
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r1, value); }
    break 'b3;
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\extra_of
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F34.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(2, &RESTARTS_U0_F34, fast_u0_f34_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f34::<G>(ctx, f, this.get(), called, depth, l0.get());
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

pub(crate) static RESTARTS_U0_F34: Restarts = Restarts::new();

// PHP: A10\extra_of (direct form)
#[inline]
pub fn fast_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F34.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F34.give_up(); return None; }
    let value = fast_u0_f34_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F34.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f34_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), r0?)?; direct::set(&mut r1, value); }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\drive
pub fn phera_aot_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F35.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(18, &RESTARTS_U0_F35, fast_u0_f35_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f35::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(18, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b18: {    'b16: {    'b13: {    'b9: {    'b7: {    'b5: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        5 => break 'b5,
        7 => break 'b7,
        9 => break 'b9,
        13 => break 'b13,
        16 => break 'b16,
        18 => break 'b18,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    break 'b16;
    }
    if let Err(exit) = ctx.move_reg(3, Reg(6), Reg(0)) { return exit; }
    if let Err(exit) = ctx.iter_start(4, IterId(7), Reg(6)) { return exit; }
    }
    match ctx.iter_next(5, IterId(7), Reg(4), Target(13)) {
        Ok(6) => {}
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c6: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(6, Reg(8), value) { return exit; }
            break 'c6;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(6, FunctionId(30), (Reg(4), 1), (true, Reg(8)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if ctx.load_int(Reg(12), 3i64) { return CompiledExit::Destructors { ip: 8 }; }
    'c8: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(12));
            if let Err(exit) = ctx.direct_result(8, Reg(9), value) { return exit; }
            break 'c8;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(8, FunctionId(10), (Reg(12), 1), (false, Reg(9)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(9, BinaryOp::Add, Reg(8), Reg(8), Reg(9)) { return exit; }
    if let Err(exit) = ctx.assign_op(10, BinaryOp::Add, (Reg(2), Reg(8)), true) { return exit; }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(13, IterId(7)) { return exit; }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.inc_dec_local(15, IncDec::PostIncrement, Reg(10), Reg(3)) { return exit; }
    }
    match ctx.compare_branch(16, BinaryOp::Less, Reg(3), Reg(1)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(17, Some(Reg(2)));
    }
    return ctx.return_at(18, None);
    }
}

pub(crate) static RESTARTS_U0_F35: Restarts = Restarts::new();

// PHP: A10\drive (direct form)
#[inline]
pub fn fast_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F35.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F35.give_up(); return None; }
    let value = fast_u0_f35_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F35.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f35_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    let mut r1: Option<&Value> = a1;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut r10: Option<Value> = None;
    let mut r12: Option<Value> = None;
    let mut it7 = Iter::new();
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip16 = false;
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    { let value = Value::Int(0i64); direct::set(&mut r3, value); }
    skip16 = true;
    'l3: loop {
    'b16: {
    if skip16 { skip16 = false; break 'b16; }
    { let value = direct::copy(r0?); direct::set(&mut r6, value); }
    direct::iter_start(&mut it7, r6.as_ref()?)?;
    'b13: {
    'l5: loop {
    if !direct::iter_next(&mut it7, &mut r4)? { break 'b13; }
    if RESTARTS_U0_F31.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>)?; let value = fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r4.as_ref()?))?; direct::set(&mut r8, value); }
    { let value = Value::Int(3i64); direct::set(&mut r12, value); }
    if RESTARTS_U0_F11.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>)?; let value = fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r12.as_ref()?))?; direct::clear(&mut r12); direct::set(&mut r9, value); }
    { let value = direct::binary(BinaryOp::Add, r8.as_ref()?, r9.as_ref()?)?; direct::set(&mut r8, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r8.as_ref()?)?; direct::set(&mut r2, value); }
    direct::clear(&mut r8);
    direct::clear(&mut r9);
    continue 'l5;
    break 'l5; }
    }
    direct::iter_end(&mut it7);
    direct::clear(&mut r6);
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r3)?; direct::set(&mut r10, value); }
    }
    if direct::holds(BinaryOp::Less, r3.as_ref()?, r1?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take(&mut r2)?);
    return None;
}

// PHP: A10\run
pub fn phera_aot_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b626: {    'b624: {    'b623: {    'b621: {    'b618: {    'b617: {    'b616: {    'b615: {    'b613: {    'b610: {    'b608: {    'b606: {    'b605: {    'b604: {    'b602: {    'b600: {    'b599: {    'b598: {    'b595: {    'b593: {    'b592: {    'b591: {    'b588: {    'b587: {    'b586: {    'b585: {    'b583: {    'b580: {    'b579: {    'b578: {    'b577: {    'b575: {    'b572: {    'b570: {    'b568: {    'b567: {    'b566: {    'b565: {    'b563: {    'b560: {    'b559: {    'b558: {    'b557: {    'b555: {    'b552: {    'b551: {    'b550: {    'b549: {    'b548: {    'b544: {    'b541: {    'b539: {    'b536: {    'b535: {    'b534: {    'b533: {    'b531: {    'b528: {    'b527: {    'b526: {    'b525: {    'b523: {    'b520: {    'b519: {    'b517: {    'b515: {    'b514: {    'b512: {    'b509: {    'b508: {    'b504: {    'b502: {    'b498: {    'b496: {    'b493: {    'b492: {    'b490: {    'b487: {    'b486: {    'b484: {    'b482: {    'b476: {    'b474: {    'b473: {    'b470: {    'b468: {    'b467: {    'b464: {    'b462: {    'b461: {    'b458: {    'b456: {    'b455: {    'b452: {    'b450: {    'b447: {    'b446: {    'b444: {    'b441: {    'b440: {    'b439: {    'b435: {    'b433: {    'b432: {    'b431: {    'b430: {    'b429: {    'b427: {    'b425: {    'b424: {    'b423: {    'b422: {    'b421: {    'b420: {    'b419: {    'b417: {    'b414: {    'b413: {    'b412: {    'b411: {    'b409: {    'b406: {    'b405: {    'b404: {    'b403: {    'b402: {    'b398: {    'b395: {    'b393: {    'b389: {    'b387: {    'b384: {    'b383: {    'b379: {    'b376: {    'b375: {    'b371: {    'b368: {    'b367: {    'b364: {    'b361: {    'b360: {    'b356: {    'b354: {    'b353: {    'b351: {    'b349: {    'b348: {    'b346: {    'b345: {    'b343: {    'b340: {    'b339: {    'b337: {    'b336: {    'b333: {    'b330: {    'b329: {    'b326: {    'b322: {    'b321: {    'b317: {    'b316: {    'b315: {    'b314: {    'b311: {    'b310: {    'b308: {    'b307: {    'b305: {    'b304: {    'b302: {    'b300: {    'b299: {    'b298: {    'b297: {    'b296: {    'b294: {    'b291: {    'b290: {    'b289: {    'b288: {    'b287: {    'b283: {    'b280: {    'b278: {    'b275: {    'b272: {    'b271: {    'b269: {    'b268: {    'b267: {    'b266: {    'b265: {    'b264: {    'b263: {    'b258: {    'b255: {    'b254: {    'b252: {    'b251: {    'b250: {    'b249: {    'b248: {    'b247: {    'b246: {    'b241: {    'b239: {    'b237: {    'b234: {    'b231: {    'b228: {    'b227: {    'b226: {    'b225: {    'b223: {    'b221: {    'b217: {    'b213: {    'b211: {    'b210: {    'b209: {    'b207: {    'b204: {    'b203: {    'b201: {    'b200: {    'b199: {    'b198: {    'b197: {    'b196: {    'b195: {    'b190: {    'b187: {    'b186: {    'b184: {    'b183: {    'b182: {    'b181: {    'b180: {    'b179: {    'b178: {    'b173: {    'b170: {    'b169: {    'b167: {    'b165: {    'b164: {    'b163: {    'b162: {    'b161: {    'b160: {    'b159: {    'b158: {    'b157: {    'b154: {    'b150: {    'b147: {    'b146: {    'b143: {    'b140: {    'b139: {    'b135: {    'b132: {    'b131: {    'b127: {    'b124: {    'b123: {    'b119: {    'b116: {    'b115: {    'b110: {    'b107: {    'b106: {    'b101: {    'b99: {    'b96: {    'b93: {    'b92: {    'b91: {    'b89: {    'b87: {    'b83: {    'b79: {    'b75: {    'b74: {    'b73: {    'b72: {    'b70: {    'b68: {    'b65: {    'b60: {    'b57: {    'b56: {    'b54: {    'b52: {    'b48: {    'b42: {    'b41: {    'b40: {    'b39: {    'b37: {    'b35: {    'b32: {    'b31: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b14: {    'b11: {    'b10: {    'b8: {    'b4: {    'b2: {    'b1: {    'b0: {
    match state {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        4 => break 'b4,
        8 => break 'b8,
        10 => break 'b10,
        11 => break 'b11,
        14 => break 'b14,
        17 => break 'b17,
        18 => break 'b18,
        21 => break 'b21,
        24 => break 'b24,
        25 => break 'b25,
        28 => break 'b28,
        31 => break 'b31,
        32 => break 'b32,
        35 => break 'b35,
        37 => break 'b37,
        39 => break 'b39,
        40 => break 'b40,
        41 => break 'b41,
        42 => break 'b42,
        48 => break 'b48,
        52 => break 'b52,
        54 => break 'b54,
        56 => break 'b56,
        57 => break 'b57,
        60 => break 'b60,
        65 => break 'b65,
        68 => break 'b68,
        70 => break 'b70,
        72 => break 'b72,
        73 => break 'b73,
        74 => break 'b74,
        75 => break 'b75,
        79 => break 'b79,
        83 => break 'b83,
        87 => break 'b87,
        89 => break 'b89,
        91 => break 'b91,
        92 => break 'b92,
        93 => break 'b93,
        96 => break 'b96,
        99 => break 'b99,
        101 => break 'b101,
        106 => break 'b106,
        107 => break 'b107,
        110 => break 'b110,
        115 => break 'b115,
        116 => break 'b116,
        119 => break 'b119,
        123 => break 'b123,
        124 => break 'b124,
        127 => break 'b127,
        131 => break 'b131,
        132 => break 'b132,
        135 => break 'b135,
        139 => break 'b139,
        140 => break 'b140,
        143 => break 'b143,
        146 => break 'b146,
        147 => break 'b147,
        150 => break 'b150,
        154 => break 'b154,
        157 => break 'b157,
        158 => break 'b158,
        159 => break 'b159,
        160 => break 'b160,
        161 => break 'b161,
        162 => break 'b162,
        163 => break 'b163,
        164 => break 'b164,
        165 => break 'b165,
        167 => break 'b167,
        169 => break 'b169,
        170 => break 'b170,
        173 => break 'b173,
        178 => break 'b178,
        179 => break 'b179,
        180 => break 'b180,
        181 => break 'b181,
        182 => break 'b182,
        183 => break 'b183,
        184 => break 'b184,
        186 => break 'b186,
        187 => break 'b187,
        190 => break 'b190,
        195 => break 'b195,
        196 => break 'b196,
        197 => break 'b197,
        198 => break 'b198,
        199 => break 'b199,
        200 => break 'b200,
        201 => break 'b201,
        203 => break 'b203,
        204 => break 'b204,
        207 => break 'b207,
        209 => break 'b209,
        210 => break 'b210,
        211 => break 'b211,
        213 => break 'b213,
        217 => break 'b217,
        221 => break 'b221,
        223 => break 'b223,
        225 => break 'b225,
        226 => break 'b226,
        227 => break 'b227,
        228 => break 'b228,
        231 => break 'b231,
        234 => break 'b234,
        237 => break 'b237,
        239 => break 'b239,
        241 => break 'b241,
        246 => break 'b246,
        247 => break 'b247,
        248 => break 'b248,
        249 => break 'b249,
        250 => break 'b250,
        251 => break 'b251,
        252 => break 'b252,
        254 => break 'b254,
        255 => break 'b255,
        258 => break 'b258,
        263 => break 'b263,
        264 => break 'b264,
        265 => break 'b265,
        266 => break 'b266,
        267 => break 'b267,
        268 => break 'b268,
        269 => break 'b269,
        271 => break 'b271,
        272 => break 'b272,
        275 => break 'b275,
        278 => break 'b278,
        280 => break 'b280,
        283 => break 'b283,
        287 => break 'b287,
        288 => break 'b288,
        289 => break 'b289,
        290 => break 'b290,
        291 => break 'b291,
        294 => break 'b294,
        296 => break 'b296,
        297 => break 'b297,
        298 => break 'b298,
        299 => break 'b299,
        300 => break 'b300,
        302 => break 'b302,
        304 => break 'b304,
        305 => break 'b305,
        307 => break 'b307,
        308 => break 'b308,
        310 => break 'b310,
        311 => break 'b311,
        314 => break 'b314,
        315 => break 'b315,
        316 => break 'b316,
        317 => break 'b317,
        321 => break 'b321,
        322 => break 'b322,
        326 => break 'b326,
        329 => break 'b329,
        330 => break 'b330,
        333 => break 'b333,
        336 => break 'b336,
        337 => break 'b337,
        339 => break 'b339,
        340 => break 'b340,
        343 => break 'b343,
        345 => break 'b345,
        346 => break 'b346,
        348 => break 'b348,
        349 => break 'b349,
        351 => break 'b351,
        353 => break 'b353,
        354 => break 'b354,
        356 => break 'b356,
        360 => break 'b360,
        361 => break 'b361,
        364 => break 'b364,
        367 => break 'b367,
        368 => break 'b368,
        371 => break 'b371,
        375 => break 'b375,
        376 => break 'b376,
        379 => break 'b379,
        383 => break 'b383,
        384 => break 'b384,
        387 => break 'b387,
        389 => break 'b389,
        393 => break 'b393,
        395 => break 'b395,
        398 => break 'b398,
        402 => break 'b402,
        403 => break 'b403,
        404 => break 'b404,
        405 => break 'b405,
        406 => break 'b406,
        409 => break 'b409,
        411 => break 'b411,
        412 => break 'b412,
        413 => break 'b413,
        414 => break 'b414,
        417 => break 'b417,
        419 => break 'b419,
        420 => break 'b420,
        421 => break 'b421,
        422 => break 'b422,
        423 => break 'b423,
        424 => break 'b424,
        425 => break 'b425,
        427 => break 'b427,
        429 => break 'b429,
        430 => break 'b430,
        431 => break 'b431,
        432 => break 'b432,
        433 => break 'b433,
        435 => break 'b435,
        439 => break 'b439,
        440 => break 'b440,
        441 => break 'b441,
        444 => break 'b444,
        446 => break 'b446,
        447 => break 'b447,
        450 => break 'b450,
        452 => break 'b452,
        455 => break 'b455,
        456 => break 'b456,
        458 => break 'b458,
        461 => break 'b461,
        462 => break 'b462,
        464 => break 'b464,
        467 => break 'b467,
        468 => break 'b468,
        470 => break 'b470,
        473 => break 'b473,
        474 => break 'b474,
        476 => break 'b476,
        482 => break 'b482,
        484 => break 'b484,
        486 => break 'b486,
        487 => break 'b487,
        490 => break 'b490,
        492 => break 'b492,
        493 => break 'b493,
        496 => break 'b496,
        498 => break 'b498,
        502 => break 'b502,
        504 => break 'b504,
        508 => break 'b508,
        509 => break 'b509,
        512 => break 'b512,
        514 => break 'b514,
        515 => break 'b515,
        517 => break 'b517,
        519 => break 'b519,
        520 => break 'b520,
        523 => break 'b523,
        525 => break 'b525,
        526 => break 'b526,
        527 => break 'b527,
        528 => break 'b528,
        531 => break 'b531,
        533 => break 'b533,
        534 => break 'b534,
        535 => break 'b535,
        536 => break 'b536,
        539 => break 'b539,
        541 => break 'b541,
        544 => break 'b544,
        548 => break 'b548,
        549 => break 'b549,
        550 => break 'b550,
        551 => break 'b551,
        552 => break 'b552,
        555 => break 'b555,
        557 => break 'b557,
        558 => break 'b558,
        559 => break 'b559,
        560 => break 'b560,
        563 => break 'b563,
        565 => break 'b565,
        566 => break 'b566,
        567 => break 'b567,
        568 => break 'b568,
        570 => break 'b570,
        572 => break 'b572,
        575 => break 'b575,
        577 => break 'b577,
        578 => break 'b578,
        579 => break 'b579,
        580 => break 'b580,
        583 => break 'b583,
        585 => break 'b585,
        586 => break 'b586,
        587 => break 'b587,
        588 => break 'b588,
        591 => break 'b591,
        592 => break 'b592,
        593 => break 'b593,
        595 => break 'b595,
        598 => break 'b598,
        599 => break 'b599,
        600 => break 'b600,
        602 => break 'b602,
        604 => break 'b604,
        605 => break 'b605,
        606 => break 'b606,
        608 => break 'b608,
        610 => break 'b610,
        613 => break 'b613,
        615 => break 'b615,
        616 => break 'b616,
        617 => break 'b617,
        618 => break 'b618,
        621 => break 'b621,
        623 => break 'b623,
        624 => break 'b624,
        626 => break 'b626,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    match ctx.init_call(0, SymbolId(20)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(1);
    }
    if let Err(exit) = ctx.send_take(2, Reg(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(3, Reg(13)) { return exit; }
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 5 }; }
    if ctx.load_int(Reg(13), 0i64) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.assign_reg(6, Reg(0), Reg(13)) { return exit; }
    break 'b37;
    }
    if ctx.load_int(Reg(55), 10i64) { return CompiledExit::Destructors { ip: 9 }; }
    'c9: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(9, Reg(14), value) { return exit; }
            break 'c9;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(10), (Reg(55), 1), (false, Reg(14)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(10, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.load_const(12, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(13, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 15 }; }
    if ctx.load_int(Reg(55), 0i64) { return CompiledExit::Destructors { ip: 16 }; }
    'c16: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(16, Reg(14), value) { return exit; }
            break 'c16;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(16, FunctionId(10), (Reg(55), 1), (false, Reg(14)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(17, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 22 }; }
    if ctx.load_int(Reg(55), 12345i64) { return CompiledExit::Destructors { ip: 23 }; }
    'c23: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(23, Reg(14), value) { return exit; }
            break 'c23;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(23, FunctionId(11), (Reg(55), 1), (false, Reg(14)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(24, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(27, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 29 }; }
    if ctx.load_int(Reg(55), 1000i64) { return CompiledExit::Destructors { ip: 30 }; }
    'c30: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 1, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(30, Reg(14), value) { return exit; }
            break 'c30;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(30, FunctionId(12), (Reg(55), 1), (false, Reg(14)), phera_aot_u0_f13::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(31, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 33 }; }
    if let Err(exit) = ctx.load_const(33, Reg(14), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(34, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 36 }; }
    if let Err(exit) = ctx.inc_dec_local(36, IncDec::PostIncrement, Reg(15), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(37, BinaryOp::Less, Reg(0), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(8) { return exit; } state = 8; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.init_call(38, SymbolId(23)) {
        Ok(39) => {}
        Ok(40) => { break 'b40; }
        Ok(41) => { break 'b41; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(55), 1i64) { return CompiledExit::Destructors { ip: 40 }; }
    }
    if ctx.load_int(Reg(56), 10i64) { return CompiledExit::Destructors { ip: 41 }; }
    }
    'c41: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(41, Reg(16), value) { return exit; }
            break 'c41;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(41, FunctionId(13), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(42, Reg(16)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(43, Reg(16), SymbolId(25)) { return exit; }
    if ctx.load_int(Reg(17), 2i64) { return CompiledExit::Destructors { ip: 45 }; }
    if let Err(exit) = ctx.binary_op(45, BinaryOp::ShiftRight, Reg(55), Reg(16), Reg(17)) { return exit; }
    if ctx.load_int(Reg(56), 3i64) { return CompiledExit::Destructors { ip: 47 }; }
    'c47: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(47, Reg(16), value) { return exit; }
            break 'c47;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(47, FunctionId(13), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(48, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(49, Reg(55), ConstId(16)) { return exit; }
    if ctx.load_int(Reg(56), 2i64) { return CompiledExit::Destructors { ip: 51 }; }
    'c51: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(51, Reg(16), value) { return exit; }
            break 'c51;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(51, FunctionId(13), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(52, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(53, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 55 }; }
    match ctx.init_call(55, SymbolId(23)) {
        Ok(56) => {}
        Ok(57) => { break 'b57; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_constant(56, Reg(16), SymbolId(25)) { return exit; }
    }
    if ctx.load_int(Reg(17), 5i64) { return CompiledExit::Destructors { ip: 58 }; }
    if let Err(exit) = ctx.binary_op(58, BinaryOp::Subtract, Reg(55), Reg(16), Reg(17)) { return exit; }
    'c59: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(59, Reg(16), value) { return exit; }
            break 'c59;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(59, FunctionId(15), (Reg(55), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(60, Reg(16)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(61, Reg(16), SymbolId(25)) { return exit; }
    if ctx.load_int(Reg(17), 2i64) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.binary_op(63, BinaryOp::Subtract, Reg(55), Reg(16), Reg(17)) { return exit; }
    'c64: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(64, Reg(16), value) { return exit; }
            break 'c64;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(64, FunctionId(15), (Reg(55), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(65, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(66, Reg(55), ConstId(16)) { return exit; }
    'c67: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(67, Reg(16), value) { return exit; }
            break 'c67;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(67, FunctionId(15), (Reg(55), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(68, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(69, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 71 }; }
    match ctx.init_call(71, SymbolId(23)) {
        Ok(72) => {}
        Ok(73) => { break 'b73; }
        Ok(74) => { break 'b74; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(55), 0i64) { return CompiledExit::Destructors { ip: 73 }; }
    }
    if ctx.load_int(Reg(56), 10i64) { return CompiledExit::Destructors { ip: 74 }; }
    }
    'c74: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(74, Reg(16), value) { return exit; }
            break 'c74;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(74, FunctionId(14), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(75, Reg(16)) { return exit; }
    if ctx.load_int(Reg(55), 5i64) { return CompiledExit::Destructors { ip: 77 }; }
    if ctx.load_int(Reg(56), 1i64) { return CompiledExit::Destructors { ip: 78 }; }
    'c78: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(78, Reg(16), value) { return exit; }
            break 'c78;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(78, FunctionId(14), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(79, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(80, Reg(55), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.load_const(81, Reg(56), ConstId(18)) { return exit; }
    'c82: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(82, Reg(16), value) { return exit; }
            break 'c82;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(82, FunctionId(14), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(83, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(84, Reg(55), ConstId(19)) { return exit; }
    if ctx.load_int(Reg(56), 3i64) { return CompiledExit::Destructors { ip: 86 }; }
    'c86: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(86, Reg(16), value) { return exit; }
            break 'c86;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(86, FunctionId(14), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(87, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(88, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 90 }; }
    match ctx.init_call(90, SymbolId(23)) {
        Ok(91) => {}
        Ok(92) => { break 'b92; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(55), 10i64) { return CompiledExit::Destructors { ip: 92 }; }
    }
    'c92: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(92, Reg(16), value) { return exit; }
            break 'c92;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(92, FunctionId(16), (Reg(55), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(93, Reg(16)) { return exit; }
    if ctx.load_int(Reg(55), 20000i64) { return CompiledExit::Destructors { ip: 95 }; }
    'c95: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(95, Reg(16), value) { return exit; }
            break 'c95;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(95, FunctionId(16), (Reg(55), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(96, Reg(16)) { return exit; }
    if ctx.load_int(Reg(55), 40000i64) { return CompiledExit::Destructors { ip: 98 }; }
    'c98: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(98, Reg(16), value) { return exit; }
            break 'c98;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(98, FunctionId(16), (Reg(55), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(99, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(100, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 102 }; }
    if ctx.load_int(Reg(55), 3i64) { return CompiledExit::Destructors { ip: 103 }; }
    if ctx.load_int(Reg(56), 4i64) { return CompiledExit::Destructors { ip: 104 }; }
    if let Err(exit) = ctx.load_const(104, Reg(57), ConstId(20)) { return exit; }
    'c105: {
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(17), 3, phera_aot_u0_f18::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(57)) else { break 'direct None };
            fast_u0_f18::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result(105, Reg(16), value) { return exit; }
            break 'c105;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(105, FunctionId(17), (Reg(55), 3), (false, Reg(16)), phera_aot_u0_f18::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(106, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 108 }; }
    if let Err(exit) = ctx.load_const(108, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(109, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 111 }; }
    if ctx.load_int(Reg(55), 0i64) { return CompiledExit::Destructors { ip: 112 }; }
    if ctx.load_int(Reg(56), 4i64) { return CompiledExit::Destructors { ip: 113 }; }
    if let Err(exit) = ctx.load_const(113, Reg(57), ConstId(21)) { return exit; }
    'c114: {
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(17), 3, phera_aot_u0_f18::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(57)) else { break 'direct None };
            fast_u0_f18::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result(114, Reg(16), value) { return exit; }
            break 'c114;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(114, FunctionId(17), (Reg(55), 3), (false, Reg(16)), phera_aot_u0_f18::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(115, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 117 }; }
    if let Err(exit) = ctx.load_const(117, Reg(16), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(118, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 120 }; }
    if let Err(exit) = ctx.load_const(120, Reg(55), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.load_const(121, Reg(56), ConstId(11)) { return exit; }
    'c122: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(122, Reg(16), value) { return exit; }
            break 'c122;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(122, FunctionId(18), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(123, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 125 }; }
    if let Err(exit) = ctx.load_const(125, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(126, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 128 }; }
    if let Err(exit) = ctx.load_const(128, Reg(55), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.load_const(129, Reg(56), ConstId(24)) { return exit; }
    'c130: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(130, Reg(16), value) { return exit; }
            break 'c130;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(130, FunctionId(18), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(131, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 133 }; }
    if let Err(exit) = ctx.load_const(133, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(134, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 136 }; }
    if let Err(exit) = ctx.load_const(136, Reg(55), ConstId(25)) { return exit; }
    if let Err(exit) = ctx.load_const(137, Reg(56), ConstId(26)) { return exit; }
    'c138: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(138, Reg(16), value) { return exit; }
            break 'c138;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(138, FunctionId(18), (Reg(55), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(139, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 141 }; }
    if let Err(exit) = ctx.load_const(141, Reg(16), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(142, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 144 }; }
    if let Err(exit) = ctx.load_const(144, Reg(55), ConstId(27)) { return exit; }
    'c145: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(145, Reg(16), value) { return exit; }
            break 'c145;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(145, FunctionId(10), (Reg(55), 1), (false, Reg(16)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(146, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 148 }; }
    if let Err(exit) = ctx.load_const(148, Reg(16), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(149, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 151 }; }
    if ctx.load_int(Reg(16), 0i64) { return CompiledExit::Destructors { ip: 152 }; }
    if let Err(exit) = ctx.assign_reg(152, Reg(0), Reg(16)) { return exit; }
    break 'b241;
    }
    match ctx.guard_builtin(154) {
        Ok(155) => {}
        Ok(161) => { break 'b161; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(155, Reg(55), ConstId(28)) { return exit; }
    match ctx.new_object(156, SymbolId(34)) {
        Ok(157) => {}
        Ok(158) => { break 'b158; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(157, Reg(58), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c158: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(58)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result(158, Reg(56), value) { return exit; }
            break 'c158;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(158, FunctionId(19), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(159, SymbolId(32), (Reg(55), 2), Reg(17), CallResult::Used) { return exit; }
    }
    break 'b169;
    }
    match ctx.init_call(161, SymbolId(31)) {
        Ok(162) => {}
        Ok(163) => { break 'b163; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(162, ConstId(28)) { return exit; }
    }
    match ctx.new_object(163, SymbolId(34)) {
        Ok(164) => {}
        Ok(165) => { break 'b165; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(164, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 166 }; }
    'c166: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(166, Reg(18), value) { return exit; }
            break 'c166;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(166, FunctionId(19), (Reg(55), 1), (false, Reg(18)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(167, Reg(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(168, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(169, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 171 }; }
    if let Err(exit) = ctx.load_const(171, Reg(17), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.echo(172, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 174 }; }
    match ctx.guard_builtin(174) {
        Ok(175) => {}
        Ok(180) => { break 'b180; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(175, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(176, Reg(58), ConstId(30)) { return exit; }
    'c177: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(58)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result(177, Reg(56), value) { return exit; }
            break 'c177;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(177, FunctionId(19), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(178, SymbolId(32), (Reg(55), 2), Reg(17), CallResult::Used) { return exit; }
    }
    break 'b186;
    }
    match ctx.init_call(180, SymbolId(31)) {
        Ok(181) => {}
        Ok(182) => { break 'b182; }
        Ok(183) => { break 'b183; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(181, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(182, Reg(55), ConstId(30)) { return exit; }
    }
    'c183: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(183, Reg(18), value) { return exit; }
            break 'c183;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(183, FunctionId(19), (Reg(55), 1), (false, Reg(18)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(184, Reg(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(185, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(186, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 188 }; }
    if let Err(exit) = ctx.load_const(188, Reg(17), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(189, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 191 }; }
    match ctx.guard_builtin(191) {
        Ok(192) => {}
        Ok(197) => { break 'b197; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(192, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(193, Reg(58), ConstId(31)) { return exit; }
    'c194: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(58)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result(194, Reg(56), value) { return exit; }
            break 'c194;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(194, FunctionId(20), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(195, SymbolId(32), (Reg(55), 2), Reg(17), CallResult::Used) { return exit; }
    }
    break 'b203;
    }
    match ctx.init_call(197, SymbolId(31)) {
        Ok(198) => {}
        Ok(199) => { break 'b199; }
        Ok(200) => { break 'b200; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(198, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(199, Reg(55), ConstId(31)) { return exit; }
    }
    'c200: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(200, Reg(18), value) { return exit; }
            break 'c200;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(200, FunctionId(20), (Reg(55), 1), (false, Reg(18)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(201, Reg(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(202, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(203, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 205 }; }
    if let Err(exit) = ctx.load_const(205, Reg(17), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(206, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 208 }; }
    match ctx.init_call(208, SymbolId(23)) {
        Ok(209) => {}
        Ok(210) => { break 'b210; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(209, SymbolId(34)) {
        Ok(210) => {}
        Ok(211) => { break 'b211; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(210, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(211, Reg(56), ConstId(32)) { return exit; }
    'c212: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(212, Reg(17), value) { return exit; }
            break 'c212;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(212, FunctionId(21), (Reg(55), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(213, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(214, Reg(55), ConstId(30)) { return exit; }
    if let Err(exit) = ctx.load_const(215, Reg(56), ConstId(33)) { return exit; }
    'c216: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(216, Reg(17), value) { return exit; }
            break 'c216;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(216, FunctionId(21), (Reg(55), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(217, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(218, Reg(55), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.load_const(219, Reg(56), ConstId(34)) { return exit; }
    'c220: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(220, Reg(17), value) { return exit; }
            break 'c220;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(220, FunctionId(21), (Reg(55), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(221, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(222, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 224 }; }
    match ctx.init_call(224, SymbolId(23)) {
        Ok(225) => {}
        Ok(226) => { break 'b226; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(225, SymbolId(34)) {
        Ok(226) => {}
        Ok(227) => { break 'b227; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(226, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c227: {
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(23), 1, phera_aot_u0_f24::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f24::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(227, Reg(17), value) { return exit; }
            break 'c227;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(227, FunctionId(23), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f24::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(228, Reg(17)) { return exit; }
    if ctx.load_null(Reg(55)) { return CompiledExit::Destructors { ip: 230 }; }
    'c230: {
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(24), 1, phera_aot_u0_f25::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f25::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(230, Reg(17), value) { return exit; }
            break 'c230;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(230, FunctionId(24), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(231, Reg(17)) { return exit; }
    if ctx.load_int(Reg(55), 0i64) { return CompiledExit::Destructors { ip: 233 }; }
    'c233: {
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(24), 1, phera_aot_u0_f25::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f25::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(233, Reg(17), value) { return exit; }
            break 'c233;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(233, FunctionId(24), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(234, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(235, Reg(55), ConstId(35)) { return exit; }
    'c236: {
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(25), 1, phera_aot_u0_f26::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f26::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(236, Reg(17), value) { return exit; }
            break 'c236;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(236, FunctionId(25), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f26::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(237, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(238, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 240 }; }
    if let Err(exit) = ctx.inc_dec_local(240, IncDec::PostIncrement, Reg(19), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(241, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(154) { return exit; } state = 154; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.guard_builtin(242) {
        Ok(243) => {}
        Ok(248) => { break 'b248; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(243, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(244, Reg(58), ConstId(36)) { return exit; }
    'c245: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(58)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result(245, Reg(56), value) { return exit; }
            break 'c245;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(245, FunctionId(19), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(246, SymbolId(32), (Reg(55), 2), Reg(20), CallResult::Used) { return exit; }
    }
    break 'b254;
    }
    match ctx.init_call(248, SymbolId(31)) {
        Ok(249) => {}
        Ok(250) => { break 'b250; }
        Ok(251) => { break 'b251; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(249, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(250, Reg(55), ConstId(36)) { return exit; }
    }
    'c251: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(251, Reg(21), value) { return exit; }
            break 'c251;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(251, FunctionId(19), (Reg(55), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(252, Reg(21)) { return exit; }
    if let Err(exit) = ctx.call_prepared(253, Reg(20)) { return exit; }
    }
    if let Err(exit) = ctx.echo(254, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 256 }; }
    if let Err(exit) = ctx.load_const(256, Reg(20), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(257, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 259 }; }
    match ctx.guard_builtin(259) {
        Ok(260) => {}
        Ok(265) => { break 'b265; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(260, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(261, Reg(58), ConstId(36)) { return exit; }
    'c262: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(58)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result(262, Reg(56), value) { return exit; }
            break 'c262;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(262, FunctionId(19), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(263, SymbolId(32), (Reg(55), 2), Reg(20), CallResult::Used) { return exit; }
    }
    break 'b271;
    }
    match ctx.init_call(265, SymbolId(31)) {
        Ok(266) => {}
        Ok(267) => { break 'b267; }
        Ok(268) => { break 'b268; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(266, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(267, Reg(55), ConstId(36)) { return exit; }
    }
    'c268: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(268, Reg(21), value) { return exit; }
            break 'c268;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(268, FunctionId(19), (Reg(55), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(269, Reg(21)) { return exit; }
    if let Err(exit) = ctx.call_prepared(270, Reg(20)) { return exit; }
    }
    if let Err(exit) = ctx.echo(271, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 273 }; }
    if let Err(exit) = ctx.load_const(273, Reg(20), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(274, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 276 }; }
    if let Err(exit) = ctx.load_const(276, Reg(55), ConstId(37)) { return exit; }
    'c277: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(277, Reg(21), value) { return exit; }
            break 'c277;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(277, FunctionId(19), (Reg(55), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 279 }; }
    break 'b297;
    }
    if let Err(exit) = ctx.instance_of(280, Reg(21), Reg(20), SymbolId(7)) { return exit; }
    match ctx.is_truthy(281, Reg(21)) {
        Ok(true) => { break 'b283; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b296;
    }
    if let Err(exit) = ctx.assign_take(283, Reg(1), Reg(20)) { return exit; }
    match ctx.guard_builtin(284) {
        Ok(285) => {}
        Ok(287) => { break 'b287; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(285, BuiltinUnary::GetClass, Reg(22), Reg(1)) { return exit; }
    break 'b290;
    }
    match ctx.init_call(287, SymbolId(12)) {
        Ok(288) => {}
        Ok(289) => { break 'b289; }
        Ok(290) => { break 'b290; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(288, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(289, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(290, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 292 }; }
    if let Err(exit) = ctx.load_const(292, Reg(22), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(293, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 295 }; }
    break 'b297;
    }
    return ctx.interpret_at(296);
    }
    match ctx.init_call(297, SymbolId(23)) {
        Ok(298) => {}
        Ok(299) => { break 'b299; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(298, Reg(55), ConstId(38)) { return exit; }
    }
    'c299: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(299, Reg(22), value) { return exit; }
            break 'c299;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(299, FunctionId(19), (Reg(55), 1), (false, Reg(22)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(300, Reg(22)) { return exit; }
    if let Err(exit) = ctx.call_prepared(301, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 303 }; }
    match ctx.new_object(303, SymbolId(39)) {
        Ok(304) => {}
        Ok(305) => { break 'b305; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(304, Reg(22), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(305, Reg(2), Reg(22)) { return exit; }
    match ctx.new_object(306, SymbolId(39)) {
        Ok(307) => {}
        Ok(308) => { break 'b308; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(307, Reg(23), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(308, Reg(3), Reg(23)) { return exit; }
    match ctx.init_call(309, SymbolId(23)) {
        Ok(310) => {}
        Ok(311) => { break 'b311; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c310: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(310, Reg(24), value) { return exit; }
            break 'c310;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(310, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    match ctx.guard_builtin(311) {
        Ok(312) => {}
        Ok(314) => { break 'b314; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(312, BuiltinUnary::ObjectId, Reg(25), Reg(2)) { return exit; }
    break 'b317;
    }
    match ctx.init_call(314, SymbolId(11)) {
        Ok(315) => {}
        Ok(316) => { break 'b316; }
        Ok(317) => { break 'b317; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(315, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(316, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.identical(317, Reg(24), (Reg(24), Reg(25)), false) { return exit; }
    if let Err(exit) = ctx.send_value(318, Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 320 }; }
    'c320: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(320, Reg(24), value) { return exit; }
            break 'c320;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(320, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    'c321: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(321, Reg(25), value) { return exit; }
            break 'c321;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(321, FunctionId(22), (Reg(3), 1), (true, Reg(25)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.identical(322, Reg(24), (Reg(24), Reg(25)), true) { return exit; }
    if let Err(exit) = ctx.send_value(323, Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 325 }; }
    if let Err(exit) = ctx.call_prepared(325, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 327 }; }
    if let Err(exit) = ctx.load_const(327, Reg(55), ConstId(39)) { return exit; }
    'c328: {
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(26), 1, phera_aot_u0_f27::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f27::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(328, Reg(24), value) { return exit; }
            break 'c328;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(328, FunctionId(26), (Reg(55), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(329, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 331 }; }
    if let Err(exit) = ctx.load_const(331, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(332, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 334 }; }
    if let Err(exit) = ctx.load_const(334, Reg(24), ConstId(40)) { return exit; }
    return ctx.interpret_at(335);
    }
    if let Err(exit) = ctx.clear_set(336, phera_bytecode::RegisterSet { first: Reg(24), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(337, Reg(55), ConstId(39)) { return exit; }
    'c338: {
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(26), 1, phera_aot_u0_f27::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f27::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(338, Reg(24), value) { return exit; }
            break 'c338;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(338, FunctionId(26), (Reg(55), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(339, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 341 }; }
    if let Err(exit) = ctx.load_const(341, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(342, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 344 }; }
    match ctx.new_object(344, SymbolId(42)) {
        Ok(345) => {}
        Ok(346) => { break 'b346; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(345, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(346, Reg(4), Reg(24)) { return exit; }
    match ctx.new_object(347, SymbolId(39)) {
        Ok(348) => {}
        Ok(349) => { break 'b349; }
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(26), 5i64) { return CompiledExit::Destructors { ip: 349 }; }
    }
    if let Err(exit) = ctx.send_value(349, Reg(26)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(350, Reg(26), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(351, Reg(5), Reg(26)) { return exit; }
    match ctx.new_object(352, SymbolId(39)) {
        Ok(353) => {}
        Ok(354) => { break 'b354; }
        Ok(356) => { break 'b356; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(27), 6i64) { return CompiledExit::Destructors { ip: 354 }; }
    }
    if let Err(exit) = ctx.send_value(354, Reg(27)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(355, Reg(27), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(356, Reg(6), Reg(27)) { return exit; }
    if let Err(exit) = ctx.load_const(357, Reg(29), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.move_reg(358, Reg(28), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_path(359, PathId(0), Reg(29)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(360, phera_bytecode::RegisterSet { first: Reg(28), others: 1 }) { return exit; }
    }
    if ctx.load_int(Reg(28), 0i64) { return CompiledExit::Destructors { ip: 362 }; }
    if let Err(exit) = ctx.assign_reg(362, Reg(0), Reg(28)) { return exit; }
    break 'b389;
    }
    if let Err(exit) = ctx.move_reg(364, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(365, Reg(56), Reg(5)) { return exit; }
    'c366: {
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(27), 2, phera_aot_u0_f28::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f28::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(366, Reg(29), value) { return exit; }
            break 'c366;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(366, FunctionId(27), (Reg(55), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(367, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 369 }; }
    if let Err(exit) = ctx.load_const(369, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(370, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 372 }; }
    if let Err(exit) = ctx.move_reg(372, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(373, Reg(56), Reg(6)) { return exit; }
    'c374: {
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(27), 2, phera_aot_u0_f28::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f28::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(374, Reg(29), value) { return exit; }
            break 'c374;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(374, FunctionId(27), (Reg(55), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(375, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 377 }; }
    if let Err(exit) = ctx.load_const(377, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(378, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 380 }; }
    if let Err(exit) = ctx.move_reg(380, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(381, Reg(56), Reg(5)) { return exit; }
    'c382: {
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(28), 2, phera_aot_u0_f29::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f29::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(382, Reg(29), value) { return exit; }
            break 'c382;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(382, FunctionId(28), (Reg(55), 2), (false, Reg(29)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(383, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 385 }; }
    if let Err(exit) = ctx.load_const(385, Reg(29), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(386, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 388 }; }
    if let Err(exit) = ctx.inc_dec_local(388, IncDec::PostIncrement, Reg(30), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(389, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(364) { return exit; } state = 364; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(390, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(391, Reg(56), Reg(6)) { return exit; }
    'c392: {
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(28), 2, phera_aot_u0_f29::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f29::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(392, Reg(32), value) { return exit; }
            break 'c392;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(392, FunctionId(28), (Reg(55), 2), (false, Reg(32)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 394 }; }
    break 'b420;
    }
    if let Err(exit) = ctx.instance_of(395, Reg(32), Reg(31), SymbolId(45)) { return exit; }
    match ctx.is_truthy(396, Reg(32)) {
        Ok(true) => { break 'b398; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b419;
    }
    if let Err(exit) = ctx.assign_take(398, Reg(1), Reg(31)) { return exit; }
    match ctx.guard_builtin(399) {
        Ok(400) => {}
        Ok(402) => { break 'b402; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(400, BuiltinUnary::GetClass, Reg(33), Reg(1)) { return exit; }
    break 'b405;
    }
    match ctx.init_call(402, SymbolId(12)) {
        Ok(403) => {}
        Ok(404) => { break 'b404; }
        Ok(405) => { break 'b405; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(403, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(404, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(405, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 407 }; }
    if let Err(exit) = ctx.load_const(407, Reg(33), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(408, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 410 }; }
    match ctx.call_method_at(410, MethodSiteId(0), Reg(33)) {
        Ok(411) => {}
        Ok(413) => { break 'b413; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(411, Reg(1), NameId(47)) {
        Ok(412) => {}
        Ok(413) => { break 'b413; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(412, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(413, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 415 }; }
    if let Err(exit) = ctx.load_const(415, Reg(33), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(416, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 418 }; }
    break 'b420;
    }
    return ctx.interpret_at(419);
    }
    match ctx.new_object(420, SymbolId(46)) {
        Ok(421) => {}
        Ok(422) => { break 'b422; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(421, ConstId(43)) { return exit; }
    }
    match ctx.new_object(422, SymbolId(47)) {
        Ok(423) => {}
        Ok(424) => { break 'b424; }
        Ok(425) => { break 'b425; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(423, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(424, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(425, Reg(33)) { return exit; }
    if let Err(exit) = ctx.call_prepared(426, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(427, Reg(7), Reg(33)) { return exit; }
    match ctx.new_object(428, SymbolId(48)) {
        Ok(429) => {}
        Ok(430) => { break 'b430; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(429, ConstId(45)) { return exit; }
    }
    match ctx.new_object(430, SymbolId(47)) {
        Ok(431) => {}
        Ok(432) => { break 'b432; }
        Ok(433) => { break 'b433; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(431, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(432, Reg(34)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(433, Reg(34)) { return exit; }
    if let Err(exit) = ctx.call_prepared(434, Reg(34)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(435, Reg(8), Reg(34)) { return exit; }
    if ctx.load_int(Reg(35), 0i64) { return CompiledExit::Destructors { ip: 437 }; }
    if let Err(exit) = ctx.assign_reg(437, Reg(0), Reg(35)) { return exit; }
    break 'b452;
    }
    'c439: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(439, Reg(36), value) { return exit; }
            break 'c439;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(439, FunctionId(29), (Reg(7), 1), (true, Reg(36)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(440, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 442 }; }
    if let Err(exit) = ctx.load_const(442, Reg(36), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(443, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 445 }; }
    'c445: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(445, Reg(36), value) { return exit; }
            break 'c445;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(445, FunctionId(29), (Reg(8), 1), (true, Reg(36)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(446, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 448 }; }
    if let Err(exit) = ctx.load_const(448, Reg(36), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(449, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 451 }; }
    if let Err(exit) = ctx.inc_dec_local(451, IncDec::PostIncrement, Reg(37), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(452, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(439) { return exit; } state = 439; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.new_array(453, Reg(38), 4) { return exit; }
    match ctx.new_object(454, SymbolId(39)) {
        Ok(455) => {}
        Ok(456) => { break 'b456; }
        Ok(458) => { break 'b458; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 2i64) { return CompiledExit::Destructors { ip: 456 }; }
    }
    if let Err(exit) = ctx.send_value(456, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(457, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(458, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 460 }; }
    match ctx.new_object(460, SymbolId(34)) {
        Ok(461) => {}
        Ok(462) => { break 'b462; }
        Ok(464) => { break 'b464; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 3i64) { return CompiledExit::Destructors { ip: 462 }; }
    }
    if let Err(exit) = ctx.send_value(462, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(463, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(464, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 466 }; }
    match ctx.new_object(466, SymbolId(39)) {
        Ok(467) => {}
        Ok(468) => { break 'b468; }
        Ok(470) => { break 'b470; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 4i64) { return CompiledExit::Destructors { ip: 468 }; }
    }
    if let Err(exit) = ctx.send_value(468, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(469, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(470, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 472 }; }
    match ctx.new_object(472, SymbolId(34)) {
        Ok(473) => {}
        Ok(474) => { break 'b474; }
        Ok(476) => { break 'b476; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 5i64) { return CompiledExit::Destructors { ip: 474 }; }
    }
    if let Err(exit) = ctx.send_value(474, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(475, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(476, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 478 }; }
    if let Err(exit) = ctx.assign_take(478, Reg(9), Reg(38)) { return exit; }
    if ctx.load_int(Reg(40), 0i64) { return CompiledExit::Destructors { ip: 480 }; }
    if let Err(exit) = ctx.assign_reg(480, Reg(0), Reg(40)) { return exit; }
    break 'b504;
    }
    if let Err(exit) = ctx.move_reg(482, Reg(41), Reg(9)) { return exit; }
    if let Err(exit) = ctx.iter_start(483, IterId(42), Reg(41)) { return exit; }
    }
    match ctx.iter_next(484, IterId(42), Reg(10), Target(498)) {
        Ok(485) => {}
        Ok(498) => { break 'b498; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c485: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(485, Reg(43), value) { return exit; }
            break 'c485;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(485, FunctionId(30), (Reg(10), 1), (true, Reg(43)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(486, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 488 }; }
    if let Err(exit) = ctx.load_const(488, Reg(43), ConstId(46)) { return exit; }
    if let Err(exit) = ctx.echo(489, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 491 }; }
    'c491: {
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(31), 1, phera_aot_u0_f32::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            fast_u0_f32::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(491, Reg(43), value) { return exit; }
            break 'c491;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(491, FunctionId(31), (Reg(10), 1), (true, Reg(43)), phera_aot_u0_f32::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(492, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 494 }; }
    if let Err(exit) = ctx.load_const(494, Reg(43), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(495, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 497 }; }
    if let Some(exit) = ctx.check_yield(484) { return exit; } state = 484; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(498, IterId(42)) { return exit; }
    if ctx.clear_reg(Reg(41)) { return CompiledExit::Destructors { ip: 500 }; }
    if let Err(exit) = ctx.load_const(500, Reg(43), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(501, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 503 }; }
    if let Err(exit) = ctx.inc_dec_local(503, IncDec::PostIncrement, Reg(44), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(504, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(482) { return exit; } state = 482; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(505, Reg(55), Reg(9)) { return exit; }
    if ctx.load_int(Reg(56), 3i64) { return CompiledExit::Destructors { ip: 507 }; }
    'c507: {
    if !G && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(34), 2, phera_aot_u0_f35::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(56)) else { break 'direct None };
            fast_u0_f35::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            ctx.direct_consume(Reg(56));
            if let Err(exit) = ctx.direct_result(507, Reg(45), value) { return exit; }
            break 'c507;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(507, FunctionId(34), (Reg(55), 2), (false, Reg(45)), phera_aot_u0_f35::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(508, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 510 }; }
    if let Err(exit) = ctx.load_const(510, Reg(45), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(511, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 513 }; }
    match ctx.new_object(513, SymbolId(52)) {
        Ok(514) => {}
        Ok(515) => { break 'b515; }
        Ok(517) => { break 'b517; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(45), 9i64) { return CompiledExit::Destructors { ip: 515 }; }
    }
    if let Err(exit) = ctx.send_value(515, Reg(45)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(516, Reg(45), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(517, Reg(11), Reg(45)) { return exit; }
    'c518: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(518, Reg(46), value) { return exit; }
            break 'c518;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(518, FunctionId(30), (Reg(11), 1), (true, Reg(46)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(519, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 521 }; }
    if let Err(exit) = ctx.load_const(521, Reg(46), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(522, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 524 }; }
    match ctx.new_object(524, SymbolId(34)) {
        Ok(525) => {}
        Ok(526) => { break 'b526; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(525, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c526: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(526, Reg(46), value) { return exit; }
            break 'c526;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(526, FunctionId(33), (Reg(55), 1), (false, Reg(46)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(527, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 529 }; }
    if let Err(exit) = ctx.load_const(529, Reg(46), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(530, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 532 }; }
    match ctx.new_object(532, SymbolId(39)) {
        Ok(533) => {}
        Ok(534) => { break 'b534; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(533, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c534: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(534, Reg(47), value) { return exit; }
            break 'c534;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(534, FunctionId(33), (Reg(55), 1), (false, Reg(47)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(535, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 537 }; }
    if let Err(exit) = ctx.load_const(537, Reg(47), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(538, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 540 }; }
    break 'b558;
    }
    if let Err(exit) = ctx.instance_of(541, Reg(47), Reg(46), SymbolId(7)) { return exit; }
    match ctx.is_truthy(542, Reg(47)) {
        Ok(true) => { break 'b544; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b557;
    }
    if let Err(exit) = ctx.assign_take(544, Reg(1), Reg(46)) { return exit; }
    match ctx.guard_builtin(545) {
        Ok(546) => {}
        Ok(548) => { break 'b548; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(546, BuiltinUnary::GetClass, Reg(48), Reg(1)) { return exit; }
    break 'b551;
    }
    match ctx.init_call(548, SymbolId(12)) {
        Ok(549) => {}
        Ok(550) => { break 'b550; }
        Ok(551) => { break 'b551; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(549, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(550, Reg(48)) { return exit; }
    }
    if let Err(exit) = ctx.echo(551, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 553 }; }
    if let Err(exit) = ctx.load_const(553, Reg(48), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(554, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 556 }; }
    break 'b558;
    }
    return ctx.interpret_at(557);
    }
    'c558: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(558, Reg(48), value) { return exit; }
            break 'c558;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(558, FunctionId(33), (Reg(11), 1), (true, Reg(48)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(559, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 561 }; }
    if let Err(exit) = ctx.load_const(561, Reg(48), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(562, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 564 }; }
    match ctx.init_call(564, SymbolId(23)) {
        Ok(565) => {}
        Ok(566) => { break 'b566; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(565, SymbolId(39)) {
        Ok(566) => {}
        Ok(567) => { break 'b567; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(566, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c567: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(55)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(55));
            if let Err(exit) = ctx.direct_result(567, Reg(49), value) { return exit; }
            break 'c567;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(567, FunctionId(32), (Reg(55), 1), (false, Reg(49)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(568, Reg(49)) { return exit; }
    if let Err(exit) = ctx.call_prepared(569, Reg(49)) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 571 }; }
    break 'b586;
    }
    if let Err(exit) = ctx.instance_of(572, Reg(49), Reg(48), SymbolId(45)) { return exit; }
    match ctx.is_truthy(573, Reg(49)) {
        Ok(true) => { break 'b575; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b585;
    }
    if let Err(exit) = ctx.assign_take(575, Reg(1), Reg(48)) { return exit; }
    match ctx.call_method_at(576, MethodSiteId(1), Reg(50)) {
        Ok(577) => {}
        Ok(579) => { break 'b579; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(577, Reg(1), NameId(47)) {
        Ok(578) => {}
        Ok(579) => { break 'b579; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(578, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.echo(579, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 581 }; }
    if let Err(exit) = ctx.load_const(581, Reg(50), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(582, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 584 }; }
    break 'b586;
    }
    return ctx.interpret_at(585);
    }
    match ctx.new_object(586, SymbolId(34)) {
        Ok(587) => {}
        Ok(588) => { break 'b588; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(587, Reg(50), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(588, Reg(12), Reg(50)) { return exit; }
    if ctx.load_null(Reg(51)) { return CompiledExit::Destructors { ip: 590 }; }
    if let Err(exit) = ctx.assign_prop_at(590, (Reg(12), Reg(51)), PathId(1), false) { return exit; }
    }
    match ctx.init_call(591, SymbolId(23)) {
        Ok(592) => {}
        Ok(593) => { break 'b593; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c592: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(592, Reg(51), value) { return exit; }
            break 'c592;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(592, FunctionId(32), (Reg(12), 1), (true, Reg(51)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(593, Reg(51)) { return exit; }
    if let Err(exit) = ctx.call_prepared(594, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 596 }; }
    if ctx.load_int(Reg(51), 3i64) { return CompiledExit::Destructors { ip: 597 }; }
    if let Err(exit) = ctx.assign_prop_at(597, (Reg(12), Reg(51)), PathId(2), false) { return exit; }
    }
    match ctx.init_call(598, SymbolId(23)) {
        Ok(599) => {}
        Ok(600) => { break 'b600; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c599: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(599, Reg(51), value) { return exit; }
            break 'c599;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(599, FunctionId(32), (Reg(12), 1), (true, Reg(51)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(600, Reg(51)) { return exit; }
    if let Err(exit) = ctx.call_prepared(601, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 603 }; }
    if let Err(exit) = ctx.unset_path(603, PathId(3)) { return exit; }
    }
    match ctx.init_call(604, SymbolId(23)) {
        Ok(605) => {}
        Ok(606) => { break 'b606; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c605: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(605, Reg(52), value) { return exit; }
            break 'c605;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(605, FunctionId(30), (Reg(12), 1), (true, Reg(52)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(606, Reg(52)) { return exit; }
    if let Err(exit) = ctx.call_prepared(607, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 609 }; }
    break 'b624;
    }
    if let Err(exit) = ctx.instance_of(610, Reg(52), Reg(51), SymbolId(45)) { return exit; }
    match ctx.is_truthy(611, Reg(52)) {
        Ok(true) => { break 'b613; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b623;
    }
    if let Err(exit) = ctx.assign_take(613, Reg(1), Reg(51)) { return exit; }
    match ctx.call_method_at(614, MethodSiteId(2), Reg(53)) {
        Ok(615) => {}
        Ok(617) => { break 'b617; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(615, Reg(1), NameId(47)) {
        Ok(616) => {}
        Ok(617) => { break 'b617; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(616, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.echo(617, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 619 }; }
    if let Err(exit) = ctx.load_const(619, Reg(53), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(620, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 622 }; }
    break 'b624;
    }
    return ctx.interpret_at(623);
    }
    if let Err(exit) = ctx.load_const(624, Reg(53), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(625, Reg(53)) { return exit; }
    }
    return ctx.return_at(626, None);
    }
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (3, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>, &RESTARTS_U0_F3).leaf()),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>, &RESTARTS_U0_F4).leaf()),
    (5, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>, &RESTARTS_U0_F5).leaf()),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6).leaf()),
    (10, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>, &RESTARTS_U0_F10).leaf()),
    (11, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>, &RESTARTS_U0_F11)),
    (12, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>, &RESTARTS_U0_F12).leaf()),
    (13, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>, &RESTARTS_U0_F13)),
    (14, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>, &RESTARTS_U0_F14)),
    (15, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>, &RESTARTS_U0_F15)),
    (16, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f16::<false>, phera_aot_u0_f16::<true>, &RESTARTS_U0_F16)),
    (17, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f17::<false>, phera_aot_u0_f17::<true>, &RESTARTS_U0_F17)),
    (18, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f18::<false>, phera_aot_u0_f18::<true>, &RESTARTS_U0_F18)),
    (19, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>, &RESTARTS_U0_F19)),
    (20, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>, &RESTARTS_U0_F20).leaf()),
    (21, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>, &RESTARTS_U0_F21)),
    (22, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>, &RESTARTS_U0_F22).leaf()),
    (23, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>, &RESTARTS_U0_F23).leaf()),
    (24, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>, &RESTARTS_U0_F24).leaf()),
    (25, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f25::<false>, phera_aot_u0_f25::<true>, &RESTARTS_U0_F25).leaf()),
    (26, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f26::<false>, phera_aot_u0_f26::<true>, &RESTARTS_U0_F26).leaf()),
    (27, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f27::<false>, phera_aot_u0_f27::<true>, &RESTARTS_U0_F27).leaf()),
    (28, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f28::<false>, phera_aot_u0_f28::<true>, &RESTARTS_U0_F28).leaf()),
    (29, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f29::<false>, phera_aot_u0_f29::<true>, &RESTARTS_U0_F29).leaf()),
    (30, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f30::<false>, phera_aot_u0_f30::<true>, &RESTARTS_U0_F30)),
    (31, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f31::<false>, phera_aot_u0_f31::<true>, &RESTARTS_U0_F31)),
    (32, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f32::<false>, phera_aot_u0_f32::<true>, &RESTARTS_U0_F32)),
    (33, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f33::<false>, phera_aot_u0_f33::<true>, &RESTARTS_U0_F33)),
    (34, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f34::<false>, phera_aot_u0_f34::<true>, &RESTARTS_U0_F34).leaf()),
    (35, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f35::<false>, phera_aot_u0_f35::<true>, &RESTARTS_U0_F35)),
    (36, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f36::<false>, phera_aot_u0_f36::<true>)),
];
