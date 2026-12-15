//! Generated native AOT unit `parity_direct_a10.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ClassBinding, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target, TypeMask};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectMask, Iter, Restarts, VmVal};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: A10\Base::__construct
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f3::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F3.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F3.give_up(); return None; }
    let value = fast_u0_f3_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F3.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f3_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    if !ctx.direct_param_slot(f, 0, &mut locals, &mut rc_mask, 0) { return None; }
    'b2: {
    if locals[0].is_defined() { break 'b2; }
    { let value = VmVal::from_i48_unchecked(1i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    }
    { let object = direct::read(this)?; let v0 = direct::read(locals[0])?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 2);
    return Some(VmVal::NULL);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\Base::n
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f4::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(2, value); }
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
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_prop(f, PathId(0), direct::read(this)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\Base::label
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f5::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(2, value); }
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
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_prop(f, PathId(0), direct::read(this)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\Base::late
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f6::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(2, value); }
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
pub fn fast_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F6.give_up(); return None; }
    let value = fast_u0_f6_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_prop(f, PathId(0), direct::read(this)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\Stamp::format
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f10::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(6, value); }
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
pub fn fast_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F10.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F10.give_up(); return None; }
    let value = fast_u0_f10_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F10.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f10_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_parent_native(f, (SymbolId(1), SymbolId(2)), this, &[locals[1]])?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[0])?, direct::read(locals[2])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let mut value = direct::take_slot(&mut locals, &mut rc_mask, 0)?; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\sum_to
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f11::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(7, value); }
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
    if let Err(exit) = ctx.inc_dec_local(4, IncDec::PostIncrement, Reg(5), Reg(2)) { return exit; }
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
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip5 = false;
    let res = (|| -> Option<VmVal> {
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = VmVal::from_i48_unchecked(1i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    skip5 = true;
    'l3: loop {
    'b5: {
    if skip5 { skip5 = false; break 'b5; }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[0])?, direct::read(locals[1])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    }
    if ctx.direct_holds(BinaryOp::LessEqual, direct::read(locals[1])?, direct::read(r0)?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\digits
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f12::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(17, value); }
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
pub fn fast_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F12.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F12.give_up(); return None; }
    let value = fast_u0_f12_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F12.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f12_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_dup(direct::read(locals[0])?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    'b15: {
    break 'b15;
    }
    if ctx.direct_holds(BinaryOp::Greater, direct::read(r0)?, VmVal::from_i48_unchecked(0i64))? { return None; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\halvings
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f13::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(5, value); }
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
pub fn fast_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F13.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F13.give_up(); return None; }
    let value = fast_u0_f13_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F13.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f13_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    'l1: loop {
    { let value = ctx.direct_binary(BinaryOp::ShiftRight, direct::read(locals[0])?, VmVal::from_i48_unchecked(1i64))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    if ctx.direct_holds(BinaryOp::Greater, direct::read(locals[0])?, VmVal::from_i48_unchecked(1i64))? { budget = budget.checked_sub(1)?; continue 'l1; }
    break 'l1; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\grow
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f14::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(6, value); }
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
pub fn fast_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F14.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F14.give_up(); return None; }
    let value = fast_u0_f14_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F14.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f14_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip4 = false;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    skip4 = true;
    'l2: loop {
    'b4: {
    if skip4 { skip4 = false; break 'b4; }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[0])?, direct::read(locals[0])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    }
    if ctx.direct_holds(BinaryOp::Less, direct::read(locals[1])?, direct::read(r1)?)? { budget = budget.checked_sub(1)?; continue 'l2; }
    break 'l2; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\open_for
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f15::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(9, value); }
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
pub fn fast_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F15.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F15.give_up(); return None; }
    let value = fast_u0_f15_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F15.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f15_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let res = (|| -> Option<VmVal> {
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    'b8: {
    'l2: loop {
    'b5: {
    if !ctx.direct_holds(BinaryOp::GreaterEqual, direct::read(locals[1])?, direct::read(r1)?)? { break 'b5; }
    break 'b8;
    }
    { let value = VmVal::from_i48_unchecked(2i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[0])?, direct::read(locals[2])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    ctx.direct_step(&mut locals, &mut rc_mask, 1, 1)?;
    budget = budget.checked_sub(1)?; continue 'l2;
    break 'l2; }
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\count_up
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f16::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(7, value); }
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
pub fn fast_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F16.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F16.give_up(); return None; }
    let value = fast_u0_f16_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F16.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f16_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 4];
    let mut rc_mask: u64 = 0;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip5 = false;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    skip5 = true;
    'l3: loop {
    'b5: {
    if skip5 { skip5 = false; break 'b5; }
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 0)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 3, value); }
    }
    if ctx.direct_holds(BinaryOp::Less, direct::read(locals[1])?, VmVal::from_i48_unchecked(4i64))? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\long_sum
pub fn phera_aot_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f17::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(8, value); }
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
pub fn fast_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F17.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F17.give_up(); return None; }
    let value = fast_u0_f17_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F17.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f17_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 4];
    let mut rc_mask: u64 = 0;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip6 = false;
    let res = (|| -> Option<VmVal> {
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    skip6 = true;
    'l3: loop {
    'b6: {
    if skip6 { skip6 = false; break 'b6; }
    { let value = ctx.direct_binary(BinaryOp::BitwiseAnd, direct::read(locals[1])?, VmVal::from_i48_unchecked(3i64))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[0])?, direct::read(locals[2])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 3, value); }
    }
    if ctx.direct_holds(BinaryOp::Less, direct::read(locals[1])?, direct::read(r0)?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\grid
pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            let Some(a2) = ctx.direct_peek_opt(Reg(2)) else { break 'enter None };
            fast_u0_f18::<G>(ctx, f, this, called, depth, a0, a1, a2)
        };
        if let Some(value) = value { return ctx.direct_entered_val(19, value); }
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
    if let Err(exit) = ctx.move_reg(5, Reg(8), Reg(2)) { return exit; }
    if let Err(exit) = ctx.iter_start(6, IterId(9), Reg(8)) { return exit; }
    }
    match ctx.iter_next(7, IterId(9), Reg(6), Target(12)) {
        Ok(8) => {}
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.binary_op(8, BinaryOp::Multiply, Reg(10), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.binary_op(9, BinaryOp::Multiply, Reg(10), Reg(10), Reg(6)) { return exit; }
    if let Err(exit) = ctx.assign_op(10, BinaryOp::Add, (Reg(3), Reg(10)), false) { return exit; }
    if let Some(exit) = ctx.check_yield(7) { return exit; } state = 7; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(12, IterId(9)) { return exit; }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.inc_dec_local(14, IncDec::PostIncrement, Reg(12), Reg(5)) { return exit; }
    }
    match ctx.compare_branch(15, BinaryOp::Less, Reg(5), Reg(1)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.inc_dec_local(16, IncDec::PostIncrement, Reg(13), Reg(4)) { return exit; }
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
pub fn fast_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal, a2: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F18.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F18.give_up(); return None; }
    let value = fast_u0_f18_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F18.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f18_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal, a2: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut r2: VmVal = a2;
    let mut locals = [VmVal::UNDEF; 9];
    let mut rc_mask: u64 = 0;
    let mut it9 = Iter::new();
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip15 = false;
    let mut skip17 = false;
    let res = (|| -> Option<VmVal> {
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    skip17 = true;
    'l3: loop {
    'b17: {
    if skip17 { skip17 = false; break 'b17; }
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    skip15 = true;
    'l5: loop {
    'b15: {
    if skip15 { skip15 = false; break 'b15; }
    { let value = ctx.direct_dup(direct::read(r2)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 3, value); }
    { let subject = direct::read(locals[3])?; ctx.direct_iter_start(&mut it9, &mut locals, &mut rc_mask, 4, subject)?; }
    'b12: {
    'l7: loop {
    if !ctx.direct_iter_next(&mut it9, &mut locals, &mut rc_mask, 4, 5)? { break 'b12; }
    { let value = ctx.direct_binary(BinaryOp::Multiply, direct::read(locals[1])?, direct::read(locals[2])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 6, value); }
    { let value = ctx.direct_binary(BinaryOp::Multiply, direct::read(locals[6])?, direct::read(locals[5])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 6, value); }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[0])?, direct::read(locals[6])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    continue 'l7;
    break 'l7; }
    }
    ctx.direct_iter_end(&mut locals, &mut rc_mask, 4);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 3);
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 2)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 7, value); }
    }
    if ctx.direct_holds(BinaryOp::Less, direct::read(locals[2])?, direct::read(r1)?)? { budget = budget.checked_sub(1)?; continue 'l5; }
    break 'l5; }
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 8, value); }
    }
    if ctx.direct_holds(BinaryOp::Less, direct::read(locals[1])?, direct::read(r0)?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\cached_or_search
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f19::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(50, value); }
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
    if let Err(exit) = ctx.array_key_exists(2, Reg(7), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(3, Reg(6), Reg(7)) { return exit; }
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
    if let Err(exit) = ctx.call_prepared(8, Reg(6)) { return exit; }
    }
    match ctx.is_truthy(9, Reg(6)) {
        Ok(false) => { break 'b15; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.move_reg(11, Reg(6), Reg(0)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(12, Reg(7), (Reg(2), Reg(6)), PathId(0), FetchMode::Read) { return exit; }
    return ctx.return_at(13, Some(Reg(7)));
    }
    break 'b16;
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 16 }; }
    }
    if ctx.load_int(Reg(9), 0i64) { return CompiledExit::Destructors { ip: 17 }; }
    if let Err(exit) = ctx.assign_reg(17, Reg(3), Reg(9)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_index_at(18, Reg(11), (Reg(1), Reg(3)), PathId(1), FetchMode::Quiet) { return exit; }
    match ctx.is_null(19, Reg(11)) {
        Ok(false) => { break 'b21; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(11)) { return CompiledExit::Destructors { ip: 21 }; }
    }
    match ctx.compare_branch(21, BinaryOp::Identical, Reg(11), Reg(0)) {
        Ok(false) => { break 'b29; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 23 }; }
    if let Err(exit) = ctx.load_const(23, Reg(10), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(24, Reg(11), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(25, Reg(10), Reg(10), Reg(11)) { return exit; }
    if let Err(exit) = ctx.concat(26, Reg(10), Reg(10), Reg(3)) { return exit; }
    return ctx.return_at(27, Some(Reg(10)));
    }
    break 'b30;
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 30 }; }
    }
    if let Err(exit) = ctx.inc_dec_local(30, IncDec::PostIncrement, Reg(11), Reg(3)) { return exit; }
    match ctx.guard_builtin(31) {
        Ok(32) => {}
        Ok(34) => { break 'b34; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(32, BuiltinUnary::Count, Reg(13), Reg(1)) { return exit; }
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
    if let Err(exit) = ctx.call_prepared(36, Reg(13)) { return exit; }
    }
    match ctx.compare_branch(37, BinaryOp::Less, Reg(3), Reg(13)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(18) { return exit; } state = 18; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 39 }; }
    break 'b48;
    }
    if let Err(exit) = ctx.instance_of(40, Reg(14), Reg(8), SymbolId(7)) { return exit; }
    match ctx.is_truthy(41, Reg(14)) {
        Ok(true) => { break 'b43; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b47;
    }
    if let Err(exit) = ctx.assign_take(43, Reg(4), Reg(8)) { return exit; }
    if let Err(exit) = ctx.load_const(44, Reg(15), ConstId(9)) { return exit; }
    return ctx.return_at(45, Some(Reg(15)));
    }
    break 'b48;
    }
    return ctx.interpret_at(47);
    }
    if let Err(exit) = ctx.load_const(48, Reg(16), ConstId(10)) { return exit; }
    return ctx.return_at(49, Some(Reg(16)));
    }
    return ctx.return_at(50, None);
    }
}

pub(crate) static RESTARTS_U0_F19: Restarts = Restarts::new();

// PHP: A10\cached_or_search (direct form)
pub fn fast_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F19.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F19.give_up(); return None; }
    let value = fast_u0_f19_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F19.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f19_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 8];
    let mut rc_mask: u64 = 0;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    if !ctx.direct_builtin(f, 1) { return None; }
    { let value = VmVal::from_bool(ctx.direct_key_exists(direct::read(r0)?, direct::read(locals[0])?)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_dup(direct::read(locals[1])?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    'b9: {
    break 'b9;
    }
    'b15: {
    if !(ctx.direct_truthy(direct::read(locals[2])?)) { break 'b15; }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 2);
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    { let value = ctx.direct_index(direct::read(locals[0])?, direct::read(locals[2])?, FetchMode::Read)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 2);
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 3, value); }
    { let value = ctx.direct_dup(direct::read(locals[3])?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 4, value); }
    'l18: loop {
    { let value = ctx.direct_index(direct::read(r1)?, direct::read(locals[4])?, FetchMode::Quiet)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 5, value); }
    'b21: {
    if !direct::is_null(direct::read(locals[5])?) { break 'b21; }
    { let value = VmVal::NULL; direct::set_slot(ctx, &mut locals, &mut rc_mask, 5, value); }
    }
    'b29: {
    if !ctx.direct_holds(BinaryOp::Identical, direct::read(locals[5])?, direct::read(r0)?)? { break 'b29; }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 5);
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 6, value); }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 5, value); }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[6])?, direct::read(locals[5])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 6, value); }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[6])?, direct::read(locals[4])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 6, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 6)?);
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 5);
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 4)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 5, value); }
    if !ctx.direct_builtin(f, 31) { return None; }
    { let value = ctx.direct_builtin_unary(BuiltinUnary::Count, direct::read(r1)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 7, value); }
    'b37: {
    break 'b37;
    }
    if ctx.direct_holds(BinaryOp::Less, direct::read(locals[4])?, direct::read(locals[7])?)? { budget = budget.checked_sub(1)?; continue 'l18; }
    break 'l18; }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 7);
    'b48: {
    break 'b48;
    }
    return Some(ctx.direct_const(f, ConstId(10))?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\traits_of
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f20::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(7, value); }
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
pub fn fast_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F20.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F20.give_up(); return None; }
    let value = fast_u0_f20_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F20.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f20_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_named_native(f, (SymbolId(8), 0), &[locals[0]])?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_dup(direct::read(locals[1])?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    'b6: {
    if ctx.direct_truthy(direct::read(locals[1])?) { break 'b6; }
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 2)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\traits_recursive
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f21::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(17, value); }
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
            let Some(a0) = ctx.direct_peek(Reg(2)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(11, Reg(8), value) { return exit; }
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
pub fn fast_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F21.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F21.give_up(); return None; }
    let value = fast_u0_f21_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F21.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f21_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 8];
    let mut rc_mask: u64 = 0;
    let mut it7 = Iter::new();
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_named_native(f, (SymbolId(8), 0), &[locals[0]])?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_dup(direct::read(locals[1])?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    'b6: {
    if ctx.direct_truthy(direct::read(locals[1])?) { break 'b6; }
    { let value = ctx.direct_const(f, ConstId(11))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    }
    { let value = direct::take_slot(&mut locals, &mut rc_mask, 2)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 3, value); }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(locals[3])?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 4, value); }
    { let subject = direct::read(locals[4])?; ctx.direct_iter_start(&mut it7, &mut locals, &mut rc_mask, 5, subject)?; }
    'b14: {
    'l10: loop {
    if !ctx.direct_iter_next(&mut it7, &mut locals, &mut rc_mask, 5, 6)? { break 'b14; }
    if RESTARTS_U0_F21.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>)?; let value = fast_u0_f21::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth + 1, direct::read(locals[6])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 7, value); }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[3])?, direct::read(locals[7])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 3, value); }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 7);
    continue 'l10;
    break 'l10; }
    }
    ctx.direct_iter_end(&mut locals, &mut rc_mask, 5);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 4);
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 3)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\has_method
pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f22::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(5, value); }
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
pub fn fast_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F22.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F22.give_up(); return None; }
    let value = fast_u0_f22_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F22.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f22_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_dup(direct::read(r1)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_named_native(f, (SymbolId(10), 0), &[locals[0], locals[1]])?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0); direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 2)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\object_id
pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f23::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(7, value); }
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
pub fn fast_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F23.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F23.give_up(); return None; }
    let value = fast_u0_f23_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F23.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f23_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = ctx.direct_builtin_unary(BuiltinUnary::ObjectId, direct::read(r0)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b6: {
    break 'b6;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\class_of
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f24::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(7, value); }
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
pub fn fast_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F24.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F24.give_up(); return None; }
    let value = fast_u0_f24_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F24.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f24_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = ctx.direct_builtin_unary(BuiltinUnary::GetClass, direct::read(r0)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b6: {
    break 'b6;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\nullish
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f25::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(7, value); }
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
pub fn fast_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F25.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F25.give_up(); return None; }
    let value = fast_u0_f25_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F25.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f25_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = VmVal::from_bool(ctx.direct_type_check(TypeMask(1), direct::read(r0)?)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b6: {
    break 'b6;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\keys_of
pub fn phera_aot_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f26::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(8, value); }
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
pub fn fast_u0_f26<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F26.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F26.give_up(); return None; }
    let value = fast_u0_f26_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F26.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f26_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_native(f, SymbolId(15), &[locals[0]])?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    'b7: {
    break 'b7;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\shout
pub fn phera_aot_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f27::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(8, value); }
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
pub fn fast_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F27.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F27.give_up(); return None; }
    let value = fast_u0_f27_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F27.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f27_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_native(f, SymbolId(17), &[locals[0]])?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    'b7: {
    break 'b7;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\seen
pub fn phera_aot_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f28::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(14, value); }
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
pub fn fast_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F28.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F28.give_up(); return None; }
    let value = fast_u0_f28_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F28.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f28_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    'b4: {
    { let value = ctx.direct_native_method(f, MethodSiteId(0), direct::read(r0)?, &[direct::read(r1)?])?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    break 'b4;
    }
    'b11: {
    if !(ctx.direct_truthy(direct::read(locals[0])?)) { break 'b11; }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    'b10: {
    { let value = ctx.direct_native_method(f, MethodSiteId(1), direct::read(r0)?, &[direct::read(r1)?])?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    break 'b10;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    return Some(ctx.direct_const(f, ConstId(12))?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\stored
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f29::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(5, value); }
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
pub fn fast_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F29.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F29.give_up(); return None; }
    let value = fast_u0_f29_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F29.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f29_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    'b4: {
    { let value = ctx.direct_native_method(f, MethodSiteId(0), direct::read(r0)?, &[direct::read(r1)?])?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    break 'b4;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\year_of
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f30::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(6, value); }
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
            let Some(receiver) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f10::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(1)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(1, Reg(1), value) { return exit; }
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
pub fn fast_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F30.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F30.give_up(); return None; }
    let value = fast_u0_f30_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F30.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f30_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_const(f, ConstId(13))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b5: {
    if RESTARTS_U0_F10.off() { return None; }
    { let receiver = direct::read(r0)?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f10::<false>)?; let value = fast_u0_f10::<G>(ctx, g, receiver, DirectClass::NONE, depth + 1, direct::read(locals[0])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    break 'b5;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\n_of
pub fn phera_aot_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f31::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
            let Some(receiver) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f4::<false>) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(0, Reg(1), value) { return exit; }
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
pub fn fast_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F31.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F31.give_up(); return None; }
    let value = fast_u0_f31_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F31.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f31_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    'b3: {
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = direct::read(r0)?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, receiver, DirectClass::NONE, depth + 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    break 'b3;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\label_of
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f32::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
            let Some(receiver) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f5::<false>) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(0, Reg(1), value) { return exit; }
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
pub fn fast_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F32.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F32.give_up(); return None; }
    let value = fast_u0_f32_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F32.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f32_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    'b3: {
    if RESTARTS_U0_F5.off() { return None; }
    { let receiver = direct::read(r0)?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f5::<false>)?; let value = fast_u0_f5::<G>(ctx, g, receiver, DirectClass::NONE, depth + 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    break 'b3;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\late_of
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f33::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
            let Some(receiver) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(0, Reg(1), value) { return exit; }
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
pub fn fast_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F33.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F33.give_up(); return None; }
    let value = fast_u0_f33_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F33.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f33_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    'b3: {
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = direct::read(r0)?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, receiver, DirectClass::NONE, depth + 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    break 'b3;
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\extra_of
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f34::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(2, value); }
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
pub fn fast_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F34.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F34.give_up(); return None; }
    let value = fast_u0_f34_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F34.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f34_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_prop(f, PathId(0), direct::read(r0)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\drive
pub fn phera_aot_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f35::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(18, value); }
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
            let Some(a0) = ctx.direct_peek(Reg(4)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(6, Reg(8), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(12)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(12));
            if let Err(exit) = ctx.direct_result_val(8, Reg(9), value) { return exit; }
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
pub fn fast_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F35.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F35.give_up(); return None; }
    let value = fast_u0_f35_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F35.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f35_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 9];
    let mut rc_mask: u64 = 0;
    let mut it7 = Iter::new();
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip16 = false;
    let res = (|| -> Option<VmVal> {
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = VmVal::from_i48_unchecked(0i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    skip16 = true;
    'l3: loop {
    'b16: {
    if skip16 { skip16 = false; break 'b16; }
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    { let subject = direct::read(locals[2])?; ctx.direct_iter_start(&mut it7, &mut locals, &mut rc_mask, 3, subject)?; }
    'b13: {
    'l5: loop {
    if !ctx.direct_iter_next(&mut it7, &mut locals, &mut rc_mask, 3, 4)? { break 'b13; }
    if RESTARTS_U0_F31.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>)?; let value = fast_u0_f31::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth + 1, direct::read(locals[4])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 5, value); }
    { let value = VmVal::from_i48_unchecked(3i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 6, value); }
    if RESTARTS_U0_F11.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>)?; let value = fast_u0_f11::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth + 1, direct::read(locals[6])?)?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 6); direct::set_slot(ctx, &mut locals, &mut rc_mask, 7, value); }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[5])?, direct::read(locals[7])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 5, value); }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[0])?, direct::read(locals[5])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 5);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 7);
    continue 'l5;
    break 'l5; }
    }
    ctx.direct_iter_end(&mut locals, &mut rc_mask, 3);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 2);
    { let value = ctx.direct_inc_dec(IncDec::PostIncrement, &mut locals, &mut rc_mask, 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 8, value); }
    }
    if ctx.direct_holds(BinaryOp::Less, direct::read(locals[1])?, direct::read(r1)?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A10\run
pub fn phera_aot_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b617: {    'b615: {    'b614: {    'b612: {    'b609: {    'b608: {    'b607: {    'b606: {    'b604: {    'b601: {    'b599: {    'b597: {    'b596: {    'b595: {    'b593: {    'b591: {    'b590: {    'b589: {    'b586: {    'b584: {    'b583: {    'b582: {    'b579: {    'b578: {    'b577: {    'b576: {    'b574: {    'b571: {    'b570: {    'b569: {    'b568: {    'b566: {    'b563: {    'b561: {    'b559: {    'b558: {    'b557: {    'b556: {    'b554: {    'b551: {    'b550: {    'b549: {    'b548: {    'b546: {    'b543: {    'b542: {    'b541: {    'b540: {    'b539: {    'b535: {    'b532: {    'b530: {    'b527: {    'b526: {    'b525: {    'b524: {    'b522: {    'b519: {    'b518: {    'b517: {    'b516: {    'b514: {    'b511: {    'b510: {    'b508: {    'b506: {    'b505: {    'b503: {    'b500: {    'b499: {    'b495: {    'b493: {    'b489: {    'b487: {    'b484: {    'b483: {    'b481: {    'b478: {    'b477: {    'b475: {    'b473: {    'b467: {    'b465: {    'b464: {    'b462: {    'b460: {    'b459: {    'b457: {    'b455: {    'b454: {    'b452: {    'b450: {    'b449: {    'b446: {    'b444: {    'b441: {    'b440: {    'b438: {    'b435: {    'b434: {    'b433: {    'b429: {    'b427: {    'b426: {    'b425: {    'b424: {    'b423: {    'b421: {    'b419: {    'b418: {    'b417: {    'b416: {    'b415: {    'b414: {    'b413: {    'b411: {    'b408: {    'b407: {    'b406: {    'b405: {    'b403: {    'b400: {    'b399: {    'b398: {    'b397: {    'b396: {    'b392: {    'b389: {    'b387: {    'b383: {    'b381: {    'b378: {    'b377: {    'b373: {    'b370: {    'b369: {    'b365: {    'b362: {    'b361: {    'b358: {    'b355: {    'b354: {    'b350: {    'b348: {    'b347: {    'b345: {    'b343: {    'b342: {    'b340: {    'b339: {    'b337: {    'b334: {    'b333: {    'b331: {    'b330: {    'b327: {    'b324: {    'b323: {    'b319: {    'b316: {    'b315: {    'b312: {    'b311: {    'b310: {    'b309: {    'b306: {    'b305: {    'b303: {    'b302: {    'b300: {    'b299: {    'b297: {    'b295: {    'b294: {    'b293: {    'b292: {    'b291: {    'b289: {    'b286: {    'b285: {    'b284: {    'b283: {    'b282: {    'b278: {    'b275: {    'b273: {    'b270: {    'b267: {    'b266: {    'b264: {    'b263: {    'b262: {    'b261: {    'b260: {    'b259: {    'b258: {    'b253: {    'b250: {    'b249: {    'b247: {    'b246: {    'b245: {    'b244: {    'b243: {    'b242: {    'b241: {    'b236: {    'b233: {    'b231: {    'b228: {    'b225: {    'b222: {    'b221: {    'b220: {    'b219: {    'b216: {    'b214: {    'b210: {    'b206: {    'b204: {    'b203: {    'b202: {    'b200: {    'b197: {    'b196: {    'b194: {    'b193: {    'b192: {    'b191: {    'b190: {    'b189: {    'b188: {    'b183: {    'b180: {    'b179: {    'b177: {    'b176: {    'b175: {    'b174: {    'b173: {    'b172: {    'b171: {    'b166: {    'b163: {    'b162: {    'b159: {    'b158: {    'b157: {    'b156: {    'b155: {    'b154: {    'b150: {    'b147: {    'b146: {    'b143: {    'b140: {    'b139: {    'b135: {    'b132: {    'b131: {    'b127: {    'b124: {    'b123: {    'b119: {    'b116: {    'b115: {    'b110: {    'b107: {    'b106: {    'b101: {    'b99: {    'b96: {    'b93: {    'b92: {    'b91: {    'b89: {    'b87: {    'b83: {    'b79: {    'b75: {    'b74: {    'b73: {    'b72: {    'b70: {    'b68: {    'b65: {    'b60: {    'b57: {    'b56: {    'b54: {    'b52: {    'b48: {    'b42: {    'b41: {    'b40: {    'b39: {    'b37: {    'b35: {    'b32: {    'b31: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b14: {    'b11: {    'b10: {    'b8: {    'b4: {    'b2: {    'b1: {    'b0: {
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
        159 => break 'b159,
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
        219 => break 'b219,
        220 => break 'b220,
        221 => break 'b221,
        222 => break 'b222,
        225 => break 'b225,
        228 => break 'b228,
        231 => break 'b231,
        233 => break 'b233,
        236 => break 'b236,
        241 => break 'b241,
        242 => break 'b242,
        243 => break 'b243,
        244 => break 'b244,
        245 => break 'b245,
        246 => break 'b246,
        247 => break 'b247,
        249 => break 'b249,
        250 => break 'b250,
        253 => break 'b253,
        258 => break 'b258,
        259 => break 'b259,
        260 => break 'b260,
        261 => break 'b261,
        262 => break 'b262,
        263 => break 'b263,
        264 => break 'b264,
        266 => break 'b266,
        267 => break 'b267,
        270 => break 'b270,
        273 => break 'b273,
        275 => break 'b275,
        278 => break 'b278,
        282 => break 'b282,
        283 => break 'b283,
        284 => break 'b284,
        285 => break 'b285,
        286 => break 'b286,
        289 => break 'b289,
        291 => break 'b291,
        292 => break 'b292,
        293 => break 'b293,
        294 => break 'b294,
        295 => break 'b295,
        297 => break 'b297,
        299 => break 'b299,
        300 => break 'b300,
        302 => break 'b302,
        303 => break 'b303,
        305 => break 'b305,
        306 => break 'b306,
        309 => break 'b309,
        310 => break 'b310,
        311 => break 'b311,
        312 => break 'b312,
        315 => break 'b315,
        316 => break 'b316,
        319 => break 'b319,
        323 => break 'b323,
        324 => break 'b324,
        327 => break 'b327,
        330 => break 'b330,
        331 => break 'b331,
        333 => break 'b333,
        334 => break 'b334,
        337 => break 'b337,
        339 => break 'b339,
        340 => break 'b340,
        342 => break 'b342,
        343 => break 'b343,
        345 => break 'b345,
        347 => break 'b347,
        348 => break 'b348,
        350 => break 'b350,
        354 => break 'b354,
        355 => break 'b355,
        358 => break 'b358,
        361 => break 'b361,
        362 => break 'b362,
        365 => break 'b365,
        369 => break 'b369,
        370 => break 'b370,
        373 => break 'b373,
        377 => break 'b377,
        378 => break 'b378,
        381 => break 'b381,
        383 => break 'b383,
        387 => break 'b387,
        389 => break 'b389,
        392 => break 'b392,
        396 => break 'b396,
        397 => break 'b397,
        398 => break 'b398,
        399 => break 'b399,
        400 => break 'b400,
        403 => break 'b403,
        405 => break 'b405,
        406 => break 'b406,
        407 => break 'b407,
        408 => break 'b408,
        411 => break 'b411,
        413 => break 'b413,
        414 => break 'b414,
        415 => break 'b415,
        416 => break 'b416,
        417 => break 'b417,
        418 => break 'b418,
        419 => break 'b419,
        421 => break 'b421,
        423 => break 'b423,
        424 => break 'b424,
        425 => break 'b425,
        426 => break 'b426,
        427 => break 'b427,
        429 => break 'b429,
        433 => break 'b433,
        434 => break 'b434,
        435 => break 'b435,
        438 => break 'b438,
        440 => break 'b440,
        441 => break 'b441,
        444 => break 'b444,
        446 => break 'b446,
        449 => break 'b449,
        450 => break 'b450,
        452 => break 'b452,
        454 => break 'b454,
        455 => break 'b455,
        457 => break 'b457,
        459 => break 'b459,
        460 => break 'b460,
        462 => break 'b462,
        464 => break 'b464,
        465 => break 'b465,
        467 => break 'b467,
        473 => break 'b473,
        475 => break 'b475,
        477 => break 'b477,
        478 => break 'b478,
        481 => break 'b481,
        483 => break 'b483,
        484 => break 'b484,
        487 => break 'b487,
        489 => break 'b489,
        493 => break 'b493,
        495 => break 'b495,
        499 => break 'b499,
        500 => break 'b500,
        503 => break 'b503,
        505 => break 'b505,
        506 => break 'b506,
        508 => break 'b508,
        510 => break 'b510,
        511 => break 'b511,
        514 => break 'b514,
        516 => break 'b516,
        517 => break 'b517,
        518 => break 'b518,
        519 => break 'b519,
        522 => break 'b522,
        524 => break 'b524,
        525 => break 'b525,
        526 => break 'b526,
        527 => break 'b527,
        530 => break 'b530,
        532 => break 'b532,
        535 => break 'b535,
        539 => break 'b539,
        540 => break 'b540,
        541 => break 'b541,
        542 => break 'b542,
        543 => break 'b543,
        546 => break 'b546,
        548 => break 'b548,
        549 => break 'b549,
        550 => break 'b550,
        551 => break 'b551,
        554 => break 'b554,
        556 => break 'b556,
        557 => break 'b557,
        558 => break 'b558,
        559 => break 'b559,
        561 => break 'b561,
        563 => break 'b563,
        566 => break 'b566,
        568 => break 'b568,
        569 => break 'b569,
        570 => break 'b570,
        571 => break 'b571,
        574 => break 'b574,
        576 => break 'b576,
        577 => break 'b577,
        578 => break 'b578,
        579 => break 'b579,
        582 => break 'b582,
        583 => break 'b583,
        584 => break 'b584,
        586 => break 'b586,
        589 => break 'b589,
        590 => break 'b590,
        591 => break 'b591,
        593 => break 'b593,
        595 => break 'b595,
        596 => break 'b596,
        597 => break 'b597,
        599 => break 'b599,
        601 => break 'b601,
        604 => break 'b604,
        606 => break 'b606,
        607 => break 'b607,
        608 => break 'b608,
        609 => break 'b609,
        612 => break 'b612,
        614 => break 'b614,
        615 => break 'b615,
        617 => break 'b617,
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
    if let Err(exit) = ctx.send_value(2, Reg(13)) { return exit; }
    if let Err(exit) = ctx.call_prepared(3, Reg(13)) { return exit; }
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 5 }; }
    if ctx.load_int(Reg(13), 0i64) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.assign_reg(6, Reg(0), Reg(13)) { return exit; }
    break 'b37;
    }
    if ctx.load_int(Reg(57), 10i64) { return CompiledExit::Destructors { ip: 9 }; }
    'c9: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(9, Reg(14), value) { return exit; }
            break 'c9;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(9, FunctionId(10), (Reg(57), 1), (false, Reg(14)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(10, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.load_const(12, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(13, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 15 }; }
    if ctx.load_int(Reg(57), 0i64) { return CompiledExit::Destructors { ip: 16 }; }
    'c16: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(16, Reg(14), value) { return exit; }
            break 'c16;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(16, FunctionId(10), (Reg(57), 1), (false, Reg(14)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(17, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 22 }; }
    if ctx.load_int(Reg(57), 12345i64) { return CompiledExit::Destructors { ip: 23 }; }
    'c23: {
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(11), 1, phera_aot_u0_f12::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(23, Reg(14), value) { return exit; }
            break 'c23;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(23, FunctionId(11), (Reg(57), 1), (false, Reg(14)), phera_aot_u0_f12::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(24, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(14), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(27, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 29 }; }
    if ctx.load_int(Reg(57), 1000i64) { return CompiledExit::Destructors { ip: 30 }; }
    'c30: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 1, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(30, Reg(14), value) { return exit; }
            break 'c30;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(30, FunctionId(12), (Reg(57), 1), (false, Reg(14)), phera_aot_u0_f13::<G>) { return exit; }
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
    if ctx.load_int(Reg(57), 1i64) { return CompiledExit::Destructors { ip: 40 }; }
    }
    if ctx.load_int(Reg(58), 10i64) { return CompiledExit::Destructors { ip: 41 }; }
    }
    'c41: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(41, Reg(16), value) { return exit; }
            break 'c41;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(41, FunctionId(13), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(42, Reg(16)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(43, Reg(16), SymbolId(25)) { return exit; }
    if ctx.load_int(Reg(17), 2i64) { return CompiledExit::Destructors { ip: 45 }; }
    if let Err(exit) = ctx.binary_op(45, BinaryOp::ShiftRight, Reg(57), Reg(16), Reg(17)) { return exit; }
    if ctx.load_int(Reg(58), 3i64) { return CompiledExit::Destructors { ip: 47 }; }
    'c47: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(47, Reg(16), value) { return exit; }
            break 'c47;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(47, FunctionId(13), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(48, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(49, Reg(57), ConstId(16)) { return exit; }
    if ctx.load_int(Reg(58), 2i64) { return CompiledExit::Destructors { ip: 51 }; }
    'c51: {
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(13), 2, phera_aot_u0_f14::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f14::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(51, Reg(16), value) { return exit; }
            break 'c51;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(51, FunctionId(13), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f14::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(52, Reg(16)) { return exit; }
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
    if let Err(exit) = ctx.binary_op(58, BinaryOp::Subtract, Reg(57), Reg(16), Reg(17)) { return exit; }
    'c59: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(59, Reg(16), value) { return exit; }
            break 'c59;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(59, FunctionId(15), (Reg(57), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(60, Reg(16)) { return exit; }
    if let Err(exit) = ctx.fetch_constant(61, Reg(16), SymbolId(25)) { return exit; }
    if ctx.load_int(Reg(17), 2i64) { return CompiledExit::Destructors { ip: 63 }; }
    if let Err(exit) = ctx.binary_op(63, BinaryOp::Subtract, Reg(57), Reg(16), Reg(17)) { return exit; }
    'c64: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(64, Reg(16), value) { return exit; }
            break 'c64;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(64, FunctionId(15), (Reg(57), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(65, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(66, Reg(57), ConstId(16)) { return exit; }
    'c67: {
    if !G && !RESTARTS_U0_F16.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(15), 1, phera_aot_u0_f16::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f16::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(67, Reg(16), value) { return exit; }
            break 'c67;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(67, FunctionId(15), (Reg(57), 1), (false, Reg(16)), phera_aot_u0_f16::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(68, Reg(16)) { return exit; }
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
    if ctx.load_int(Reg(57), 0i64) { return CompiledExit::Destructors { ip: 73 }; }
    }
    if ctx.load_int(Reg(58), 10i64) { return CompiledExit::Destructors { ip: 74 }; }
    }
    'c74: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(74, Reg(16), value) { return exit; }
            break 'c74;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(74, FunctionId(14), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(75, Reg(16)) { return exit; }
    if ctx.load_int(Reg(57), 5i64) { return CompiledExit::Destructors { ip: 77 }; }
    if ctx.load_int(Reg(58), 1i64) { return CompiledExit::Destructors { ip: 78 }; }
    'c78: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(78, Reg(16), value) { return exit; }
            break 'c78;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(78, FunctionId(14), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(79, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(80, Reg(57), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.load_const(81, Reg(58), ConstId(18)) { return exit; }
    'c82: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(82, Reg(16), value) { return exit; }
            break 'c82;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(82, FunctionId(14), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(83, Reg(16)) { return exit; }
    if let Err(exit) = ctx.load_const(84, Reg(57), ConstId(19)) { return exit; }
    if ctx.load_int(Reg(58), 3i64) { return CompiledExit::Destructors { ip: 86 }; }
    'c86: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 2, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(86, Reg(16), value) { return exit; }
            break 'c86;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(86, FunctionId(14), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(87, Reg(16)) { return exit; }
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
    if ctx.load_int(Reg(57), 10i64) { return CompiledExit::Destructors { ip: 92 }; }
    }
    'c92: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(92, Reg(16), value) { return exit; }
            break 'c92;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(92, FunctionId(16), (Reg(57), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(93, Reg(16)) { return exit; }
    if ctx.load_int(Reg(57), 20000i64) { return CompiledExit::Destructors { ip: 95 }; }
    'c95: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(95, Reg(16), value) { return exit; }
            break 'c95;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(95, FunctionId(16), (Reg(57), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(96, Reg(16)) { return exit; }
    if ctx.load_int(Reg(57), 40000i64) { return CompiledExit::Destructors { ip: 98 }; }
    'c98: {
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(16), 1, phera_aot_u0_f17::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f17::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(98, Reg(16), value) { return exit; }
            break 'c98;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(98, FunctionId(16), (Reg(57), 1), (false, Reg(16)), phera_aot_u0_f17::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(99, Reg(16)) { return exit; }
    if let Err(exit) = ctx.call_prepared(100, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 102 }; }
    if ctx.load_int(Reg(57), 3i64) { return CompiledExit::Destructors { ip: 103 }; }
    if ctx.load_int(Reg(58), 4i64) { return CompiledExit::Destructors { ip: 104 }; }
    if let Err(exit) = ctx.load_const(104, Reg(59), ConstId(20)) { return exit; }
    'c105: {
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(17), 3, phera_aot_u0_f18::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            let Some(a2) = ctx.direct_peek(Reg(59)) else { break 'direct None };
            fast_u0_f18::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1, a2)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            ctx.direct_consume(Reg(59));
            if let Err(exit) = ctx.direct_result_val(105, Reg(16), value) { return exit; }
            break 'c105;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(105, FunctionId(17), (Reg(57), 3), (false, Reg(16)), phera_aot_u0_f18::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(106, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 108 }; }
    if let Err(exit) = ctx.load_const(108, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(109, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 111 }; }
    if ctx.load_int(Reg(57), 0i64) { return CompiledExit::Destructors { ip: 112 }; }
    if ctx.load_int(Reg(58), 4i64) { return CompiledExit::Destructors { ip: 113 }; }
    if let Err(exit) = ctx.load_const(113, Reg(59), ConstId(21)) { return exit; }
    'c114: {
    if !G && !RESTARTS_U0_F18.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(17), 3, phera_aot_u0_f18::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            let Some(a2) = ctx.direct_peek(Reg(59)) else { break 'direct None };
            fast_u0_f18::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1, a2)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            ctx.direct_consume(Reg(59));
            if let Err(exit) = ctx.direct_result_val(114, Reg(16), value) { return exit; }
            break 'c114;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(114, FunctionId(17), (Reg(57), 3), (false, Reg(16)), phera_aot_u0_f18::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(115, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 117 }; }
    if let Err(exit) = ctx.load_const(117, Reg(16), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(118, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 120 }; }
    if let Err(exit) = ctx.load_const(120, Reg(57), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.load_const(121, Reg(58), ConstId(11)) { return exit; }
    'c122: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(122, Reg(16), value) { return exit; }
            break 'c122;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(122, FunctionId(18), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(123, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 125 }; }
    if let Err(exit) = ctx.load_const(125, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(126, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 128 }; }
    if let Err(exit) = ctx.load_const(128, Reg(57), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.load_const(129, Reg(58), ConstId(24)) { return exit; }
    'c130: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(130, Reg(16), value) { return exit; }
            break 'c130;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(130, FunctionId(18), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(131, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 133 }; }
    if let Err(exit) = ctx.load_const(133, Reg(16), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(134, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 136 }; }
    if let Err(exit) = ctx.load_const(136, Reg(57), ConstId(25)) { return exit; }
    if let Err(exit) = ctx.load_const(137, Reg(58), ConstId(26)) { return exit; }
    'c138: {
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(18), 2, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(138, Reg(16), value) { return exit; }
            break 'c138;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(138, FunctionId(18), (Reg(57), 2), (false, Reg(16)), phera_aot_u0_f19::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(139, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 141 }; }
    if let Err(exit) = ctx.load_const(141, Reg(16), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(142, Reg(16)) { return exit; }
    }
    if ctx.clear_reg(Reg(16)) { return CompiledExit::Destructors { ip: 144 }; }
    if let Err(exit) = ctx.load_const(144, Reg(57), ConstId(27)) { return exit; }
    'c145: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 1, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(145, Reg(16), value) { return exit; }
            break 'c145;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(145, FunctionId(10), (Reg(57), 1), (false, Reg(16)), phera_aot_u0_f11::<G>) { return exit; }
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
    break 'b236;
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
    if let Err(exit) = ctx.call_prepared_known(157, Reg(57), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c158: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(158, Reg(18), value) { return exit; }
            break 'c158;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(158, FunctionId(19), (Reg(57), 1), (false, Reg(18)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 160 }; }
    if let Err(exit) = ctx.send_take(160, Reg(18)) { return exit; }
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
    if let Err(exit) = ctx.load_const(168, Reg(57), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(169, Reg(60), ConstId(30)) { return exit; }
    'c170: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(60)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(60));
            if let Err(exit) = ctx.direct_result_val(170, Reg(58), value) { return exit; }
            break 'c170;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(170, FunctionId(19), (Reg(60), 1), (false, Reg(58)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(171, SymbolId(34), (Reg(57), 2), Reg(17), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.load_const(175, Reg(57), ConstId(30)) { return exit; }
    }
    'c176: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(176, Reg(18), value) { return exit; }
            break 'c176;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(176, FunctionId(19), (Reg(57), 1), (false, Reg(18)), phera_aot_u0_f20::<G>) { return exit; }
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
    if let Err(exit) = ctx.load_const(185, Reg(57), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(186, Reg(60), ConstId(31)) { return exit; }
    'c187: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(60)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(60));
            if let Err(exit) = ctx.direct_result_val(187, Reg(58), value) { return exit; }
            break 'c187;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(187, FunctionId(20), (Reg(60), 1), (false, Reg(58)), phera_aot_u0_f21::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(188, SymbolId(34), (Reg(57), 2), Reg(17), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.load_const(192, Reg(57), ConstId(31)) { return exit; }
    }
    'c193: {
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(20), 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(193, Reg(18), value) { return exit; }
            break 'c193;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(193, FunctionId(20), (Reg(57), 1), (false, Reg(18)), phera_aot_u0_f21::<G>) { return exit; }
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
    if let Err(exit) = ctx.call_prepared_known(203, Reg(57), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(204, Reg(58), ConstId(32)) { return exit; }
    'c205: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(205, Reg(18), value) { return exit; }
            break 'c205;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(205, FunctionId(21), (Reg(57), 2), (false, Reg(18)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(206, Reg(18)) { return exit; }
    if let Err(exit) = ctx.load_const(207, Reg(57), ConstId(30)) { return exit; }
    if let Err(exit) = ctx.load_const(208, Reg(58), ConstId(33)) { return exit; }
    'c209: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(209, Reg(17), value) { return exit; }
            break 'c209;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(209, FunctionId(21), (Reg(57), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(210, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(211, Reg(57), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.load_const(212, Reg(58), ConstId(34)) { return exit; }
    'c213: {
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(21), 2, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(213, Reg(17), value) { return exit; }
            break 'c213;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(213, FunctionId(21), (Reg(57), 2), (false, Reg(17)), phera_aot_u0_f22::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(214, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(215, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(216, &[Reg(18), Reg(17)]) { return exit; }
    match ctx.init_call(218, SymbolId(23)) {
        Ok(219) => {}
        Ok(220) => { break 'b220; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(219, SymbolId(33)) {
        Ok(220) => {}
        Ok(221) => { break 'b221; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(220, Reg(57), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c221: {
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(23), 1, phera_aot_u0_f24::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f24::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(221, Reg(18), value) { return exit; }
            break 'c221;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(221, FunctionId(23), (Reg(57), 1), (false, Reg(18)), phera_aot_u0_f24::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(222, Reg(18)) { return exit; }
    if ctx.load_null(Reg(57)) { return CompiledExit::Destructors { ip: 224 }; }
    'c224: {
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(24), 1, phera_aot_u0_f25::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f25::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(224, Reg(17), value) { return exit; }
            break 'c224;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(224, FunctionId(24), (Reg(57), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(225, Reg(17)) { return exit; }
    if ctx.load_int(Reg(57), 0i64) { return CompiledExit::Destructors { ip: 227 }; }
    'c227: {
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(24), 1, phera_aot_u0_f25::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f25::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(227, Reg(17), value) { return exit; }
            break 'c227;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(227, FunctionId(24), (Reg(57), 1), (false, Reg(17)), phera_aot_u0_f25::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(228, Reg(17)) { return exit; }
    if let Err(exit) = ctx.load_const(229, Reg(57), ConstId(35)) { return exit; }
    'c230: {
    if !G && !RESTARTS_U0_F26.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(25), 1, phera_aot_u0_f26::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f26::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(230, Reg(17), value) { return exit; }
            break 'c230;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(230, FunctionId(25), (Reg(57), 1), (false, Reg(17)), phera_aot_u0_f26::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(231, Reg(17)) { return exit; }
    if let Err(exit) = ctx.call_prepared(232, Reg(17)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(233, &[Reg(18), Reg(17)]) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(235, IncDec::PostIncrement, Reg(19), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(236, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(154) { return exit; } state = 154; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.guard_builtin(237) {
        Ok(238) => {}
        Ok(243) => { break 'b243; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(238, Reg(57), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(239, Reg(60), ConstId(36)) { return exit; }
    'c240: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(60)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(60));
            if let Err(exit) = ctx.direct_result_val(240, Reg(58), value) { return exit; }
            break 'c240;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(240, FunctionId(19), (Reg(60), 1), (false, Reg(58)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(241, SymbolId(34), (Reg(57), 2), Reg(20), CallResult::Used) { return exit; }
    }
    break 'b249;
    }
    match ctx.init_call(243, SymbolId(31)) {
        Ok(244) => {}
        Ok(245) => { break 'b245; }
        Ok(246) => { break 'b246; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(244, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(245, Reg(57), ConstId(36)) { return exit; }
    }
    'c246: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(246, Reg(21), value) { return exit; }
            break 'c246;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(246, FunctionId(19), (Reg(57), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(247, Reg(21)) { return exit; }
    if let Err(exit) = ctx.call_prepared(248, Reg(20)) { return exit; }
    }
    if let Err(exit) = ctx.echo(249, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 251 }; }
    if let Err(exit) = ctx.load_const(251, Reg(20), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(252, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 254 }; }
    match ctx.guard_builtin(254) {
        Ok(255) => {}
        Ok(260) => { break 'b260; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(255, Reg(57), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.load_const(256, Reg(60), ConstId(36)) { return exit; }
    'c257: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(60)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(60));
            if let Err(exit) = ctx.direct_result_val(257, Reg(58), value) { return exit; }
            break 'c257;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(257, FunctionId(19), (Reg(60), 1), (false, Reg(58)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(258, SymbolId(34), (Reg(57), 2), Reg(20), CallResult::Used) { return exit; }
    }
    break 'b266;
    }
    match ctx.init_call(260, SymbolId(31)) {
        Ok(261) => {}
        Ok(262) => { break 'b262; }
        Ok(263) => { break 'b263; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(261, ConstId(28)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(262, Reg(57), ConstId(36)) { return exit; }
    }
    'c263: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(263, Reg(21), value) { return exit; }
            break 'c263;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(263, FunctionId(19), (Reg(57), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(264, Reg(21)) { return exit; }
    if let Err(exit) = ctx.call_prepared(265, Reg(20)) { return exit; }
    }
    if let Err(exit) = ctx.echo(266, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 268 }; }
    if let Err(exit) = ctx.load_const(268, Reg(20), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(269, Reg(20)) { return exit; }
    }
    if ctx.clear_reg(Reg(20)) { return CompiledExit::Destructors { ip: 271 }; }
    if let Err(exit) = ctx.load_const(271, Reg(57), ConstId(37)) { return exit; }
    'c272: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(272, Reg(21), value) { return exit; }
            break 'c272;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(272, FunctionId(19), (Reg(57), 1), (false, Reg(21)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 274 }; }
    break 'b292;
    }
    if let Err(exit) = ctx.instance_of(275, Reg(21), Reg(20), SymbolId(7)) { return exit; }
    match ctx.is_truthy(276, Reg(21)) {
        Ok(true) => { break 'b278; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b291;
    }
    if let Err(exit) = ctx.assign_take(278, Reg(1), Reg(20)) { return exit; }
    match ctx.guard_builtin(279) {
        Ok(280) => {}
        Ok(282) => { break 'b282; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(280, BuiltinUnary::GetClass, Reg(22), Reg(1)) { return exit; }
    break 'b285;
    }
    match ctx.init_call(282, SymbolId(12)) {
        Ok(283) => {}
        Ok(284) => { break 'b284; }
        Ok(285) => { break 'b285; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(283, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(284, Reg(22)) { return exit; }
    }
    if let Err(exit) = ctx.echo(285, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 287 }; }
    if let Err(exit) = ctx.load_const(287, Reg(22), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(288, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 290 }; }
    break 'b292;
    }
    return ctx.interpret_at(291);
    }
    match ctx.init_call(292, SymbolId(23)) {
        Ok(293) => {}
        Ok(294) => { break 'b294; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(293, Reg(57), ConstId(38)) { return exit; }
    }
    'c294: {
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(19), 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(294, Reg(22), value) { return exit; }
            break 'c294;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(294, FunctionId(19), (Reg(57), 1), (false, Reg(22)), phera_aot_u0_f20::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(295, Reg(22)) { return exit; }
    if let Err(exit) = ctx.call_prepared(296, Reg(22)) { return exit; }
    }
    if ctx.clear_reg(Reg(22)) { return CompiledExit::Destructors { ip: 298 }; }
    match ctx.new_object(298, SymbolId(39)) {
        Ok(299) => {}
        Ok(300) => { break 'b300; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(299, Reg(22), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(300, Reg(2), Reg(22)) { return exit; }
    match ctx.new_object(301, SymbolId(39)) {
        Ok(302) => {}
        Ok(303) => { break 'b303; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(302, Reg(23), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(303, Reg(3), Reg(23)) { return exit; }
    match ctx.init_call(304, SymbolId(23)) {
        Ok(305) => {}
        Ok(306) => { break 'b306; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c305: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(305, Reg(24), value) { return exit; }
            break 'c305;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(305, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    match ctx.guard_builtin(306) {
        Ok(307) => {}
        Ok(309) => { break 'b309; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(307, BuiltinUnary::ObjectId, Reg(25), Reg(2)) { return exit; }
    break 'b312;
    }
    match ctx.init_call(309, SymbolId(11)) {
        Ok(310) => {}
        Ok(311) => { break 'b311; }
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(310, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(311, Reg(25)) { return exit; }
    }
    if let Err(exit) = ctx.identical(312, Reg(24), (Reg(24), Reg(25)), false) { return exit; }
    if let Err(exit) = ctx.send_value(313, Reg(24)) { return exit; }
    'c314: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(2)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(314, Reg(24), value) { return exit; }
            break 'c314;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(314, FunctionId(22), (Reg(2), 1), (true, Reg(24)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    'c315: {
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(22), 1, phera_aot_u0_f23::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(3)) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(315, Reg(25), value) { return exit; }
            break 'c315;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(315, FunctionId(22), (Reg(3), 1), (true, Reg(25)), phera_aot_u0_f23::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.identical(316, Reg(24), (Reg(24), Reg(25)), true) { return exit; }
    if let Err(exit) = ctx.send_value(317, Reg(24)) { return exit; }
    if let Err(exit) = ctx.call_prepared(318, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(319, &[Reg(25), Reg(24)]) { return exit; }
    if let Err(exit) = ctx.load_const(321, Reg(57), ConstId(39)) { return exit; }
    'c322: {
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(26), 1, phera_aot_u0_f27::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f27::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(322, Reg(24), value) { return exit; }
            break 'c322;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(322, FunctionId(26), (Reg(57), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(323, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 325 }; }
    if let Err(exit) = ctx.load_const(325, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(326, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 328 }; }
    if let Err(exit) = ctx.load_const(328, Reg(24), ConstId(40)) { return exit; }
    return ctx.interpret_at(329);
    }
    if let Err(exit) = ctx.clear_set(330, phera_bytecode::RegisterSet { first: Reg(24), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.load_const(331, Reg(57), ConstId(39)) { return exit; }
    'c332: {
    if !G && !RESTARTS_U0_F27.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(26), 1, phera_aot_u0_f27::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f27::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(332, Reg(24), value) { return exit; }
            break 'c332;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(332, FunctionId(26), (Reg(57), 1), (false, Reg(24)), phera_aot_u0_f27::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(333, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 335 }; }
    if let Err(exit) = ctx.load_const(335, Reg(24), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(336, Reg(24)) { return exit; }
    }
    if ctx.clear_reg(Reg(24)) { return CompiledExit::Destructors { ip: 338 }; }
    match ctx.new_object(338, SymbolId(42)) {
        Ok(339) => {}
        Ok(340) => { break 'b340; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(339, Reg(24)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(340, Reg(4), Reg(24)) { return exit; }
    match ctx.new_object(341, SymbolId(39)) {
        Ok(342) => {}
        Ok(343) => { break 'b343; }
        Ok(345) => { break 'b345; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(26), 5i64) { return CompiledExit::Destructors { ip: 343 }; }
    }
    if let Err(exit) = ctx.send_value(343, Reg(26)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(344, Reg(26), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(345, Reg(5), Reg(26)) { return exit; }
    match ctx.new_object(346, SymbolId(39)) {
        Ok(347) => {}
        Ok(348) => { break 'b348; }
        Ok(350) => { break 'b350; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(27), 6i64) { return CompiledExit::Destructors { ip: 348 }; }
    }
    if let Err(exit) = ctx.send_value(348, Reg(27)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(349, Reg(27), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(350, Reg(6), Reg(27)) { return exit; }
    if let Err(exit) = ctx.load_const(351, Reg(29), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.move_reg(352, Reg(28), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_path(353, PathId(0), Reg(29)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(354, phera_bytecode::RegisterSet { first: Reg(28), others: 1 }) { return exit; }
    }
    if ctx.load_int(Reg(28), 0i64) { return CompiledExit::Destructors { ip: 356 }; }
    if let Err(exit) = ctx.assign_reg(356, Reg(0), Reg(28)) { return exit; }
    break 'b383;
    }
    if let Err(exit) = ctx.move_reg(358, Reg(57), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(359, Reg(58), Reg(5)) { return exit; }
    'c360: {
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(27), 2, phera_aot_u0_f28::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f28::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(360, Reg(29), value) { return exit; }
            break 'c360;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(360, FunctionId(27), (Reg(57), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(361, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 363 }; }
    if let Err(exit) = ctx.load_const(363, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(364, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 366 }; }
    if let Err(exit) = ctx.move_reg(366, Reg(57), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(367, Reg(58), Reg(6)) { return exit; }
    'c368: {
    if !G && !RESTARTS_U0_F28.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(27), 2, phera_aot_u0_f28::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f28::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(368, Reg(29), value) { return exit; }
            break 'c368;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(368, FunctionId(27), (Reg(57), 2), (false, Reg(29)), phera_aot_u0_f28::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(369, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 371 }; }
    if let Err(exit) = ctx.load_const(371, Reg(29), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(372, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 374 }; }
    if let Err(exit) = ctx.move_reg(374, Reg(57), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(375, Reg(58), Reg(5)) { return exit; }
    'c376: {
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(28), 2, phera_aot_u0_f29::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f29::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(376, Reg(29), value) { return exit; }
            break 'c376;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(376, FunctionId(28), (Reg(57), 2), (false, Reg(29)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(377, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 379 }; }
    if let Err(exit) = ctx.load_const(379, Reg(29), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(380, Reg(29)) { return exit; }
    }
    if ctx.clear_reg(Reg(29)) { return CompiledExit::Destructors { ip: 382 }; }
    if let Err(exit) = ctx.inc_dec_local(382, IncDec::PostIncrement, Reg(30), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(383, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(358) { return exit; } state = 358; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(384, Reg(57), Reg(4)) { return exit; }
    if let Err(exit) = ctx.move_reg(385, Reg(58), Reg(6)) { return exit; }
    'c386: {
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(28), 2, phera_aot_u0_f29::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f29::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(386, Reg(32), value) { return exit; }
            break 'c386;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(386, FunctionId(28), (Reg(57), 2), (false, Reg(32)), phera_aot_u0_f29::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(32)) { return CompiledExit::Destructors { ip: 388 }; }
    break 'b414;
    }
    if let Err(exit) = ctx.instance_of(389, Reg(32), Reg(31), SymbolId(45)) { return exit; }
    match ctx.is_truthy(390, Reg(32)) {
        Ok(true) => { break 'b392; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b413;
    }
    if let Err(exit) = ctx.assign_take(392, Reg(1), Reg(31)) { return exit; }
    match ctx.guard_builtin(393) {
        Ok(394) => {}
        Ok(396) => { break 'b396; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(394, BuiltinUnary::GetClass, Reg(33), Reg(1)) { return exit; }
    break 'b399;
    }
    match ctx.init_call(396, SymbolId(12)) {
        Ok(397) => {}
        Ok(398) => { break 'b398; }
        Ok(399) => { break 'b399; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(397, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(398, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(399, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 401 }; }
    if let Err(exit) = ctx.load_const(401, Reg(33), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.echo(402, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 404 }; }
    match ctx.call_method_at(404, MethodSiteId(0), Reg(33)) {
        Ok(405) => {}
        Ok(407) => { break 'b407; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(405, Reg(1), NameId(47)) {
        Ok(406) => {}
        Ok(407) => { break 'b407; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(406, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.echo(407, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 409 }; }
    if let Err(exit) = ctx.load_const(409, Reg(33), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(410, Reg(33)) { return exit; }
    }
    if ctx.clear_reg(Reg(33)) { return CompiledExit::Destructors { ip: 412 }; }
    break 'b414;
    }
    return ctx.interpret_at(413);
    }
    match ctx.new_object(414, SymbolId(46)) {
        Ok(415) => {}
        Ok(416) => { break 'b416; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(415, ConstId(43)) { return exit; }
    }
    match ctx.new_object(416, SymbolId(47)) {
        Ok(417) => {}
        Ok(418) => { break 'b418; }
        Ok(419) => { break 'b419; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(417, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(418, Reg(33)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(419, Reg(33)) { return exit; }
    if let Err(exit) = ctx.call_prepared(420, Reg(34)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(421, Reg(7), Reg(34)) { return exit; }
    match ctx.new_object(422, SymbolId(48)) {
        Ok(423) => {}
        Ok(424) => { break 'b424; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(423, ConstId(45)) { return exit; }
    }
    match ctx.new_object(424, SymbolId(47)) {
        Ok(425) => {}
        Ok(426) => { break 'b426; }
        Ok(427) => { break 'b427; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(425, ConstId(44)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(426, Reg(35)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(427, Reg(35)) { return exit; }
    if let Err(exit) = ctx.call_prepared(428, Reg(36)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(429, Reg(8), Reg(36)) { return exit; }
    if ctx.load_int(Reg(37), 0i64) { return CompiledExit::Destructors { ip: 431 }; }
    if let Err(exit) = ctx.assign_reg(431, Reg(0), Reg(37)) { return exit; }
    break 'b446;
    }
    'c433: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(7)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(433, Reg(38), value) { return exit; }
            break 'c433;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(433, FunctionId(29), (Reg(7), 1), (true, Reg(38)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(434, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 436 }; }
    if let Err(exit) = ctx.load_const(436, Reg(38), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(437, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 439 }; }
    'c439: {
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(29), 1, phera_aot_u0_f30::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(8)) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(439, Reg(38), value) { return exit; }
            break 'c439;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(439, FunctionId(29), (Reg(8), 1), (true, Reg(38)), phera_aot_u0_f30::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(440, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 442 }; }
    if let Err(exit) = ctx.load_const(442, Reg(38), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(443, Reg(38)) { return exit; }
    }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 445 }; }
    if let Err(exit) = ctx.inc_dec_local(445, IncDec::PostIncrement, Reg(39), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(446, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(433) { return exit; } state = 433; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.new_array(447, Reg(40), 4) { return exit; }
    match ctx.new_object(448, SymbolId(39)) {
        Ok(449) => {}
        Ok(450) => { break 'b450; }
        Ok(452) => { break 'b452; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(41), 2i64) { return CompiledExit::Destructors { ip: 450 }; }
    }
    if let Err(exit) = ctx.send_value(450, Reg(41)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(451, Reg(41), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(452, Reg(40), Reg(41)) { return exit; }
    match ctx.new_object(453, SymbolId(33)) {
        Ok(454) => {}
        Ok(455) => { break 'b455; }
        Ok(457) => { break 'b457; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(41), 3i64) { return CompiledExit::Destructors { ip: 455 }; }
    }
    if let Err(exit) = ctx.send_value(455, Reg(41)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(456, Reg(41), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(457, Reg(40), Reg(41)) { return exit; }
    match ctx.new_object(458, SymbolId(39)) {
        Ok(459) => {}
        Ok(460) => { break 'b460; }
        Ok(462) => { break 'b462; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(41), 4i64) { return CompiledExit::Destructors { ip: 460 }; }
    }
    if let Err(exit) = ctx.send_value(460, Reg(41)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(461, Reg(41), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(462, Reg(40), Reg(41)) { return exit; }
    match ctx.new_object(463, SymbolId(33)) {
        Ok(464) => {}
        Ok(465) => { break 'b465; }
        Ok(467) => { break 'b467; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(41), 5i64) { return CompiledExit::Destructors { ip: 465 }; }
    }
    if let Err(exit) = ctx.send_value(465, Reg(41)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(466, Reg(41), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.array_push(467, Reg(40), Reg(41)) { return exit; }
    if let Err(exit) = ctx.assign_take(468, Reg(9), Reg(40)) { return exit; }
    if ctx.clear_reg(Reg(41)) { return CompiledExit::Destructors { ip: 470 }; }
    if ctx.load_int(Reg(42), 0i64) { return CompiledExit::Destructors { ip: 471 }; }
    if let Err(exit) = ctx.assign_reg(471, Reg(0), Reg(42)) { return exit; }
    break 'b495;
    }
    if let Err(exit) = ctx.move_reg(473, Reg(43), Reg(9)) { return exit; }
    if let Err(exit) = ctx.iter_start(474, IterId(44), Reg(43)) { return exit; }
    }
    match ctx.iter_next(475, IterId(44), Reg(10), Target(489)) {
        Ok(476) => {}
        Ok(489) => { break 'b489; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    'c476: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(476, Reg(45), value) { return exit; }
            break 'c476;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(476, FunctionId(30), (Reg(10), 1), (true, Reg(45)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(477, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 479 }; }
    if let Err(exit) = ctx.load_const(479, Reg(45), ConstId(46)) { return exit; }
    if let Err(exit) = ctx.echo(480, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 482 }; }
    'c482: {
    if !G && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(31), 1, phera_aot_u0_f32::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            fast_u0_f32::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(482, Reg(45), value) { return exit; }
            break 'c482;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(482, FunctionId(31), (Reg(10), 1), (true, Reg(45)), phera_aot_u0_f32::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(483, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 485 }; }
    if let Err(exit) = ctx.load_const(485, Reg(45), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(486, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 488 }; }
    if let Some(exit) = ctx.check_yield(475) { return exit; } state = 475; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(489, IterId(44)) { return exit; }
    if ctx.clear_reg(Reg(43)) { return CompiledExit::Destructors { ip: 491 }; }
    if let Err(exit) = ctx.load_const(491, Reg(45), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(492, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 494 }; }
    if let Err(exit) = ctx.inc_dec_local(494, IncDec::PostIncrement, Reg(46), Reg(0)) { return exit; }
    }
    match ctx.compare_int_branch(495, BinaryOp::Less, Reg(0), 2i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(473) { return exit; } state = 473; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(496, Reg(57), Reg(9)) { return exit; }
    if ctx.load_int(Reg(58), 3i64) { return CompiledExit::Destructors { ip: 498 }; }
    'c498: {
    if !G && !RESTARTS_U0_F35.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(34), 2, phera_aot_u0_f35::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(58)) else { break 'direct None };
            fast_u0_f35::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            ctx.direct_consume(Reg(58));
            if let Err(exit) = ctx.direct_result_val(498, Reg(47), value) { return exit; }
            break 'c498;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(498, FunctionId(34), (Reg(57), 2), (false, Reg(47)), phera_aot_u0_f35::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(499, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 501 }; }
    if let Err(exit) = ctx.load_const(501, Reg(47), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(502, Reg(47)) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 504 }; }
    match ctx.new_object(504, SymbolId(52)) {
        Ok(505) => {}
        Ok(506) => { break 'b506; }
        Ok(508) => { break 'b508; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(47), 9i64) { return CompiledExit::Destructors { ip: 506 }; }
    }
    if let Err(exit) = ctx.send_value(506, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(507, Reg(47), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(508, Reg(11), Reg(47)) { return exit; }
    'c509: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(11)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(509, Reg(48), value) { return exit; }
            break 'c509;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(509, FunctionId(30), (Reg(11), 1), (true, Reg(48)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(510, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 512 }; }
    if let Err(exit) = ctx.load_const(512, Reg(48), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.echo(513, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 515 }; }
    match ctx.new_object(515, SymbolId(33)) {
        Ok(516) => {}
        Ok(517) => { break 'b517; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(516, Reg(57), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c517: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(517, Reg(49), value) { return exit; }
            break 'c517;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(517, FunctionId(33), (Reg(57), 1), (false, Reg(49)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(518, Reg(49)) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 520 }; }
    if let Err(exit) = ctx.load_const(520, Reg(48), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(521, Reg(48)) { return exit; }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 523 }; }
    match ctx.new_object(523, SymbolId(39)) {
        Ok(524) => {}
        Ok(525) => { break 'b525; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(524, Reg(57), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c525: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(525, Reg(50), value) { return exit; }
            break 'c525;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(525, FunctionId(33), (Reg(57), 1), (false, Reg(50)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(526, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 528 }; }
    if let Err(exit) = ctx.load_const(528, Reg(49), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(529, Reg(49)) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 531 }; }
    break 'b549;
    }
    if let Err(exit) = ctx.instance_of(532, Reg(49), Reg(48), SymbolId(7)) { return exit; }
    match ctx.is_truthy(533, Reg(49)) {
        Ok(true) => { break 'b535; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b548;
    }
    if let Err(exit) = ctx.assign_take(535, Reg(1), Reg(48)) { return exit; }
    match ctx.guard_builtin(536) {
        Ok(537) => {}
        Ok(539) => { break 'b539; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.builtin_unary(537, BuiltinUnary::GetClass, Reg(50), Reg(1)) { return exit; }
    break 'b542;
    }
    match ctx.init_call(539, SymbolId(12)) {
        Ok(540) => {}
        Ok(541) => { break 'b541; }
        Ok(542) => { break 'b542; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(540, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(541, Reg(50)) { return exit; }
    }
    if let Err(exit) = ctx.echo(542, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 544 }; }
    if let Err(exit) = ctx.load_const(544, Reg(50), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(545, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 547 }; }
    break 'b549;
    }
    return ctx.interpret_at(548);
    }
    'c549: {
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(33), 1, phera_aot_u0_f34::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(11)) else { break 'direct None };
            fast_u0_f34::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(549, Reg(50), value) { return exit; }
            break 'c549;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(549, FunctionId(33), (Reg(11), 1), (true, Reg(50)), phera_aot_u0_f34::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(550, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 552 }; }
    if let Err(exit) = ctx.load_const(552, Reg(50), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(553, Reg(50)) { return exit; }
    }
    if ctx.clear_reg(Reg(50)) { return CompiledExit::Destructors { ip: 555 }; }
    match ctx.init_call(555, SymbolId(23)) {
        Ok(556) => {}
        Ok(557) => { break 'b557; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(556, SymbolId(39)) {
        Ok(557) => {}
        Ok(558) => { break 'b558; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(557, Reg(57), phera_aot_u0_f3::<G>) { return exit; }
    }
    'c558: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(57)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(57));
            if let Err(exit) = ctx.direct_result_val(558, Reg(52), value) { return exit; }
            break 'c558;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(558, FunctionId(32), (Reg(57), 1), (false, Reg(52)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_take(559, Reg(52)) { return exit; }
    if let Err(exit) = ctx.call_prepared(560, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 562 }; }
    break 'b577;
    }
    if let Err(exit) = ctx.instance_of(563, Reg(51), Reg(50), SymbolId(45)) { return exit; }
    match ctx.is_truthy(564, Reg(51)) {
        Ok(true) => { break 'b566; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b576;
    }
    if let Err(exit) = ctx.assign_take(566, Reg(1), Reg(50)) { return exit; }
    match ctx.call_method_at(567, MethodSiteId(1), Reg(52)) {
        Ok(568) => {}
        Ok(570) => { break 'b570; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(568, Reg(1), NameId(47)) {
        Ok(569) => {}
        Ok(570) => { break 'b570; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(569, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.echo(570, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 572 }; }
    if let Err(exit) = ctx.load_const(572, Reg(52), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(573, Reg(52)) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 575 }; }
    break 'b577;
    }
    return ctx.interpret_at(576);
    }
    match ctx.new_object(577, SymbolId(33)) {
        Ok(578) => {}
        Ok(579) => { break 'b579; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(578, Reg(52), phera_aot_u0_f3::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(579, Reg(12), Reg(52)) { return exit; }
    if ctx.load_null(Reg(53)) { return CompiledExit::Destructors { ip: 581 }; }
    if let Err(exit) = ctx.assign_prop_at(581, (Reg(12), Reg(53)), PathId(1), false) { return exit; }
    }
    match ctx.init_call(582, SymbolId(23)) {
        Ok(583) => {}
        Ok(584) => { break 'b584; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c583: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(12)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(583, Reg(53), value) { return exit; }
            break 'c583;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(583, FunctionId(32), (Reg(12), 1), (true, Reg(53)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(584, Reg(53)) { return exit; }
    if let Err(exit) = ctx.call_prepared(585, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 587 }; }
    if ctx.load_int(Reg(53), 3i64) { return CompiledExit::Destructors { ip: 588 }; }
    if let Err(exit) = ctx.assign_prop_at(588, (Reg(12), Reg(53)), PathId(2), false) { return exit; }
    }
    match ctx.init_call(589, SymbolId(23)) {
        Ok(590) => {}
        Ok(591) => { break 'b591; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c590: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 1, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(12)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(590, Reg(53), value) { return exit; }
            break 'c590;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(590, FunctionId(32), (Reg(12), 1), (true, Reg(53)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(591, Reg(53)) { return exit; }
    if let Err(exit) = ctx.call_prepared(592, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 594 }; }
    if let Err(exit) = ctx.unset_path(594, PathId(3)) { return exit; }
    }
    match ctx.init_call(595, SymbolId(23)) {
        Ok(596) => {}
        Ok(597) => { break 'b597; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    'c596: {
    if !G && !RESTARTS_U0_F31.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(30), 1, phera_aot_u0_f31::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(12)) else { break 'direct None };
            fast_u0_f31::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(596, Reg(54), value) { return exit; }
            break 'c596;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(596, FunctionId(30), (Reg(12), 1), (true, Reg(54)), phera_aot_u0_f31::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.send_value(597, Reg(54)) { return exit; }
    if let Err(exit) = ctx.call_prepared(598, Reg(54)) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 600 }; }
    break 'b615;
    }
    if let Err(exit) = ctx.instance_of(601, Reg(54), Reg(53), SymbolId(45)) { return exit; }
    match ctx.is_truthy(602, Reg(54)) {
        Ok(true) => { break 'b604; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b614;
    }
    if let Err(exit) = ctx.assign_take(604, Reg(1), Reg(53)) { return exit; }
    match ctx.call_method_at(605, MethodSiteId(2), Reg(55)) {
        Ok(606) => {}
        Ok(608) => { break 'b608; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(606, Reg(1), NameId(47)) {
        Ok(607) => {}
        Ok(608) => { break 'b608; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(607, Reg(55)) { return exit; }
    }
    if let Err(exit) = ctx.echo(608, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 610 }; }
    if let Err(exit) = ctx.load_const(610, Reg(55), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.echo(611, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 613 }; }
    break 'b615;
    }
    return ctx.interpret_at(614);
    }
    if let Err(exit) = ctx.load_const(615, Reg(55), ConstId(47)) { return exit; }
    if let Err(exit) = ctx.echo(616, Reg(55)) { return exit; }
    }
    return ctx.return_at(617, None);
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
