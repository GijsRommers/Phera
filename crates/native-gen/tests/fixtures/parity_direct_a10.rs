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
    'b619: {    'b617: {    'b616: {    'b614: {    'b611: {    'b610: {    'b609: {    'b608: {    'b606: {    'b603: {    'b601: {    'b599: {    'b598: {    'b597: {    'b595: {    'b593: {    'b592: {    'b591: {    'b588: {    'b586: {    'b585: {    'b584: {    'b581: {    'b580: {    'b579: {    'b578: {    'b576: {    'b573: {    'b572: {    'b571: {    'b570: {    'b568: {    'b565: {    'b563: {    'b561: {    'b560: {    'b559: {    'b558: {    'b556: {    'b553: {    'b552: {    'b551: {    'b550: {    'b548: {    'b545: {    'b544: {    'b543: {    'b542: {    'b541: {    'b537: {    'b534: {    'b532: {    'b529: {    'b528: {    'b527: {    'b526: {    'b524: {    'b521: {    'b520: {    'b519: {    'b518: {    'b516: {    'b513: {    'b512: {    'b510: {    'b508: {    'b507: {    'b505: {    'b502: {    'b501: {    'b497: {    'b495: {    'b491: {    'b489: {    'b486: {    'b485: {    'b483: {    'b480: {    'b479: {    'b477: {    'b475: {    'b469: {    'b467: {    'b466: {    'b463: {    'b461: {    'b460: {    'b457: {    'b455: {    'b454: {    'b451: {    'b449: {    'b448: {    'b445: {    'b443: {    'b440: {    'b439: {    'b437: {    'b434: {    'b433: {    'b432: {    'b428: {    'b426: {    'b425: {    'b424: {    'b423: {    'b422: {    'b420: {    'b418: {    'b417: {    'b416: {    'b415: {    'b414: {    'b413: {    'b412: {    'b410: {    'b407: {    'b406: {    'b405: {    'b404: {    'b402: {    'b399: {    'b398: {    'b397: {    'b396: {    'b395: {    'b391: {    'b388: {    'b386: {    'b382: {    'b380: {    'b377: {    'b376: {    'b372: {    'b369: {    'b368: {    'b364: {    'b361: {    'b360: {    'b357: {    'b354: {    'b353: {    'b349: {    'b347: {    'b346: {    'b344: {    'b342: {    'b341: {    'b339: {    'b338: {    'b336: {    'b333: {    'b332: {    'b330: {    'b329: {    'b326: {    'b323: {    'b322: {    'b319: {    'b315: {    'b314: {    'b310: {    'b309: {    'b308: {    'b307: {    'b304: {    'b303: {    'b301: {    'b300: {    'b298: {    'b297: {    'b295: {    'b293: {    'b292: {    'b291: {    'b290: {    'b289: {    'b287: {    'b284: {    'b283: {    'b282: {    'b281: {    'b280: {    'b276: {    'b273: {    'b271: {    'b268: {    'b265: {    'b264: {    'b262: {    'b261: {    'b260: {    'b259: {    'b258: {    'b257: {    'b256: {    'b251: {    'b248: {    'b247: {    'b245: {    'b244: {    'b243: {    'b242: {    'b241: {    'b240: {    'b239: {    'b234: {    'b232: {    'b230: {    'b227: {    'b224: {    'b221: {    'b220: {    'b219: {    'b218: {    'b216: {    'b214: {    'b210: {    'b206: {    'b204: {    'b203: {    'b202: {    'b200: {    'b197: {    'b196: {    'b194: {    'b193: {    'b192: {    'b191: {    'b190: {    'b189: {    'b188: {    'b183: {    'b180: {    'b179: {    'b177: {    'b176: {    'b175: {    'b174: {    'b173: {    'b172: {    'b171: {    'b166: {    'b163: {    'b162: {    'b160: {    'b158: {    'b157: {    'b156: {    'b155: {    'b154: {    'b150: {    'b147: {    'b146: {    'b143: {    'b140: {    'b139: {    'b135: {    'b132: {    'b131: {    'b127: {    'b124: {    'b123: {    'b119: {    'b116: {    'b115: {    'b110: {    'b107: {    'b106: {    'b101: {    'b99: {    'b96: {    'b93: {    'b92: {    'b91: {    'b89: {    'b87: {    'b83: {    'b79: {    'b75: {    'b74: {    'b73: {    'b72: {    'b70: {    'b68: {    'b65: {    'b60: {    'b57: {    'b56: {    'b54: {    'b52: {    'b48: {    'b42: {    'b41: {    'b40: {    'b39: {    'b37: {    'b35: {    'b32: {    'b31: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b14: {    'b11: {    'b10: {    'b8: {    'b4: {    'b2: {    'b1: {    'b0: {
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
        155 => break 'b155,
        156 => break 'b156,
        157 => break 'b157,
        158 => break 'b158,
        160 => break 'b160,
        162 => break 'b162,
        163 => break 'b163,
        166 => break 'b166,
        171 => break 'b171,
        172 => break 'b172,
        173 => break 'b173,
        174 => break 'b174,
        175 => break 'b175,
        176 => break 'b176,
        177 => break 'b177,
        179 => break 'b179,
        180 => break 'b180,
        183 => break 'b183,
        188 => break 'b188,
        189 => break 'b189,
        190 => break 'b190,
        191 => break 'b191,
        192 => break 'b192,
        193 => break 'b193,
        194 => break 'b194,
        196 => break 'b196,
        197 => break 'b197,
        200 => break 'b200,
        202 => break 'b202,
        203 => break 'b203,
        204 => break 'b204,
        206 => break 'b206,
        210 => break 'b210,
        214 => break 'b214,
        216 => break 'b216,
        218 => break 'b218,
        219 => break 'b219,
        220 => break 'b220,
        221 => break 'b221,
        224 => break 'b224,
        227 => break 'b227,
        230 => break 'b230,
        232 => break 'b232,
        234 => break 'b234,
        239 => break 'b239,
        240 => break 'b240,
        241 => break 'b241,
        242 => break 'b242,
        243 => break 'b243,
        244 => break 'b244,
        245 => break 'b245,
        247 => break 'b247,
        248 => break 'b248,
        251 => break 'b251,
        256 => break 'b256,
        257 => break 'b257,
        258 => break 'b258,
        259 => break 'b259,
        260 => break 'b260,
        261 => break 'b261,
        262 => break 'b262,
        264 => break 'b264,
        265 => break 'b265,
        268 => break 'b268,
        271 => break 'b271,
        273 => break 'b273,
        276 => break 'b276,
        280 => break 'b280,
        281 => break 'b281,
        282 => break 'b282,
        283 => break 'b283,
        284 => break 'b284,
        287 => break 'b287,
        289 => break 'b289,
        290 => break 'b290,
        291 => break 'b291,
        292 => break 'b292,
        293 => break 'b293,
        295 => break 'b295,
        297 => break 'b297,
        298 => break 'b298,
        300 => break 'b300,
        301 => break 'b301,
        303 => break 'b303,
        304 => break 'b304,
        307 => break 'b307,
        308 => break 'b308,
        309 => break 'b309,
        310 => break 'b310,
        314 => break 'b314,
        315 => break 'b315,
        319 => break 'b319,
        322 => break 'b322,
        323 => break 'b323,
        326 => break 'b326,
        329 => break 'b329,
        330 => break 'b330,
        332 => break 'b332,
        333 => break 'b333,
        336 => break 'b336,
        338 => break 'b338,
        339 => break 'b339,
        341 => break 'b341,
        342 => break 'b342,
        344 => break 'b344,
        346 => break 'b346,
        347 => break 'b347,
        349 => break 'b349,
        353 => break 'b353,
        354 => break 'b354,
        357 => break 'b357,
        360 => break 'b360,
        361 => break 'b361,
        364 => break 'b364,
        368 => break 'b368,
        369 => break 'b369,
        372 => break 'b372,
        376 => break 'b376,
        377 => break 'b377,
        380 => break 'b380,
        382 => break 'b382,
        386 => break 'b386,
        388 => break 'b388,
        391 => break 'b391,
        395 => break 'b395,
        396 => break 'b396,
        397 => break 'b397,
        398 => break 'b398,
        399 => break 'b399,
        402 => break 'b402,
        404 => break 'b404,
        405 => break 'b405,
        406 => break 'b406,
        407 => break 'b407,
        410 => break 'b410,
        412 => break 'b412,
        413 => break 'b413,
        414 => break 'b414,
        415 => break 'b415,
        416 => break 'b416,
        417 => break 'b417,
        418 => break 'b418,
        420 => break 'b420,
        422 => break 'b422,
        423 => break 'b423,
        424 => break 'b424,
        425 => break 'b425,
        426 => break 'b426,
        428 => break 'b428,
        432 => break 'b432,
        433 => break 'b433,
        434 => break 'b434,
        437 => break 'b437,
        439 => break 'b439,
        440 => break 'b440,
        443 => break 'b443,
        445 => break 'b445,
        448 => break 'b448,
        449 => break 'b449,
        451 => break 'b451,
        454 => break 'b454,
        455 => break 'b455,
        457 => break 'b457,
        460 => break 'b460,
        461 => break 'b461,
        463 => break 'b463,
        466 => break 'b466,
        467 => break 'b467,
        469 => break 'b469,
        475 => break 'b475,
        477 => break 'b477,
        479 => break 'b479,
        480 => break 'b480,
        483 => break 'b483,
        485 => break 'b485,
        486 => break 'b486,
        489 => break 'b489,
        491 => break 'b491,
        495 => break 'b495,
        497 => break 'b497,
        501 => break 'b501,
        502 => break 'b502,
        505 => break 'b505,
        507 => break 'b507,
        508 => break 'b508,
        510 => break 'b510,
        512 => break 'b512,
        513 => break 'b513,
        516 => break 'b516,
        518 => break 'b518,
        519 => break 'b519,
        520 => break 'b520,
        521 => break 'b521,
        524 => break 'b524,
        526 => break 'b526,
        527 => break 'b527,
        528 => break 'b528,
        529 => break 'b529,
        532 => break 'b532,
        534 => break 'b534,
        537 => break 'b537,
        541 => break 'b541,
        542 => break 'b542,
        543 => break 'b543,
        544 => break 'b544,
        545 => break 'b545,
        548 => break 'b548,
        550 => break 'b550,
        551 => break 'b551,
        552 => break 'b552,
        553 => break 'b553,
        556 => break 'b556,
        558 => break 'b558,
        559 => break 'b559,
        560 => break 'b560,
        561 => break 'b561,
        563 => break 'b563,
        565 => break 'b565,
        568 => break 'b568,
        570 => break 'b570,
        571 => break 'b571,
        572 => break 'b572,
        573 => break 'b573,
        576 => break 'b576,
        578 => break 'b578,
        579 => break 'b579,
        580 => break 'b580,
        581 => break 'b581,
        584 => break 'b584,
        585 => break 'b585,
        586 => break 'b586,
        588 => break 'b588,
        591 => break 'b591,
        592 => break 'b592,
        593 => break 'b593,
        595 => break 'b595,
        597 => break 'b597,
        598 => break 'b598,
        599 => break 'b599,
        601 => break 'b601,
        603 => break 'b603,
        606 => break 'b606,
        608 => break 'b608,
        609 => break 'b609,
        610 => break 'b610,
        611 => break 'b611,
        614 => break 'b614,
        616 => break 'b616,
        617 => break 'b617,
        619 => break 'b619,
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
    break 'b234;
    }
    match ctx.init_call(154, SymbolId(31)) {
        Ok(155) => {}
        Ok(156) => { break 'b156; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(155, ConstId(28)) { return exit; }
    }
    match ctx.new_object(156, SymbolId(33)) {
        Ok(157) => {}
        Ok(158) => { break 'b158; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(157, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 159 }; }
    'c159: {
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
            if let Err(exit) = ctx.direct_result(159, Reg(17), value) { return exit; }
            break 'c159;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(159, FunctionId(19), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(160, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(161, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(162, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 164 }; }
    if let Err(exit) = ctx.load_const(164, Reg(17), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.echo(165, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 167 }; }
    match ctx.guard_builtin(167) {
        Ok(168) => {}
        Ok(173) => { break 'b173; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(168, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(169, Reg(58), ConstId(30)) { return exit; }
    'c170: {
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
            if let Err(exit) = ctx.direct_result(170, Reg(56), value) { return exit; }
            break 'c170;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(170, FunctionId(19), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(171, SymbolId(34), (Reg(55), 2), Reg(17), CallResult::Used) { return exit; }
    }
    break 'b179;
    }
    match ctx.init_call(173, SymbolId(31)) {
        Ok(174) => {}
        Ok(175) => { break 'b175; }
        Ok(176) => { break 'b176; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(174, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(175, Reg(55), ConstId(30)) { return exit; }
    }
    'c176: {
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
            if let Err(exit) = ctx.direct_result(176, Reg(18), value) { return exit; }
            break 'c176;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(176, FunctionId(19), (Reg(55), 1), (false, Reg(18)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(177, Reg(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(178, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(179, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 181 }; }
    if let Err(exit) = ctx.load_const(181, Reg(17), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(182, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 184 }; }
    match ctx.guard_builtin(184) {
        Ok(185) => {}
        Ok(190) => { break 'b190; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(185, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(186, Reg(58), ConstId(31)) { return exit; }
    'c187: {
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
            if let Err(exit) = ctx.direct_result(187, Reg(56), value) { return exit; }
            break 'c187;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(187, FunctionId(20), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(188, SymbolId(34), (Reg(55), 2), Reg(17), CallResult::Used) { return exit; }
    }
    break 'b196;
    }
    match ctx.init_call(190, SymbolId(31)) {
        Ok(191) => {}
        Ok(192) => { break 'b192; }
        Ok(193) => { break 'b193; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(191, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(192, Reg(55), ConstId(31)) { return exit; }
    }
    'c193: {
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
            if let Err(exit) = ctx.direct_result(193, Reg(18), value) { return exit; }
            break 'c193;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(193, FunctionId(20), (Reg(55), 1), (false, Reg(18)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(194, Reg(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared(195, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.echo(196, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 198 }; }
    if let Err(exit) = ctx.load_const(198, Reg(17), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(199, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 201 }; }
    match ctx.init_call(201, SymbolId(23)) {
        Ok(202) => {}
        Ok(203) => { break 'b203; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(202, SymbolId(33)) {
        Ok(203) => {}
        Ok(204) => { break 'b204; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(203, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(204, Reg(56), ConstId(32)) { return exit; }
    'c205: {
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
            if let Err(exit) = ctx.direct_result(205, Reg(17), value) { return exit; }
            break 'c205;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(205, FunctionId(21), (Reg(55), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(206, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(207, Reg(55), ConstId(30)) { return exit; }
    if let Err(exit) = ctx.load_const(208, Reg(56), ConstId(33)) { return exit; }
    'c209: {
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
            if let Err(exit) = ctx.direct_result(209, Reg(17), value) { return exit; }
            break 'c209;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(209, FunctionId(21), (Reg(55), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(210, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(211, Reg(55), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.load_const(212, Reg(56), ConstId(34)) { return exit; }
    'c213: {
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
            if let Err(exit) = ctx.direct_result(213, Reg(17), value) { return exit; }
            break 'c213;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(213, FunctionId(21), (Reg(55), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(214, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(215, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 217 }; }
    match ctx.init_call(217, SymbolId(23)) {
        Ok(218) => {}
        Ok(219) => { break 'b219; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(218, SymbolId(33)) {
        Ok(219) => {}
        Ok(220) => { break 'b220; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(219, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c220: {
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
            if let Err(exit) = ctx.direct_result(220, Reg(17), value) { return exit; }
            break 'c220;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(220, FunctionId(23), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f24::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(221, Reg(17)) { return exit; }
    if ctx.load_null(Reg(55)) { return CompiledExit::Destructors { ip: 223 }; }
    'c223: {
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
            if let Err(exit) = ctx.direct_result(223, Reg(17), value) { return exit; }
            break 'c223;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(223, FunctionId(24), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(224, Reg(17)) { return exit; }
    if ctx.load_int(Reg(55), 0i64) { return CompiledExit::Destructors { ip: 226 }; }
    'c226: {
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
            if let Err(exit) = ctx.direct_result(226, Reg(17), value) { return exit; }
            break 'c226;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(226, FunctionId(24), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(227, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(228, Reg(55), ConstId(35)) { return exit; }
    'c229: {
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
            if let Err(exit) = ctx.direct_result(229, Reg(17), value) { return exit; }
            break 'c229;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(229, FunctionId(25), (Reg(55), 1), (false, Reg(17)), phera_aot_u0_f26::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(230, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(231, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 233 }; }
    if let Err(exit) = ctx.inc_dec_local(233, IncDec::PostIncrement, Reg(19), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(234, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(154) { return exit; } state = 154; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.guard_builtin(235) {
        Ok(236) => {}
        Ok(241) => { break 'b241; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(236, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(237, Reg(58), ConstId(36)) { return exit; }
    'c238: {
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
            if let Err(exit) = ctx.direct_result(238, Reg(56), value) { return exit; }
            break 'c238;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(238, FunctionId(19), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(239, SymbolId(34), (Reg(55), 2), Reg(20), CallResult::Used) { return exit; }
    }
    break 'b247;
    }
    match ctx.init_call(241, SymbolId(31)) {
        Ok(242) => {}
        Ok(243) => { break 'b243; }
        Ok(244) => { break 'b244; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(242, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(243, Reg(55), ConstId(36)) { return exit; }
    }
    'c244: {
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
            if let Err(exit) = ctx.direct_result(244, Reg(21), value) { return exit; }
            break 'c244;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(244, FunctionId(19), (Reg(55), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(245, Reg(21)) { return exit; }
    if let Err(exit) = ctx.call_prepared(246, Reg(20)) { return exit; }
    }
    if let Err(exit) = ctx.echo(247, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 249 }; }
    if let Err(exit) = ctx.load_const(249, Reg(20), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(250, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 252 }; }
    match ctx.guard_builtin(252) {
        Ok(253) => {}
        Ok(258) => { break 'b258; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(253, Reg(55), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(254, Reg(58), ConstId(36)) { return exit; }
    'c255: {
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
            if let Err(exit) = ctx.direct_result(255, Reg(56), value) { return exit; }
            break 'c255;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(255, FunctionId(19), (Reg(58), 1), (false, Reg(56)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(256, SymbolId(34), (Reg(55), 2), Reg(20), CallResult::Used) { return exit; }
    }
    break 'b264;
    }
    match ctx.init_call(258, SymbolId(31)) {
        Ok(259) => {}
        Ok(260) => { break 'b260; }
        Ok(261) => { break 'b261; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(259, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(260, Reg(55), ConstId(36)) { return exit; }
    }
    'c261: {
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
            if let Err(exit) = ctx.direct_result(261, Reg(21), value) { return exit; }
            break 'c261;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(261, FunctionId(19), (Reg(55), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(262, Reg(21)) { return exit; }
    if let Err(exit) = ctx.call_prepared(263, Reg(20)) { return exit; }
    }
    if let Err(exit) = ctx.echo(264, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 266 }; }
    if let Err(exit) = ctx.load_const(266, Reg(20), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(267, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 269 }; }
    if let Err(exit) = ctx.load_const(269, Reg(55), ConstId(37)) { return exit; }
    'c270: {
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
            if let Err(exit) = ctx.direct_result(270, Reg(21), value) { return exit; }
            break 'c270;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(270, FunctionId(19), (Reg(55), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 272 }; }
    break 'b290;
    }
    if let Err(exit) = ctx.instance_of(273, Reg(21), Reg(20), SymbolId(7)) { return exit; }
    match ctx.is_truthy(274, Reg(21)) {
        Ok(true) => { break 'b276; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b289;
    }
    if let Err(exit) = ctx.assign_take(276, Reg(1), Reg(20)) { return exit; }
    match ctx.guard_builtin(277) {
        Ok(278) => {}
        Ok(280) => { break 'b280; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(278, BuiltinUnary::GetClass, Reg(22), Reg(1)) { return exit; }
    break 'b283;
    }
    match ctx.init_call(280, SymbolId(12)) {
        Ok(281) => {}
        Ok(282) => { break 'b282; }
        Ok(283) => { break 'b283; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(281, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(282, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(283, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 285 }; }
    if let Err(exit) = ctx.load_const(285, Reg(22), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(286, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 288 }; }
    break 'b290;
    }
    return ctx.interpret_at(289);
    }
    match ctx.init_call(290, SymbolId(23)) {
        Ok(291) => {}
        Ok(292) => { break 'b292; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(291, Reg(55), ConstId(38)) { return exit; }
    }
    'c292: {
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
            if let Err(exit) = ctx.direct_result(292, Reg(22), value) { return exit; }
            break 'c292;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(292, FunctionId(19), (Reg(55), 1), (false, Reg(22)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(293, Reg(22)) { return exit; }
    if let Err(exit) = ctx.call_prepared(294, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 296 }; }
    match ctx.new_object(296, SymbolId(39)) {
        Ok(297) => {}
        Ok(298) => { break 'b298; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(297, Reg(22), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(298, Reg(2), Reg(22)) { return exit; }
    match ctx.new_object(299, SymbolId(39)) {
        Ok(300) => {}
        Ok(301) => { break 'b301; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(300, Reg(23), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(301, Reg(3), Reg(23)) { return exit; }
    match ctx.init_call(302, SymbolId(23)) {
        Ok(303) => {}
        Ok(304) => { break 'b304; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c303: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(303, Reg(24), value) { return exit; }
            break 'c303;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(303, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    match ctx.guard_builtin(304) {
        Ok(305) => {}
        Ok(307) => { break 'b307; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(305, BuiltinUnary::ObjectId, Reg(25), Reg(2)) { return exit; }
    break 'b310;
    }
    match ctx.init_call(307, SymbolId(11)) {
        Ok(308) => {}
        Ok(309) => { break 'b309; }
        Ok(310) => { break 'b310; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(308, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(309, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.identical(310, Reg(24), (Reg(24), Reg(25)), false) { return exit; }
    if let Err(exit) = ctx.send_value(311, Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 313 }; }
    'c313: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(313, Reg(24), value) { return exit; }
            break 'c313;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(313, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    'c314: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(314, Reg(25), value) { return exit; }
            break 'c314;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(314, FunctionId(22), (Reg(3), 1), (true, Reg(25)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.identical(315, Reg(24), (Reg(24), Reg(25)), true) { return exit; }
    if let Err(exit) = ctx.send_value(316, Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 318 }; }
    if let Err(exit) = ctx.call_prepared(318, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 320 }; }
    if let Err(exit) = ctx.load_const(320, Reg(55), ConstId(39)) { return exit; }
    'c321: {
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
            if let Err(exit) = ctx.direct_result(321, Reg(24), value) { return exit; }
            break 'c321;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(321, FunctionId(26), (Reg(55), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(322, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 324 }; }
    if let Err(exit) = ctx.load_const(324, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(325, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 327 }; }
    if let Err(exit) = ctx.load_const(327, Reg(24), ConstId(40)) { return exit; }
    return ctx.interpret_at(328);
    }
    if let Err(exit) = ctx.clear_set(329, phera_bytecode::RegisterSet { first: Reg(24), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(330, Reg(55), ConstId(39)) { return exit; }
    'c331: {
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
            if let Err(exit) = ctx.direct_result(331, Reg(24), value) { return exit; }
            break 'c331;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(331, FunctionId(26), (Reg(55), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(332, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 334 }; }
    if let Err(exit) = ctx.load_const(334, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(335, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 337 }; }
    match ctx.new_object(337, SymbolId(42)) {
        Ok(338) => {}
        Ok(339) => { break 'b339; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(338, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(339, Reg(4), Reg(24)) { return exit; }
    match ctx.new_object(340, SymbolId(39)) {
        Ok(341) => {}
        Ok(342) => { break 'b342; }
        Ok(344) => { break 'b344; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(26), 5i64) { return CompiledExit::Destructors { ip: 342 }; }
    }
    if let Err(exit) = ctx.send_value(342, Reg(26)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(343, Reg(26), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(344, Reg(5), Reg(26)) { return exit; }
    match ctx.new_object(345, SymbolId(39)) {
        Ok(346) => {}
        Ok(347) => { break 'b347; }
        Ok(349) => { break 'b349; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(27), 6i64) { return CompiledExit::Destructors { ip: 347 }; }
    }
    if let Err(exit) = ctx.send_value(347, Reg(27)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(348, Reg(27), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(349, Reg(6), Reg(27)) { return exit; }
    if let Err(exit) = ctx.load_const(350, Reg(29), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.move_reg(351, Reg(28), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_path(352, PathId(0), Reg(29)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(353, phera_bytecode::RegisterSet { first: Reg(28), others: 1 }) { return exit; }
    }
    if ctx.load_int(Reg(28), 0i64) { return CompiledExit::Destructors { ip: 355 }; }
    if let Err(exit) = ctx.assign_reg(355, Reg(0), Reg(28)) { return exit; }
    break 'b382;
    }
    if let Err(exit) = ctx.move_reg(357, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(358, Reg(56), Reg(5)) { return exit; }
    'c359: {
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
            if let Err(exit) = ctx.direct_result(359, Reg(29), value) { return exit; }
            break 'c359;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(359, FunctionId(27), (Reg(55), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(360, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 362 }; }
    if let Err(exit) = ctx.load_const(362, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(363, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 365 }; }
    if let Err(exit) = ctx.move_reg(365, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(366, Reg(56), Reg(6)) { return exit; }
    'c367: {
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
            if let Err(exit) = ctx.direct_result(367, Reg(29), value) { return exit; }
            break 'c367;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(367, FunctionId(27), (Reg(55), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(368, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 370 }; }
    if let Err(exit) = ctx.load_const(370, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(371, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 373 }; }
    if let Err(exit) = ctx.move_reg(373, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(374, Reg(56), Reg(5)) { return exit; }
    'c375: {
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
            if let Err(exit) = ctx.direct_result(375, Reg(29), value) { return exit; }
            break 'c375;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(375, FunctionId(28), (Reg(55), 2), (false, Reg(29)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(376, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 378 }; }
    if let Err(exit) = ctx.load_const(378, Reg(29), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(379, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 381 }; }
    if let Err(exit) = ctx.inc_dec_local(381, IncDec::PostIncrement, Reg(30), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(382, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(357) { return exit; } state = 357; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(383, Reg(55), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(384, Reg(56), Reg(6)) { return exit; }
    'c385: {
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
            if let Err(exit) = ctx.direct_result(385, Reg(32), value) { return exit; }
            break 'c385;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(385, FunctionId(28), (Reg(55), 2), (false, Reg(32)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 387 }; }
    break 'b413;
    }
    if let Err(exit) = ctx.instance_of(388, Reg(32), Reg(31), SymbolId(45)) { return exit; }
    match ctx.is_truthy(389, Reg(32)) {
        Ok(true) => { break 'b391; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b412;
    }
    if let Err(exit) = ctx.assign_take(391, Reg(1), Reg(31)) { return exit; }
    match ctx.guard_builtin(392) {
        Ok(393) => {}
        Ok(395) => { break 'b395; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(393, BuiltinUnary::GetClass, Reg(33), Reg(1)) { return exit; }
    break 'b398;
    }
    match ctx.init_call(395, SymbolId(12)) {
        Ok(396) => {}
        Ok(397) => { break 'b397; }
        Ok(398) => { break 'b398; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(396, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(397, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(398, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 400 }; }
    if let Err(exit) = ctx.load_const(400, Reg(33), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(401, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 403 }; }
    match ctx.call_method_at(403, MethodSiteId(0), Reg(33)) {
        Ok(404) => {}
        Ok(406) => { break 'b406; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(404, Reg(1), NameId(47)) {
        Ok(405) => {}
        Ok(406) => { break 'b406; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(405, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(406, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 408 }; }
    if let Err(exit) = ctx.load_const(408, Reg(33), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(409, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 411 }; }
    break 'b413;
    }
    return ctx.interpret_at(412);
    }
    match ctx.new_object(413, SymbolId(46)) {
        Ok(414) => {}
        Ok(415) => { break 'b415; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(414, ConstId(43)) { return exit; }
    }
    match ctx.new_object(415, SymbolId(47)) {
        Ok(416) => {}
        Ok(417) => { break 'b417; }
        Ok(418) => { break 'b418; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(416, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(417, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(418, Reg(33)) { return exit; }
    if let Err(exit) = ctx.call_prepared(419, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(420, Reg(7), Reg(33)) { return exit; }
    match ctx.new_object(421, SymbolId(48)) {
        Ok(422) => {}
        Ok(423) => { break 'b423; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(422, ConstId(45)) { return exit; }
    }
    match ctx.new_object(423, SymbolId(47)) {
        Ok(424) => {}
        Ok(425) => { break 'b425; }
        Ok(426) => { break 'b426; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(424, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(425, Reg(34)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(426, Reg(34)) { return exit; }
    if let Err(exit) = ctx.call_prepared(427, Reg(34)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(428, Reg(8), Reg(34)) { return exit; }
    if ctx.load_int(Reg(35), 0i64) { return CompiledExit::Destructors { ip: 430 }; }
    if let Err(exit) = ctx.assign_reg(430, Reg(0), Reg(35)) { return exit; }
    break 'b445;
    }
    'c432: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(432, Reg(36), value) { return exit; }
            break 'c432;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(432, FunctionId(29), (Reg(7), 1), (true, Reg(36)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(433, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 435 }; }
    if let Err(exit) = ctx.load_const(435, Reg(36), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(436, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 438 }; }
    'c438: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(438, Reg(36), value) { return exit; }
            break 'c438;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(438, FunctionId(29), (Reg(8), 1), (true, Reg(36)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(439, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 441 }; }
    if let Err(exit) = ctx.load_const(441, Reg(36), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(442, Reg(36)) { return exit; }
    }
    if ctx.clear_reg(Reg(36)) { return CompiledExit::Destructors { ip: 444 }; }
    if let Err(exit) = ctx.inc_dec_local(444, IncDec::PostIncrement, Reg(37), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(445, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(432) { return exit; } state = 432; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.new_array(446, Reg(38), 4) { return exit; }
    match ctx.new_object(447, SymbolId(39)) {
        Ok(448) => {}
        Ok(449) => { break 'b449; }
        Ok(451) => { break 'b451; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 2i64) { return CompiledExit::Destructors { ip: 449 }; }
    }
    if let Err(exit) = ctx.send_value(449, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(450, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(451, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 453 }; }
    match ctx.new_object(453, SymbolId(33)) {
        Ok(454) => {}
        Ok(455) => { break 'b455; }
        Ok(457) => { break 'b457; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 3i64) { return CompiledExit::Destructors { ip: 455 }; }
    }
    if let Err(exit) = ctx.send_value(455, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(456, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(457, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 459 }; }
    match ctx.new_object(459, SymbolId(39)) {
        Ok(460) => {}
        Ok(461) => { break 'b461; }
        Ok(463) => { break 'b463; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 4i64) { return CompiledExit::Destructors { ip: 461 }; }
    }
    if let Err(exit) = ctx.send_value(461, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(462, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(463, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 465 }; }
    match ctx.new_object(465, SymbolId(33)) {
        Ok(466) => {}
        Ok(467) => { break 'b467; }
        Ok(469) => { break 'b469; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(39), 5i64) { return CompiledExit::Destructors { ip: 467 }; }
    }
    if let Err(exit) = ctx.send_value(467, Reg(39)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(468, Reg(39), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(469, Reg(38), Reg(39)) { return exit; }
    if ctx.clear_reg(Reg(39)) { return CompiledExit::Destructors { ip: 471 }; }
    if let Err(exit) = ctx.assign_take(471, Reg(9), Reg(38)) { return exit; }
    if ctx.load_int(Reg(40), 0i64) { return CompiledExit::Destructors { ip: 473 }; }
    if let Err(exit) = ctx.assign_reg(473, Reg(0), Reg(40)) { return exit; }
    break 'b497;
    }
    if let Err(exit) = ctx.move_reg(475, Reg(41), Reg(9)) { return exit; }
    if let Err(exit) = ctx.iter_start(476, IterId(42), Reg(41)) { return exit; }
    }
    match ctx.iter_next(477, IterId(42), Reg(10), Target(491)) {
        Ok(478) => {}
        Ok(491) => { break 'b491; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c478: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(478, Reg(43), value) { return exit; }
            break 'c478;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(478, FunctionId(30), (Reg(10), 1), (true, Reg(43)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(479, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 481 }; }
    if let Err(exit) = ctx.load_const(481, Reg(43), ConstId(46)) { return exit; }
    if let Err(exit) = ctx.echo(482, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 484 }; }
    'c484: {
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(31), 1, phera_aot_u0_f32::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            fast_u0_f32::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(484, Reg(43), value) { return exit; }
            break 'c484;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(484, FunctionId(31), (Reg(10), 1), (true, Reg(43)), phera_aot_u0_f32::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(485, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 487 }; }
    if let Err(exit) = ctx.load_const(487, Reg(43), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(488, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 490 }; }
    if let Some(exit) = ctx.check_yield(477) { return exit; } state = 477; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(491, IterId(42)) { return exit; }
    if ctx.clear_reg(Reg(41)) { return CompiledExit::Destructors { ip: 493 }; }
    if let Err(exit) = ctx.load_const(493, Reg(43), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(494, Reg(43)) { return exit; }
    }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 496 }; }
    if let Err(exit) = ctx.inc_dec_local(496, IncDec::PostIncrement, Reg(44), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(497, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(475) { return exit; } state = 475; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(498, Reg(55), Reg(9)) { return exit; }
    if ctx.load_int(Reg(56), 3i64) { return CompiledExit::Destructors { ip: 500 }; }
    'c500: {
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
            if let Err(exit) = ctx.direct_result(500, Reg(45), value) { return exit; }
            break 'c500;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(500, FunctionId(34), (Reg(55), 2), (false, Reg(45)), phera_aot_u0_f35::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(501, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 503 }; }
    if let Err(exit) = ctx.load_const(503, Reg(45), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(504, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 506 }; }
    match ctx.new_object(506, SymbolId(52)) {
        Ok(507) => {}
        Ok(508) => { break 'b508; }
        Ok(510) => { break 'b510; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(45), 9i64) { return CompiledExit::Destructors { ip: 508 }; }
    }
    if let Err(exit) = ctx.send_value(508, Reg(45)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(509, Reg(45), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(510, Reg(11), Reg(45)) { return exit; }
    'c511: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(511, Reg(46), value) { return exit; }
            break 'c511;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(511, FunctionId(30), (Reg(11), 1), (true, Reg(46)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(512, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 514 }; }
    if let Err(exit) = ctx.load_const(514, Reg(46), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(515, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 517 }; }
    match ctx.new_object(517, SymbolId(33)) {
        Ok(518) => {}
        Ok(519) => { break 'b519; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(518, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c519: {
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
            if let Err(exit) = ctx.direct_result(519, Reg(46), value) { return exit; }
            break 'c519;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(519, FunctionId(33), (Reg(55), 1), (false, Reg(46)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(520, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 522 }; }
    if let Err(exit) = ctx.load_const(522, Reg(46), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(523, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 525 }; }
    match ctx.new_object(525, SymbolId(39)) {
        Ok(526) => {}
        Ok(527) => { break 'b527; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(526, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c527: {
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
            if let Err(exit) = ctx.direct_result(527, Reg(47), value) { return exit; }
            break 'c527;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(527, FunctionId(33), (Reg(55), 1), (false, Reg(47)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(528, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 530 }; }
    if let Err(exit) = ctx.load_const(530, Reg(47), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(531, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 533 }; }
    break 'b551;
    }
    if let Err(exit) = ctx.instance_of(534, Reg(47), Reg(46), SymbolId(7)) { return exit; }
    match ctx.is_truthy(535, Reg(47)) {
        Ok(true) => { break 'b537; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b550;
    }
    if let Err(exit) = ctx.assign_take(537, Reg(1), Reg(46)) { return exit; }
    match ctx.guard_builtin(538) {
        Ok(539) => {}
        Ok(541) => { break 'b541; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(539, BuiltinUnary::GetClass, Reg(48), Reg(1)) { return exit; }
    break 'b544;
    }
    match ctx.init_call(541, SymbolId(12)) {
        Ok(542) => {}
        Ok(543) => { break 'b543; }
        Ok(544) => { break 'b544; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(542, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(543, Reg(48)) { return exit; }
    }
    if let Err(exit) = ctx.echo(544, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 546 }; }
    if let Err(exit) = ctx.load_const(546, Reg(48), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(547, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 549 }; }
    break 'b551;
    }
    return ctx.interpret_at(550);
    }
    'c551: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(551, Reg(48), value) { return exit; }
            break 'c551;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(551, FunctionId(33), (Reg(11), 1), (true, Reg(48)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(552, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 554 }; }
    if let Err(exit) = ctx.load_const(554, Reg(48), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(555, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 557 }; }
    match ctx.init_call(557, SymbolId(23)) {
        Ok(558) => {}
        Ok(559) => { break 'b559; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(558, SymbolId(39)) {
        Ok(559) => {}
        Ok(560) => { break 'b560; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(559, Reg(55), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c560: {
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
            if let Err(exit) = ctx.direct_result(560, Reg(49), value) { return exit; }
            break 'c560;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(560, FunctionId(32), (Reg(55), 1), (false, Reg(49)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(561, Reg(49)) { return exit; }
    if let Err(exit) = ctx.call_prepared(562, Reg(49)) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 564 }; }
    break 'b579;
    }
    if let Err(exit) = ctx.instance_of(565, Reg(49), Reg(48), SymbolId(45)) { return exit; }
    match ctx.is_truthy(566, Reg(49)) {
        Ok(true) => { break 'b568; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b578;
    }
    if let Err(exit) = ctx.assign_take(568, Reg(1), Reg(48)) { return exit; }
    match ctx.call_method_at(569, MethodSiteId(1), Reg(50)) {
        Ok(570) => {}
        Ok(572) => { break 'b572; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(570, Reg(1), NameId(47)) {
        Ok(571) => {}
        Ok(572) => { break 'b572; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(571, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.echo(572, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 574 }; }
    if let Err(exit) = ctx.load_const(574, Reg(50), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(575, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 577 }; }
    break 'b579;
    }
    return ctx.interpret_at(578);
    }
    match ctx.new_object(579, SymbolId(33)) {
        Ok(580) => {}
        Ok(581) => { break 'b581; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(580, Reg(50), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(581, Reg(12), Reg(50)) { return exit; }
    if ctx.load_null(Reg(51)) { return CompiledExit::Destructors { ip: 583 }; }
    if let Err(exit) = ctx.assign_prop_at(583, (Reg(12), Reg(51)), PathId(1), false) { return exit; }
    }
    match ctx.init_call(584, SymbolId(23)) {
        Ok(585) => {}
        Ok(586) => { break 'b586; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c585: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(585, Reg(51), value) { return exit; }
            break 'c585;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(585, FunctionId(32), (Reg(12), 1), (true, Reg(51)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(586, Reg(51)) { return exit; }
    if let Err(exit) = ctx.call_prepared(587, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 589 }; }
    if ctx.load_int(Reg(51), 3i64) { return CompiledExit::Destructors { ip: 590 }; }
    if let Err(exit) = ctx.assign_prop_at(590, (Reg(12), Reg(51)), PathId(2), false) { return exit; }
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
    if let Err(exit) = ctx.unset_path(596, PathId(3)) { return exit; }
    }
    match ctx.init_call(597, SymbolId(23)) {
        Ok(598) => {}
        Ok(599) => { break 'b599; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c598: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(598, Reg(52), value) { return exit; }
            break 'c598;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(598, FunctionId(30), (Reg(12), 1), (true, Reg(52)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(599, Reg(52)) { return exit; }
    if let Err(exit) = ctx.call_prepared(600, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 602 }; }
    break 'b617;
    }
    if let Err(exit) = ctx.instance_of(603, Reg(52), Reg(51), SymbolId(45)) { return exit; }
    match ctx.is_truthy(604, Reg(52)) {
        Ok(true) => { break 'b606; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b616;
    }
    if let Err(exit) = ctx.assign_take(606, Reg(1), Reg(51)) { return exit; }
    match ctx.call_method_at(607, MethodSiteId(2), Reg(53)) {
        Ok(608) => {}
        Ok(610) => { break 'b610; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(608, Reg(1), NameId(47)) {
        Ok(609) => {}
        Ok(610) => { break 'b610; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(609, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.echo(610, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 612 }; }
    if let Err(exit) = ctx.load_const(612, Reg(53), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(613, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 615 }; }
    break 'b617;
    }
    return ctx.interpret_at(616);
    }
    if let Err(exit) = ctx.load_const(617, Reg(53), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(618, Reg(53)) { return exit; }
    }
    return ctx.return_at(619, None);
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
