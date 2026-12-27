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
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 2 }; }
    }
    if let Err(exit) = ctx.assign_prop_at(2, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 4 }; }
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
    'b2: {
    if r0.is_some() { break 'b2; }
    { let value = Value::Int(1i64); direct::set(&mut r0, value); }
    }
    { let object = this?; let v0 = r0.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear(&mut r1);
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
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_2(51, &RESTARTS_U0_F19, fast_u0_f19_body::<G>); }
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
        if let Some(value) = value { return ctx.direct_entered(51, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b51: {    'b49: {    'b48: {    'b47: {    'b44: {    'b42: {    'b41: {    'b39: {    'b36: {    'b35: {    'b34: {    'b33: {    'b29: {    'b28: {    'b27: {    'b20: {    'b17: {    'b15: {    'b14: {    'b13: {    'b9: {    'b7: {    'b6: {    'b5: {    'b0: {
    match state {
        0 => break 'b0,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        17 => break 'b17,
        20 => break 'b20,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        33 => break 'b33,
        34 => break 'b34,
        35 => break 'b35,
        36 => break 'b36,
        39 => break 'b39,
        41 => break 'b41,
        42 => break 'b42,
        44 => break 'b44,
        47 => break 'b47,
        48 => break 'b48,
        49 => break 'b49,
        51 => break 'b51,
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
        Ok(false) => { break 'b14; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.fetch_index_at(11, Reg(6), (Reg(2), Reg(0)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(12, Some(Reg(6)));
    }
    break 'b15;
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 15 }; }
    }
    if ctx.load_int(Reg(8), 0i64) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.assign_reg(16, Reg(3), Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_index_at(17, Reg(10), (Reg(1), Reg(3)), PathId(1), FetchMode::Quiet) { return exit; }
    match ctx.is_null(18, Reg(10)) {
        Ok(false) => { break 'b20; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(10)) { return CompiledExit::Destructors { ip: 20 }; }
    }
    match ctx.compare_branch(20, BinaryOp::Identical, Reg(10), Reg(0)) {
        Ok(false) => { break 'b28; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 22 }; }
    if let Err(exit) = ctx.load_const(22, Reg(9), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(23, Reg(10), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(24, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.concat(25, Reg(9), Reg(9), Reg(3)) { return exit; }
    return ctx.return_at(26, Some(Reg(9)));
    }
    break 'b29;
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 29 }; }
    }
    if let Err(exit) = ctx.inc_dec_local(29, IncDec::PostIncrement, Reg(10), Reg(3)) { return exit; }
    match ctx.guard_builtin(30) {
        Ok(31) => {}
        Ok(33) => { break 'b33; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(31, BuiltinUnary::Count, Reg(12), Reg(1)) { return exit; }
    break 'b36;
    }
    match ctx.init_call(33, SymbolId(6)) {
        Ok(34) => {}
        Ok(35) => { break 'b35; }
        Ok(36) => { break 'b36; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(34, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(35, Reg(12)) { return exit; }
    }
    match ctx.compare_branch(36, BinaryOp::Less, Reg(3), Reg(12)) {
        Ok(true) => { break 'b39; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 38 }; }
    break 'b41;
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 40 }; }
    if let Some(exit) = ctx.check_yield(17) { return exit; } state = 17; continue 'dispatch;
    }
    break 'b49;
    }
    match ctx.instance_of_branch(42, (Reg(7), SymbolId(7)), Target(44), true) {
        Ok(43) => {}
        Ok(44) => { break 'b44; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b48;
    }
    if let Err(exit) = ctx.assign_take(44, Reg(4), Reg(7)) { return exit; }
    if let Err(exit) = ctx.load_const(45, Reg(13), ConstId(9)) { return exit; }
    return ctx.return_at(46, Some(Reg(13)));
    }
    break 'b49;
    }
    return ctx.interpret_at(48);
    }
    if let Err(exit) = ctx.load_const(49, Reg(14), ConstId(10)) { return exit; }
    return ctx.return_at(50, Some(Reg(14)));
    }
    return ctx.return_at(51, None);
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
    'b14: {
    if !(direct::condition(r5.as_ref()?)?) { break 'b14; }
    direct::clear(&mut r5);
    { let value = direct::index(r2.as_ref()?, r0?, FetchMode::Read)?; direct::set(&mut r6, value); }
    return Some(direct::take(&mut r6)?);
    }
    direct::clear(&mut r5);
    { let value = Value::Int(0i64); direct::set(&mut r8, value); }
    { let value = direct::copy(r8.as_ref()?); direct::set(&mut r3, value); }
    'l17: loop {
    { let value = direct::index(r1?, r3.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r10, value); }
    'b20: {
    if !direct::is_null(r10.as_ref()?) { break 'b20; }
    { let value = Value::Null; direct::set(&mut r10, value); }
    }
    'b28: {
    if !direct::holds(BinaryOp::Identical, r10.as_ref()?, r0?)? { break 'b28; }
    direct::clear(&mut r10);
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set(&mut r9, value); }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r10, value); }
    { let value = direct::binary(BinaryOp::Concat, r9.as_ref()?, r10.as_ref()?)?; direct::set(&mut r9, value); }
    { let value = direct::binary(BinaryOp::Concat, r9.as_ref()?, r3.as_ref()?)?; direct::set(&mut r9, value); }
    return Some(direct::take(&mut r9)?);
    }
    direct::clear(&mut r10);
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r3)?; direct::set(&mut r10, value); }
    if !ctx.direct_builtin(f, 30) { return None; }
    { let value = direct::builtin(BuiltinUnary::Count, r1?)?; direct::set(&mut r12, value); }
    'b36: {
    break 'b36;
    }
    'b41: {
    'b39: {
    if direct::holds(BinaryOp::Less, r3.as_ref()?, r12.as_ref()?)? { break 'b39; }
    direct::clear(&mut r12);
    break 'b41;
    }
    direct::clear(&mut r12);
    budget = budget.checked_sub(1)?; continue 'l17;
    }
    break 'l17; }
    'b49: {
    break 'b49;
    }
    return Some(ctx.direct_const(f, ConstId(10))?);
    return None;
}

// PHP: A10\traits_of
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F20.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(6, &RESTARTS_U0_F20, fast_u0_f20_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f20::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(6, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b6: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        6 => break 'b6,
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
    if let Err(exit) = ctx.call_prepared(2, Reg(1)) { return exit; }
    }
    match ctx.is_truthy(3, Reg(1)) {
        Ok(true) => { break 'b5; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(4, Reg(1), ConstId(11)) { return exit; }
    }
    return ctx.return_at(5, Some(Reg(1)));
    }
    return ctx.return_at(6, None);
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
    let mut s0_0: Option<Value> = None;
    s0_0 = Some(direct::copy(r0?));
    { let value = ctx.direct_named_native(f, (SymbolId(8), 0), &[s0_0.take()])?; direct::set(&mut r1, value); }
    'b5: {
    if direct::condition(r1.as_ref()?)? { break 'b5; }
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set(&mut r1, value); }
    }
    return Some(direct::take(&mut r1)?);
    return None;
}

// PHP: A10\traits_recursive
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F21.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(15, &RESTARTS_U0_F21, fast_u0_f21_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f21::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(15, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b15: {    'b12: {    'b10: {    'b8: {    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match state {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        8 => break 'b8,
        10 => break 'b10,
        12 => break 'b12,
        15 => break 'b15,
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
    if let Err(exit) = ctx.call_prepared(2, Reg(3)) { return exit; }
    }
    match ctx.is_truthy(3, Reg(3)) {
        Ok(true) => { break 'b5; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(11)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(5, Reg(1), Reg(3)) { return exit; }
    if let Err(exit) = ctx.move_reg(6, Reg(5), Reg(1)) { return exit; }
    if let Err(exit) = ctx.iter_start(7, IterId(6), Reg(5)) { return exit; }
    }
    match ctx.iter_next(8, IterId(6), Reg(2), Target(12)) {
        Ok(9) => {}
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c9: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(9, Reg(7), value) { return exit; }
            break 'c9;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(20), (Reg(2), 1), (true, Reg(7)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_op(10, BinaryOp::Add, (Reg(1), Reg(7)), true) { return exit; }
    if let Some(exit) = ctx.check_yield(8) { return exit; } state = 8; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(12, IterId(6)) { return exit; }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 14 }; }
    return ctx.return_at(14, Some(Reg(1)));
    }
    return ctx.return_at(15, None);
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
    let mut r5: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut s0_0: Option<Value> = None;
    let mut it6 = Iter::new();
    s0_0 = Some(direct::copy(r0?));
    { let value = ctx.direct_named_native(f, (SymbolId(8), 0), &[s0_0.take()])?; direct::set(&mut r3, value); }
    'b5: {
    if direct::condition(r3.as_ref()?)? { break 'b5; }
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set(&mut r3, value); }
    }
    { let value = direct::take(&mut r3)?; direct::set(&mut r1, value); }
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r5, value); }
    direct::iter_start(&mut it6, r5.as_ref()?)?;
    'b12: {
    'l8: loop {
    if !direct::iter_next(&mut it6, &mut r2)? { break 'b12; }
    if RESTARTS_U0_F21.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>)?; let value = fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r2.as_ref()?))?; direct::set(&mut r7, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r7.as_ref()?)?; direct::set(&mut r1, value); }
    direct::clear(&mut r7);
    continue 'l8;
    break 'l8; }
    }
    direct::iter_end(&mut it6);
    direct::clear(&mut r5);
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
    'b621: {    'b619: {    'b618: {    'b616: {    'b613: {    'b612: {    'b611: {    'b610: {    'b608: {    'b606: {    'b604: {    'b602: {    'b601: {    'b600: {    'b598: {    'b596: {    'b595: {    'b594: {    'b591: {    'b589: {    'b588: {    'b587: {    'b584: {    'b583: {    'b582: {    'b581: {    'b579: {    'b576: {    'b575: {    'b574: {    'b573: {    'b571: {    'b569: {    'b567: {    'b565: {    'b564: {    'b563: {    'b562: {    'b560: {    'b557: {    'b556: {    'b555: {    'b554: {    'b552: {    'b549: {    'b548: {    'b547: {    'b546: {    'b545: {    'b541: {    'b539: {    'b537: {    'b534: {    'b533: {    'b532: {    'b531: {    'b529: {    'b526: {    'b525: {    'b524: {    'b523: {    'b521: {    'b518: {    'b517: {    'b515: {    'b513: {    'b512: {    'b510: {    'b507: {    'b506: {    'b502: {    'b500: {    'b496: {    'b494: {    'b491: {    'b490: {    'b488: {    'b485: {    'b484: {    'b482: {    'b480: {    'b474: {    'b472: {    'b471: {    'b468: {    'b466: {    'b465: {    'b462: {    'b460: {    'b459: {    'b456: {    'b454: {    'b453: {    'b450: {    'b448: {    'b445: {    'b444: {    'b442: {    'b439: {    'b438: {    'b437: {    'b433: {    'b431: {    'b430: {    'b429: {    'b428: {    'b427: {    'b425: {    'b423: {    'b422: {    'b421: {    'b420: {    'b419: {    'b418: {    'b417: {    'b415: {    'b412: {    'b411: {    'b410: {    'b409: {    'b407: {    'b404: {    'b403: {    'b402: {    'b401: {    'b400: {    'b396: {    'b394: {    'b392: {    'b388: {    'b386: {    'b383: {    'b382: {    'b378: {    'b375: {    'b374: {    'b370: {    'b367: {    'b366: {    'b363: {    'b360: {    'b359: {    'b355: {    'b353: {    'b352: {    'b350: {    'b348: {    'b347: {    'b345: {    'b344: {    'b342: {    'b339: {    'b338: {    'b336: {    'b335: {    'b332: {    'b329: {    'b328: {    'b325: {    'b321: {    'b320: {    'b316: {    'b315: {    'b314: {    'b313: {    'b310: {    'b309: {    'b307: {    'b306: {    'b304: {    'b303: {    'b301: {    'b299: {    'b298: {    'b297: {    'b296: {    'b295: {    'b293: {    'b290: {    'b289: {    'b288: {    'b287: {    'b286: {    'b282: {    'b280: {    'b278: {    'b275: {    'b272: {    'b271: {    'b269: {    'b268: {    'b267: {    'b266: {    'b265: {    'b264: {    'b263: {    'b258: {    'b255: {    'b254: {    'b252: {    'b251: {    'b250: {    'b249: {    'b248: {    'b247: {    'b246: {    'b241: {    'b239: {    'b237: {    'b234: {    'b231: {    'b228: {    'b227: {    'b226: {    'b225: {    'b223: {    'b221: {    'b217: {    'b213: {    'b211: {    'b210: {    'b209: {    'b207: {    'b204: {    'b203: {    'b201: {    'b200: {    'b199: {    'b198: {    'b197: {    'b196: {    'b195: {    'b190: {    'b187: {    'b186: {    'b184: {    'b183: {    'b182: {    'b181: {    'b180: {    'b179: {    'b178: {    'b173: {    'b170: {    'b169: {    'b167: {    'b165: {    'b164: {    'b163: {    'b162: {    'b161: {    'b160: {    'b159: {    'b158: {    'b157: {    'b154: {    'b150: {    'b147: {    'b146: {    'b143: {    'b140: {    'b139: {    'b135: {    'b132: {    'b131: {    'b127: {    'b124: {    'b123: {    'b119: {    'b116: {    'b115: {    'b110: {    'b107: {    'b106: {    'b101: {    'b99: {    'b96: {    'b93: {    'b92: {    'b91: {    'b89: {    'b87: {    'b83: {    'b79: {    'b75: {    'b74: {    'b73: {    'b72: {    'b70: {    'b68: {    'b65: {    'b60: {    'b57: {    'b56: {    'b54: {    'b52: {    'b48: {    'b42: {    'b41: {    'b40: {    'b39: {    'b37: {    'b35: {    'b32: {    'b31: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b14: {    'b11: {    'b10: {    'b8: {    'b4: {    'b2: {    'b1: {    'b0: {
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
        282 => break 'b282,
        286 => break 'b286,
        287 => break 'b287,
        288 => break 'b288,
        289 => break 'b289,
        290 => break 'b290,
        293 => break 'b293,
        295 => break 'b295,
        296 => break 'b296,
        297 => break 'b297,
        298 => break 'b298,
        299 => break 'b299,
        301 => break 'b301,
        303 => break 'b303,
        304 => break 'b304,
        306 => break 'b306,
        307 => break 'b307,
        309 => break 'b309,
        310 => break 'b310,
        313 => break 'b313,
        314 => break 'b314,
        315 => break 'b315,
        316 => break 'b316,
        320 => break 'b320,
        321 => break 'b321,
        325 => break 'b325,
        328 => break 'b328,
        329 => break 'b329,
        332 => break 'b332,
        335 => break 'b335,
        336 => break 'b336,
        338 => break 'b338,
        339 => break 'b339,
        342 => break 'b342,
        344 => break 'b344,
        345 => break 'b345,
        347 => break 'b347,
        348 => break 'b348,
        350 => break 'b350,
        352 => break 'b352,
        353 => break 'b353,
        355 => break 'b355,
        359 => break 'b359,
        360 => break 'b360,
        363 => break 'b363,
        366 => break 'b366,
        367 => break 'b367,
        370 => break 'b370,
        374 => break 'b374,
        375 => break 'b375,
        378 => break 'b378,
        382 => break 'b382,
        383 => break 'b383,
        386 => break 'b386,
        388 => break 'b388,
        392 => break 'b392,
        394 => break 'b394,
        396 => break 'b396,
        400 => break 'b400,
        401 => break 'b401,
        402 => break 'b402,
        403 => break 'b403,
        404 => break 'b404,
        407 => break 'b407,
        409 => break 'b409,
        410 => break 'b410,
        411 => break 'b411,
        412 => break 'b412,
        415 => break 'b415,
        417 => break 'b417,
        418 => break 'b418,
        419 => break 'b419,
        420 => break 'b420,
        421 => break 'b421,
        422 => break 'b422,
        423 => break 'b423,
        425 => break 'b425,
        427 => break 'b427,
        428 => break 'b428,
        429 => break 'b429,
        430 => break 'b430,
        431 => break 'b431,
        433 => break 'b433,
        437 => break 'b437,
        438 => break 'b438,
        439 => break 'b439,
        442 => break 'b442,
        444 => break 'b444,
        445 => break 'b445,
        448 => break 'b448,
        450 => break 'b450,
        453 => break 'b453,
        454 => break 'b454,
        456 => break 'b456,
        459 => break 'b459,
        460 => break 'b460,
        462 => break 'b462,
        465 => break 'b465,
        466 => break 'b466,
        468 => break 'b468,
        471 => break 'b471,
        472 => break 'b472,
        474 => break 'b474,
        480 => break 'b480,
        482 => break 'b482,
        484 => break 'b484,
        485 => break 'b485,
        488 => break 'b488,
        490 => break 'b490,
        491 => break 'b491,
        494 => break 'b494,
        496 => break 'b496,
        500 => break 'b500,
        502 => break 'b502,
        506 => break 'b506,
        507 => break 'b507,
        510 => break 'b510,
        512 => break 'b512,
        513 => break 'b513,
        515 => break 'b515,
        517 => break 'b517,
        518 => break 'b518,
        521 => break 'b521,
        523 => break 'b523,
        524 => break 'b524,
        525 => break 'b525,
        526 => break 'b526,
        529 => break 'b529,
        531 => break 'b531,
        532 => break 'b532,
        533 => break 'b533,
        534 => break 'b534,
        537 => break 'b537,
        539 => break 'b539,
        541 => break 'b541,
        545 => break 'b545,
        546 => break 'b546,
        547 => break 'b547,
        548 => break 'b548,
        549 => break 'b549,
        552 => break 'b552,
        554 => break 'b554,
        555 => break 'b555,
        556 => break 'b556,
        557 => break 'b557,
        560 => break 'b560,
        562 => break 'b562,
        563 => break 'b563,
        564 => break 'b564,
        565 => break 'b565,
        567 => break 'b567,
        569 => break 'b569,
        571 => break 'b571,
        573 => break 'b573,
        574 => break 'b574,
        575 => break 'b575,
        576 => break 'b576,
        579 => break 'b579,
        581 => break 'b581,
        582 => break 'b582,
        583 => break 'b583,
        584 => break 'b584,
        587 => break 'b587,
        588 => break 'b588,
        589 => break 'b589,
        591 => break 'b591,
        594 => break 'b594,
        595 => break 'b595,
        596 => break 'b596,
        598 => break 'b598,
        600 => break 'b600,
        601 => break 'b601,
        602 => break 'b602,
        604 => break 'b604,
        606 => break 'b606,
        608 => break 'b608,
        610 => break 'b610,
        611 => break 'b611,
        612 => break 'b612,
        613 => break 'b613,
        616 => break 'b616,
        618 => break 'b618,
        619 => break 'b619,
        621 => break 'b621,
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
    if ctx.load_int(Reg(51), 10i64) { return CompiledExit::Destructors { ip: 9 }; }
    'c9: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(9, Reg(14), value) { return exit; }
            break 'c9;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(10), (Reg(51), 1), (false, Reg(14)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(10, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.load_const(12, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(13, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 15 }; }
    if ctx.load_int(Reg(51), 0i64) { return CompiledExit::Destructors { ip: 16 }; }
    'c16: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(16, Reg(14), value) { return exit; }
            break 'c16;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(16, FunctionId(10), (Reg(51), 1), (false, Reg(14)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(17, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 22 }; }
    if ctx.load_int(Reg(51), 12345i64) { return CompiledExit::Destructors { ip: 23 }; }
    'c23: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(23, Reg(14), value) { return exit; }
            break 'c23;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(23, FunctionId(11), (Reg(51), 1), (false, Reg(14)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(24, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(27, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 29 }; }
    if ctx.load_int(Reg(51), 1000i64) { return CompiledExit::Destructors { ip: 30 }; }
    'c30: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 1, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(30, Reg(14), value) { return exit; }
            break 'c30;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(30, FunctionId(12), (Reg(51), 1), (false, Reg(14)), phera_aot_u0_f13::<G>) { return exit; }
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
    if ctx.load_int(Reg(51), 1i64) { return CompiledExit::Destructors { ip: 40 }; }
    }
    if ctx.load_int(Reg(52), 10i64) { return CompiledExit::Destructors { ip: 41 }; }
    }
    'c41: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(41, Reg(16), value) { return exit; }
            break 'c41;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(41, FunctionId(13), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(42, Reg(16)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(43, Reg(16), SymbolId(25)) { return exit; }
    if ctx.load_int(Reg(17), 2i64) { return CompiledExit::Destructors { ip: 45 }; }
    if let Err(exit) = ctx.binary_op(45, BinaryOp::ShiftRight, Reg(51), Reg(16), Reg(17)) { return exit; }
    if ctx.load_int(Reg(52), 3i64) { return CompiledExit::Destructors { ip: 47 }; }
    'c47: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(47, Reg(16), value) { return exit; }
            break 'c47;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(47, FunctionId(13), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(48, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(49, Reg(51), ConstId(16)) { return exit; }
    if ctx.load_int(Reg(52), 2i64) { return CompiledExit::Destructors { ip: 51 }; }
    'c51: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(51, Reg(16), value) { return exit; }
            break 'c51;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(51, FunctionId(13), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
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
    if let Err(exit) = ctx.binary_op(58, BinaryOp::Subtract, Reg(51), Reg(16), Reg(17)) { return exit; }
    'c59: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(59, Reg(16), value) { return exit; }
            break 'c59;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(59, FunctionId(15), (Reg(51), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(60, Reg(16)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(61, Reg(16), SymbolId(25)) { return exit; }
    if ctx.load_int(Reg(17), 2i64) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.binary_op(63, BinaryOp::Subtract, Reg(51), Reg(16), Reg(17)) { return exit; }
    'c64: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(64, Reg(16), value) { return exit; }
            break 'c64;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(64, FunctionId(15), (Reg(51), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(65, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(66, Reg(51), ConstId(16)) { return exit; }
    'c67: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(67, Reg(16), value) { return exit; }
            break 'c67;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(67, FunctionId(15), (Reg(51), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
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
    if ctx.load_int(Reg(51), 0i64) { return CompiledExit::Destructors { ip: 73 }; }
    }
    if ctx.load_int(Reg(52), 10i64) { return CompiledExit::Destructors { ip: 74 }; }
    }
    'c74: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(74, Reg(16), value) { return exit; }
            break 'c74;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(74, FunctionId(14), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(75, Reg(16)) { return exit; }
    if ctx.load_int(Reg(51), 5i64) { return CompiledExit::Destructors { ip: 77 }; }
    if ctx.load_int(Reg(52), 1i64) { return CompiledExit::Destructors { ip: 78 }; }
    'c78: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(78, Reg(16), value) { return exit; }
            break 'c78;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(78, FunctionId(14), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(79, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(80, Reg(51), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.load_const(81, Reg(52), ConstId(18)) { return exit; }
    'c82: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(82, Reg(16), value) { return exit; }
            break 'c82;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(82, FunctionId(14), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(83, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(84, Reg(51), ConstId(19)) { return exit; }
    if ctx.load_int(Reg(52), 3i64) { return CompiledExit::Destructors { ip: 86 }; }
    'c86: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(86, Reg(16), value) { return exit; }
            break 'c86;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(86, FunctionId(14), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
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
    if ctx.load_int(Reg(51), 10i64) { return CompiledExit::Destructors { ip: 92 }; }
    }
    'c92: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(92, Reg(16), value) { return exit; }
            break 'c92;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(92, FunctionId(16), (Reg(51), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(93, Reg(16)) { return exit; }
    if ctx.load_int(Reg(51), 20000i64) { return CompiledExit::Destructors { ip: 95 }; }
    'c95: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(95, Reg(16), value) { return exit; }
            break 'c95;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(95, FunctionId(16), (Reg(51), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(96, Reg(16)) { return exit; }
    if ctx.load_int(Reg(51), 40000i64) { return CompiledExit::Destructors { ip: 98 }; }
    'c98: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(98, Reg(16), value) { return exit; }
            break 'c98;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(98, FunctionId(16), (Reg(51), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(99, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(100, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 102 }; }
    if ctx.load_int(Reg(51), 3i64) { return CompiledExit::Destructors { ip: 103 }; }
    if ctx.load_int(Reg(52), 4i64) { return CompiledExit::Destructors { ip: 104 }; }
    if let Err(exit) = ctx.load_const(104, Reg(53), ConstId(20)) { return exit; }
    'c105: {
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(17), 3, phera_aot_u0_f18::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(53)) else { break 'direct None };
            fast_u0_f18::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            ctx.direct_consume(Reg(53));
            if let Err(exit) = ctx.direct_result(105, Reg(16), value) { return exit; }
            break 'c105;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(105, FunctionId(17), (Reg(51), 3), (false, Reg(16)), phera_aot_u0_f18::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(106, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 108 }; }
    if let Err(exit) = ctx.load_const(108, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(109, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 111 }; }
    if ctx.load_int(Reg(51), 0i64) { return CompiledExit::Destructors { ip: 112 }; }
    if ctx.load_int(Reg(52), 4i64) { return CompiledExit::Destructors { ip: 113 }; }
    if let Err(exit) = ctx.load_const(113, Reg(53), ConstId(21)) { return exit; }
    'c114: {
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(17), 3, phera_aot_u0_f18::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            let Some(a2) = ctx.direct_copy(Reg(53)) else { break 'direct None };
            fast_u0_f18::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1), Some(&a2))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            ctx.direct_consume(Reg(53));
            if let Err(exit) = ctx.direct_result(114, Reg(16), value) { return exit; }
            break 'c114;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(114, FunctionId(17), (Reg(51), 3), (false, Reg(16)), phera_aot_u0_f18::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(115, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 117 }; }
    if let Err(exit) = ctx.load_const(117, Reg(16), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(118, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 120 }; }
    if let Err(exit) = ctx.load_const(120, Reg(51), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.load_const(121, Reg(52), ConstId(11)) { return exit; }
    'c122: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(122, Reg(16), value) { return exit; }
            break 'c122;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(122, FunctionId(18), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(123, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 125 }; }
    if let Err(exit) = ctx.load_const(125, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(126, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 128 }; }
    if let Err(exit) = ctx.load_const(128, Reg(51), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.load_const(129, Reg(52), ConstId(24)) { return exit; }
    'c130: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(130, Reg(16), value) { return exit; }
            break 'c130;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(130, FunctionId(18), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(131, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 133 }; }
    if let Err(exit) = ctx.load_const(133, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(134, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 136 }; }
    if let Err(exit) = ctx.load_const(136, Reg(51), ConstId(25)) { return exit; }
    if let Err(exit) = ctx.load_const(137, Reg(52), ConstId(26)) { return exit; }
    'c138: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(138, Reg(16), value) { return exit; }
            break 'c138;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(138, FunctionId(18), (Reg(51), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(139, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 141 }; }
    if let Err(exit) = ctx.load_const(141, Reg(16), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(142, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 144 }; }
    if let Err(exit) = ctx.load_const(144, Reg(51), ConstId(27)) { return exit; }
    'c145: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(145, Reg(16), value) { return exit; }
            break 'c145;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(145, FunctionId(10), (Reg(51), 1), (false, Reg(16)), phera_aot_u0_f11::<G>) { return exit; }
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
    if let Err(exit) = ctx.load_const(155, Reg(51), ConstId(28)) { return exit; }
    match ctx.new_object(156, SymbolId(34)) {
        Ok(157) => {}
        Ok(158) => { break 'b158; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(157, Reg(54), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c158: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(54)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(54));
            if let Err(exit) = ctx.direct_result(158, Reg(52), value) { return exit; }
            break 'c158;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(158, FunctionId(19), (Reg(54), 1), (false, Reg(52)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(159, SymbolId(32), (Reg(51), 2), Reg(17), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.call_prepared_known(164, Reg(51), phera_aot_u0_f3::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(18)) { return CompiledExit::Destructors { ip: 166 }; }
    'c166: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(166, Reg(18), value) { return exit; }
            break 'c166;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(166, FunctionId(19), (Reg(51), 1), (false, Reg(18)), phera_aot_u0_f20::<G>) { return exit; }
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
    if let Err(exit) = ctx.load_const(175, Reg(51), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(176, Reg(54), ConstId(30)) { return exit; }
    'c177: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(54)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(54));
            if let Err(exit) = ctx.direct_result(177, Reg(52), value) { return exit; }
            break 'c177;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(177, FunctionId(19), (Reg(54), 1), (false, Reg(52)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(178, SymbolId(32), (Reg(51), 2), Reg(17), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.load_const(182, Reg(51), ConstId(30)) { return exit; }
    }
    'c183: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(183, Reg(18), value) { return exit; }
            break 'c183;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(183, FunctionId(19), (Reg(51), 1), (false, Reg(18)), phera_aot_u0_f20::<G>) { return exit; }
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
    if let Err(exit) = ctx.load_const(192, Reg(51), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(193, Reg(54), ConstId(31)) { return exit; }
    'c194: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(54)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(54));
            if let Err(exit) = ctx.direct_result(194, Reg(52), value) { return exit; }
            break 'c194;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(194, FunctionId(20), (Reg(54), 1), (false, Reg(52)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(195, SymbolId(32), (Reg(51), 2), Reg(17), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.load_const(199, Reg(51), ConstId(31)) { return exit; }
    }
    'c200: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(200, Reg(18), value) { return exit; }
            break 'c200;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(200, FunctionId(20), (Reg(51), 1), (false, Reg(18)), phera_aot_u0_f21::<G>) { return exit; }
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
    if let Err(exit) = ctx.call_prepared_known(210, Reg(51), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(211, Reg(52), ConstId(32)) { return exit; }
    'c212: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(212, Reg(17), value) { return exit; }
            break 'c212;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(212, FunctionId(21), (Reg(51), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(213, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(214, Reg(51), ConstId(30)) { return exit; }
    if let Err(exit) = ctx.load_const(215, Reg(52), ConstId(33)) { return exit; }
    'c216: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(216, Reg(17), value) { return exit; }
            break 'c216;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(216, FunctionId(21), (Reg(51), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(217, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(218, Reg(51), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.load_const(219, Reg(52), ConstId(34)) { return exit; }
    'c220: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(220, Reg(17), value) { return exit; }
            break 'c220;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(220, FunctionId(21), (Reg(51), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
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
    if let Err(exit) = ctx.call_prepared_known(226, Reg(51), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c227: {
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(23), 1, phera_aot_u0_f24::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f24::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(227, Reg(17), value) { return exit; }
            break 'c227;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(227, FunctionId(23), (Reg(51), 1), (false, Reg(17)), phera_aot_u0_f24::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(228, Reg(17)) { return exit; }
    if ctx.load_null(Reg(51)) { return CompiledExit::Destructors { ip: 230 }; }
    'c230: {
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(24), 1, phera_aot_u0_f25::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f25::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(230, Reg(17), value) { return exit; }
            break 'c230;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(230, FunctionId(24), (Reg(51), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(231, Reg(17)) { return exit; }
    if ctx.load_int(Reg(51), 0i64) { return CompiledExit::Destructors { ip: 233 }; }
    'c233: {
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(24), 1, phera_aot_u0_f25::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f25::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(233, Reg(17), value) { return exit; }
            break 'c233;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(233, FunctionId(24), (Reg(51), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(234, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(235, Reg(51), ConstId(35)) { return exit; }
    'c236: {
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(25), 1, phera_aot_u0_f26::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f26::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(236, Reg(17), value) { return exit; }
            break 'c236;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(236, FunctionId(25), (Reg(51), 1), (false, Reg(17)), phera_aot_u0_f26::<G>) { return exit; }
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
    if let Err(exit) = ctx.load_const(243, Reg(51), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(244, Reg(54), ConstId(36)) { return exit; }
    'c245: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(54)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(54));
            if let Err(exit) = ctx.direct_result(245, Reg(52), value) { return exit; }
            break 'c245;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(245, FunctionId(19), (Reg(54), 1), (false, Reg(52)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(246, SymbolId(32), (Reg(51), 2), Reg(20), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.load_const(250, Reg(51), ConstId(36)) { return exit; }
    }
    'c251: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(251, Reg(21), value) { return exit; }
            break 'c251;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(251, FunctionId(19), (Reg(51), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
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
    if let Err(exit) = ctx.load_const(260, Reg(51), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(261, Reg(54), ConstId(36)) { return exit; }
    'c262: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(54)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(54));
            if let Err(exit) = ctx.direct_result(262, Reg(52), value) { return exit; }
            break 'c262;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(262, FunctionId(19), (Reg(54), 1), (false, Reg(52)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(263, SymbolId(32), (Reg(51), 2), Reg(20), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.load_const(267, Reg(51), ConstId(36)) { return exit; }
    }
    'c268: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(268, Reg(21), value) { return exit; }
            break 'c268;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(268, FunctionId(19), (Reg(51), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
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
    if let Err(exit) = ctx.load_const(276, Reg(51), ConstId(37)) { return exit; }
    'c277: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(277, Reg(21), value) { return exit; }
            break 'c277;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(277, FunctionId(19), (Reg(51), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 279 }; }
    break 'b296;
    }
    match ctx.instance_of_branch(280, (Reg(20), SymbolId(7)), Target(282), true) {
        Ok(281) => {}
        Ok(282) => { break 'b282; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b295;
    }
    if let Err(exit) = ctx.assign_take(282, Reg(1), Reg(20)) { return exit; }
    match ctx.guard_builtin(283) {
        Ok(284) => {}
        Ok(286) => { break 'b286; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(284, BuiltinUnary::GetClass, Reg(22), Reg(1)) { return exit; }
    break 'b289;
    }
    match ctx.init_call(286, SymbolId(12)) {
        Ok(287) => {}
        Ok(288) => { break 'b288; }
        Ok(289) => { break 'b289; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(287, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(288, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(289, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 291 }; }
    if let Err(exit) = ctx.load_const(291, Reg(22), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(292, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 294 }; }
    break 'b296;
    }
    return ctx.interpret_at(295);
    }
    match ctx.init_call(296, SymbolId(23)) {
        Ok(297) => {}
        Ok(298) => { break 'b298; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(297, Reg(51), ConstId(38)) { return exit; }
    }
    'c298: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(298, Reg(22), value) { return exit; }
            break 'c298;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(298, FunctionId(19), (Reg(51), 1), (false, Reg(22)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(299, Reg(22)) { return exit; }
    if let Err(exit) = ctx.call_prepared(300, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 302 }; }
    match ctx.new_object(302, SymbolId(39)) {
        Ok(303) => {}
        Ok(304) => { break 'b304; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(303, Reg(22), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(304, Reg(2), Reg(22)) { return exit; }
    match ctx.new_object(305, SymbolId(39)) {
        Ok(306) => {}
        Ok(307) => { break 'b307; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(306, Reg(23), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(307, Reg(3), Reg(23)) { return exit; }
    match ctx.init_call(308, SymbolId(23)) {
        Ok(309) => {}
        Ok(310) => { break 'b310; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c309: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(309, Reg(24), value) { return exit; }
            break 'c309;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(309, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    match ctx.guard_builtin(310) {
        Ok(311) => {}
        Ok(313) => { break 'b313; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(311, BuiltinUnary::ObjectId, Reg(25), Reg(2)) { return exit; }
    break 'b316;
    }
    match ctx.init_call(313, SymbolId(11)) {
        Ok(314) => {}
        Ok(315) => { break 'b315; }
        Ok(316) => { break 'b316; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(314, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(315, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.identical(316, Reg(24), (Reg(24), Reg(25)), false) { return exit; }
    if let Err(exit) = ctx.send_value(317, Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 319 }; }
    'c319: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(319, Reg(24), value) { return exit; }
            break 'c319;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(319, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    'c320: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(3)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(320, Reg(25), value) { return exit; }
            break 'c320;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(320, FunctionId(22), (Reg(3), 1), (true, Reg(25)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.identical(321, Reg(24), (Reg(24), Reg(25)), true) { return exit; }
    if let Err(exit) = ctx.send_value(322, Reg(24)) { return exit; }
    if ctx.clear_reg(Reg(25)) { return CompiledExit::Destructors { ip: 324 }; }
    if let Err(exit) = ctx.call_prepared(324, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 326 }; }
    if let Err(exit) = ctx.load_const(326, Reg(51), ConstId(39)) { return exit; }
    'c327: {
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(26), 1, phera_aot_u0_f27::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f27::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(327, Reg(24), value) { return exit; }
            break 'c327;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(327, FunctionId(26), (Reg(51), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(328, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 330 }; }
    if let Err(exit) = ctx.load_const(330, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(331, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 333 }; }
    if let Err(exit) = ctx.load_const(333, Reg(24), ConstId(40)) { return exit; }
    return ctx.interpret_at(334);
    }
    if let Err(exit) = ctx.clear_set(335, phera_bytecode::RegisterSet { first: Reg(24), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(336, Reg(51), ConstId(39)) { return exit; }
    'c337: {
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(26), 1, phera_aot_u0_f27::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f27::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(337, Reg(24), value) { return exit; }
            break 'c337;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(337, FunctionId(26), (Reg(51), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(338, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 340 }; }
    if let Err(exit) = ctx.load_const(340, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(341, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 343 }; }
    match ctx.new_object(343, SymbolId(42)) {
        Ok(344) => {}
        Ok(345) => { break 'b345; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(344, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(345, Reg(4), Reg(24)) { return exit; }
    match ctx.new_object(346, SymbolId(39)) {
        Ok(347) => {}
        Ok(348) => { break 'b348; }
        Ok(350) => { break 'b350; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(26), 5i64) { return CompiledExit::Destructors { ip: 348 }; }
    }
    if let Err(exit) = ctx.send_value(348, Reg(26)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(349, Reg(26), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(350, Reg(5), Reg(26)) { return exit; }
    match ctx.new_object(351, SymbolId(39)) {
        Ok(352) => {}
        Ok(353) => { break 'b353; }
        Ok(355) => { break 'b355; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(27), 6i64) { return CompiledExit::Destructors { ip: 353 }; }
    }
    if let Err(exit) = ctx.send_value(353, Reg(27)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(354, Reg(27), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(355, Reg(6), Reg(27)) { return exit; }
    if let Err(exit) = ctx.load_const(356, Reg(29), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.move_reg(357, Reg(28), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_path(358, PathId(0), Reg(29)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(359, phera_bytecode::RegisterSet { first: Reg(28), others: 1 }) { return exit; }
    }
    if ctx.load_int(Reg(28), 0i64) { return CompiledExit::Destructors { ip: 361 }; }
    if let Err(exit) = ctx.assign_reg(361, Reg(0), Reg(28)) { return exit; }
    break 'b388;
    }
    if let Err(exit) = ctx.move_reg(363, Reg(51), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(364, Reg(52), Reg(5)) { return exit; }
    'c365: {
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(27), 2, phera_aot_u0_f28::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f28::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(365, Reg(29), value) { return exit; }
            break 'c365;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(365, FunctionId(27), (Reg(51), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(366, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 368 }; }
    if let Err(exit) = ctx.load_const(368, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(369, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 371 }; }
    if let Err(exit) = ctx.move_reg(371, Reg(51), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(372, Reg(52), Reg(6)) { return exit; }
    'c373: {
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(27), 2, phera_aot_u0_f28::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f28::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(373, Reg(29), value) { return exit; }
            break 'c373;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(373, FunctionId(27), (Reg(51), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(374, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 376 }; }
    if let Err(exit) = ctx.load_const(376, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(377, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 379 }; }
    if let Err(exit) = ctx.move_reg(379, Reg(51), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(380, Reg(52), Reg(5)) { return exit; }
    'c381: {
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(28), 2, phera_aot_u0_f29::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f29::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(381, Reg(29), value) { return exit; }
            break 'c381;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(381, FunctionId(28), (Reg(51), 2), (false, Reg(29)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(382, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 384 }; }
    if let Err(exit) = ctx.load_const(384, Reg(29), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(385, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 387 }; }
    if let Err(exit) = ctx.inc_dec_local(387, IncDec::PostIncrement, Reg(30), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(388, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(363) { return exit; } state = 363; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(389, Reg(51), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(390, Reg(52), Reg(6)) { return exit; }
    'c391: {
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(28), 2, phera_aot_u0_f29::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f29::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(391, Reg(32), value) { return exit; }
            break 'c391;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(391, FunctionId(28), (Reg(51), 2), (false, Reg(32)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 393 }; }
    break 'b418;
    }
    match ctx.instance_of_branch(394, (Reg(31), SymbolId(45)), Target(396), true) {
        Ok(395) => {}
        Ok(396) => { break 'b396; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b417;
    }
    if let Err(exit) = ctx.assign_take(396, Reg(1), Reg(31)) { return exit; }
    match ctx.guard_builtin(397) {
        Ok(398) => {}
        Ok(400) => { break 'b400; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(398, BuiltinUnary::GetClass, Reg(32), Reg(1)) { return exit; }
    break 'b403;
    }
    match ctx.init_call(400, SymbolId(12)) {
        Ok(401) => {}
        Ok(402) => { break 'b402; }
        Ok(403) => { break 'b403; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(401, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(402, Reg(32)) { return exit; }
    }
    if let Err(exit) = ctx.echo(403, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 405 }; }
    if let Err(exit) = ctx.load_const(405, Reg(32), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(406, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 408 }; }
    match ctx.call_method_at(408, MethodSiteId(0), Reg(32)) {
        Ok(409) => {}
        Ok(411) => { break 'b411; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(409, Reg(1), NameId(47)) {
        Ok(410) => {}
        Ok(411) => { break 'b411; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(410, Reg(32)) { return exit; }
    }
    if let Err(exit) = ctx.echo(411, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 413 }; }
    if let Err(exit) = ctx.load_const(413, Reg(32), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(414, Reg(32)) { return exit; }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 416 }; }
    break 'b418;
    }
    return ctx.interpret_at(417);
    }
    match ctx.new_object(418, SymbolId(46)) {
        Ok(419) => {}
        Ok(420) => { break 'b420; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(419, ConstId(43)) { return exit; }
    }
    match ctx.new_object(420, SymbolId(47)) {
        Ok(421) => {}
        Ok(422) => { break 'b422; }
        Ok(423) => { break 'b423; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(421, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(422, Reg(32)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(423, Reg(32)) { return exit; }
    if let Err(exit) = ctx.call_prepared(424, Reg(32)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(425, Reg(7), Reg(32)) { return exit; }
    match ctx.new_object(426, SymbolId(48)) {
        Ok(427) => {}
        Ok(428) => { break 'b428; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(427, ConstId(45)) { return exit; }
    }
    match ctx.new_object(428, SymbolId(47)) {
        Ok(429) => {}
        Ok(430) => { break 'b430; }
        Ok(431) => { break 'b431; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(429, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(430, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(431, Reg(33)) { return exit; }
    if let Err(exit) = ctx.call_prepared(432, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(433, Reg(8), Reg(33)) { return exit; }
    if ctx.load_int(Reg(34), 0i64) { return CompiledExit::Destructors { ip: 435 }; }
    if let Err(exit) = ctx.assign_reg(435, Reg(0), Reg(34)) { return exit; }
    break 'b450;
    }
    'c437: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(437, Reg(35), value) { return exit; }
            break 'c437;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(437, FunctionId(29), (Reg(7), 1), (true, Reg(35)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(438, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 440 }; }
    if let Err(exit) = ctx.load_const(440, Reg(35), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(441, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 443 }; }
    'c443: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(8)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(443, Reg(35), value) { return exit; }
            break 'c443;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(443, FunctionId(29), (Reg(8), 1), (true, Reg(35)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(444, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 446 }; }
    if let Err(exit) = ctx.load_const(446, Reg(35), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(447, Reg(35)) { return exit; }
    }
    if ctx.clear_reg(Reg(35)) { return CompiledExit::Destructors { ip: 449 }; }
    if let Err(exit) = ctx.inc_dec_local(449, IncDec::PostIncrement, Reg(36), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(450, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(437) { return exit; } state = 437; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.new_array(451, Reg(37), 4) { return exit; }
    match ctx.new_object(452, SymbolId(39)) {
        Ok(453) => {}
        Ok(454) => { break 'b454; }
        Ok(456) => { break 'b456; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(38), 2i64) { return CompiledExit::Destructors { ip: 454 }; }
    }
    if let Err(exit) = ctx.send_value(454, Reg(38)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(455, Reg(38), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(456, Reg(37), Reg(38)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 458 }; }
    match ctx.new_object(458, SymbolId(34)) {
        Ok(459) => {}
        Ok(460) => { break 'b460; }
        Ok(462) => { break 'b462; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(38), 3i64) { return CompiledExit::Destructors { ip: 460 }; }
    }
    if let Err(exit) = ctx.send_value(460, Reg(38)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(461, Reg(38), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(462, Reg(37), Reg(38)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 464 }; }
    match ctx.new_object(464, SymbolId(39)) {
        Ok(465) => {}
        Ok(466) => { break 'b466; }
        Ok(468) => { break 'b468; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(38), 4i64) { return CompiledExit::Destructors { ip: 466 }; }
    }
    if let Err(exit) = ctx.send_value(466, Reg(38)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(467, Reg(38), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(468, Reg(37), Reg(38)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 470 }; }
    match ctx.new_object(470, SymbolId(34)) {
        Ok(471) => {}
        Ok(472) => { break 'b472; }
        Ok(474) => { break 'b474; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(38), 5i64) { return CompiledExit::Destructors { ip: 472 }; }
    }
    if let Err(exit) = ctx.send_value(472, Reg(38)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(473, Reg(38), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(474, Reg(37), Reg(38)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 476 }; }
    if let Err(exit) = ctx.assign_take(476, Reg(9), Reg(37)) { return exit; }
    if ctx.load_int(Reg(39), 0i64) { return CompiledExit::Destructors { ip: 478 }; }
    if let Err(exit) = ctx.assign_reg(478, Reg(0), Reg(39)) { return exit; }
    break 'b502;
    }
    if let Err(exit) = ctx.move_reg(480, Reg(40), Reg(9)) { return exit; }
    if let Err(exit) = ctx.iter_start(481, IterId(41), Reg(40)) { return exit; }
    }
    match ctx.iter_next(482, IterId(41), Reg(10), Target(496)) {
        Ok(483) => {}
        Ok(496) => { break 'b496; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c483: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(483, Reg(42), value) { return exit; }
            break 'c483;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(483, FunctionId(30), (Reg(10), 1), (true, Reg(42)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(484, Reg(42)) { return exit; }
    }
    if ctx.clear_reg(Reg(42)) { return CompiledExit::Destructors { ip: 486 }; }
    if let Err(exit) = ctx.load_const(486, Reg(42), ConstId(46)) { return exit; }
    if let Err(exit) = ctx.echo(487, Reg(42)) { return exit; }
    }
    if ctx.clear_reg(Reg(42)) { return CompiledExit::Destructors { ip: 489 }; }
    'c489: {
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(31), 1, phera_aot_u0_f32::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(10)) else { break 'direct None };
            fast_u0_f32::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(489, Reg(42), value) { return exit; }
            break 'c489;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(489, FunctionId(31), (Reg(10), 1), (true, Reg(42)), phera_aot_u0_f32::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(490, Reg(42)) { return exit; }
    }
    if ctx.clear_reg(Reg(42)) { return CompiledExit::Destructors { ip: 492 }; }
    if let Err(exit) = ctx.load_const(492, Reg(42), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(493, Reg(42)) { return exit; }
    }
    if ctx.clear_reg(Reg(42)) { return CompiledExit::Destructors { ip: 495 }; }
    if let Some(exit) = ctx.check_yield(482) { return exit; } state = 482; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(496, IterId(41)) { return exit; }
    if ctx.clear_reg(Reg(40)) { return CompiledExit::Destructors { ip: 498 }; }
    if let Err(exit) = ctx.load_const(498, Reg(42), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(499, Reg(42)) { return exit; }
    }
    if ctx.clear_reg(Reg(42)) { return CompiledExit::Destructors { ip: 501 }; }
    if let Err(exit) = ctx.inc_dec_local(501, IncDec::PostIncrement, Reg(43), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(502, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(480) { return exit; } state = 480; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(503, Reg(51), Reg(9)) { return exit; }
    if ctx.load_int(Reg(52), 3i64) { return CompiledExit::Destructors { ip: 505 }; }
    'c505: {
    if !G && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(34), 2, phera_aot_u0_f35::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(52)) else { break 'direct None };
            fast_u0_f35::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0), Some(&a1))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            ctx.direct_consume(Reg(52));
            if let Err(exit) = ctx.direct_result(505, Reg(44), value) { return exit; }
            break 'c505;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(505, FunctionId(34), (Reg(51), 2), (false, Reg(44)), phera_aot_u0_f35::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(506, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 508 }; }
    if let Err(exit) = ctx.load_const(508, Reg(44), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(509, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 511 }; }
    match ctx.new_object(511, SymbolId(52)) {
        Ok(512) => {}
        Ok(513) => { break 'b513; }
        Ok(515) => { break 'b515; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(44), 9i64) { return CompiledExit::Destructors { ip: 513 }; }
    }
    if let Err(exit) = ctx.send_value(513, Reg(44)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(514, Reg(44), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(515, Reg(11), Reg(44)) { return exit; }
    'c516: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(516, Reg(45), value) { return exit; }
            break 'c516;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(516, FunctionId(30), (Reg(11), 1), (true, Reg(45)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(517, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 519 }; }
    if let Err(exit) = ctx.load_const(519, Reg(45), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(520, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 522 }; }
    match ctx.new_object(522, SymbolId(34)) {
        Ok(523) => {}
        Ok(524) => { break 'b524; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(523, Reg(51), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c524: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(524, Reg(45), value) { return exit; }
            break 'c524;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(524, FunctionId(33), (Reg(51), 1), (false, Reg(45)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(525, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 527 }; }
    if let Err(exit) = ctx.load_const(527, Reg(45), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(528, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 530 }; }
    match ctx.new_object(530, SymbolId(39)) {
        Ok(531) => {}
        Ok(532) => { break 'b532; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(531, Reg(51), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c532: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(532, Reg(46), value) { return exit; }
            break 'c532;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(532, FunctionId(33), (Reg(51), 1), (false, Reg(46)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(533, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 535 }; }
    if let Err(exit) = ctx.load_const(535, Reg(46), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(536, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 538 }; }
    break 'b555;
    }
    match ctx.instance_of_branch(539, (Reg(45), SymbolId(7)), Target(541), true) {
        Ok(540) => {}
        Ok(541) => { break 'b541; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b554;
    }
    if let Err(exit) = ctx.assign_take(541, Reg(1), Reg(45)) { return exit; }
    match ctx.guard_builtin(542) {
        Ok(543) => {}
        Ok(545) => { break 'b545; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(543, BuiltinUnary::GetClass, Reg(46), Reg(1)) { return exit; }
    break 'b548;
    }
    match ctx.init_call(545, SymbolId(12)) {
        Ok(546) => {}
        Ok(547) => { break 'b547; }
        Ok(548) => { break 'b548; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(546, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(547, Reg(46)) { return exit; }
    }
    if let Err(exit) = ctx.echo(548, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 550 }; }
    if let Err(exit) = ctx.load_const(550, Reg(46), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(551, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 553 }; }
    break 'b555;
    }
    return ctx.interpret_at(554);
    }
    'c555: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(11)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(555, Reg(46), value) { return exit; }
            break 'c555;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(555, FunctionId(33), (Reg(11), 1), (true, Reg(46)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(556, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 558 }; }
    if let Err(exit) = ctx.load_const(558, Reg(46), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(559, Reg(46)) { return exit; }
    }
    if ctx.clear_reg(Reg(46)) { return CompiledExit::Destructors { ip: 561 }; }
    match ctx.init_call(561, SymbolId(23)) {
        Ok(562) => {}
        Ok(563) => { break 'b563; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(562, SymbolId(39)) {
        Ok(563) => {}
        Ok(564) => { break 'b564; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(563, Reg(51), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c564: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(51)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(51));
            if let Err(exit) = ctx.direct_result(564, Reg(47), value) { return exit; }
            break 'c564;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(564, FunctionId(32), (Reg(51), 1), (false, Reg(47)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(565, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared(566, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 568 }; }
    break 'b582;
    }
    match ctx.instance_of_branch(569, (Reg(46), SymbolId(45)), Target(571), true) {
        Ok(570) => {}
        Ok(571) => { break 'b571; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b581;
    }
    if let Err(exit) = ctx.assign_take(571, Reg(1), Reg(46)) { return exit; }
    match ctx.call_method_at(572, MethodSiteId(1), Reg(47)) {
        Ok(573) => {}
        Ok(575) => { break 'b575; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(573, Reg(1), NameId(47)) {
        Ok(574) => {}
        Ok(575) => { break 'b575; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(574, Reg(47)) { return exit; }
    }
    if let Err(exit) = ctx.echo(575, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 577 }; }
    if let Err(exit) = ctx.load_const(577, Reg(47), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(578, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 580 }; }
    break 'b582;
    }
    return ctx.interpret_at(581);
    }
    match ctx.new_object(582, SymbolId(34)) {
        Ok(583) => {}
        Ok(584) => { break 'b584; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(583, Reg(47), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(584, Reg(12), Reg(47)) { return exit; }
    if ctx.load_null(Reg(48)) { return CompiledExit::Destructors { ip: 586 }; }
    if let Err(exit) = ctx.assign_prop_at(586, (Reg(12), Reg(48)), PathId(1), false) { return exit; }
    }
    match ctx.init_call(587, SymbolId(23)) {
        Ok(588) => {}
        Ok(589) => { break 'b589; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c588: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(588, Reg(48), value) { return exit; }
            break 'c588;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(588, FunctionId(32), (Reg(12), 1), (true, Reg(48)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(589, Reg(48)) { return exit; }
    if let Err(exit) = ctx.call_prepared(590, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 592 }; }
    if ctx.load_int(Reg(48), 3i64) { return CompiledExit::Destructors { ip: 593 }; }
    if let Err(exit) = ctx.assign_prop_at(593, (Reg(12), Reg(48)), PathId(2), false) { return exit; }
    }
    match ctx.init_call(594, SymbolId(23)) {
        Ok(595) => {}
        Ok(596) => { break 'b596; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c595: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(595, Reg(48), value) { return exit; }
            break 'c595;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(595, FunctionId(32), (Reg(12), 1), (true, Reg(48)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(596, Reg(48)) { return exit; }
    if let Err(exit) = ctx.call_prepared(597, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 599 }; }
    if let Err(exit) = ctx.unset_path(599, PathId(3)) { return exit; }
    }
    match ctx.init_call(600, SymbolId(23)) {
        Ok(601) => {}
        Ok(602) => { break 'b602; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c601: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(12)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(601, Reg(49), value) { return exit; }
            break 'c601;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(601, FunctionId(30), (Reg(12), 1), (true, Reg(49)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(602, Reg(49)) { return exit; }
    if let Err(exit) = ctx.call_prepared(603, Reg(49)) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 605 }; }
    break 'b619;
    }
    match ctx.instance_of_branch(606, (Reg(48), SymbolId(45)), Target(608), true) {
        Ok(607) => {}
        Ok(608) => { break 'b608; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    break 'b618;
    }
    if let Err(exit) = ctx.assign_take(608, Reg(1), Reg(48)) { return exit; }
    match ctx.call_method_at(609, MethodSiteId(2), Reg(49)) {
        Ok(610) => {}
        Ok(612) => { break 'b612; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(610, Reg(1), NameId(47)) {
        Ok(611) => {}
        Ok(612) => { break 'b612; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(611, Reg(49)) { return exit; }
    }
    if let Err(exit) = ctx.echo(612, Reg(49)) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 614 }; }
    if let Err(exit) = ctx.load_const(614, Reg(49), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(615, Reg(49)) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 617 }; }
    break 'b619;
    }
    return ctx.interpret_at(618);
    }
    if let Err(exit) = ctx.load_const(619, Reg(49), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(620, Reg(49)) { return exit; }
    }
    return ctx.return_at(621, None);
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
