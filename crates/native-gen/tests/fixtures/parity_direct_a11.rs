//! Generated native AOT unit `parity_direct_a11.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ConstId, FetchMode, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectMask, Iter, Restarts, VmVal};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: A11\first_key
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f1::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(9, value); }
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
pub fn fast_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F1.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F1.give_up(); return None; }
    let value = fast_u0_f1_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F1.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f1_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut locals = [VmVal::UNDEF; 4];
    let mut rc_mask: u64 = 0;
    let mut it4 = Iter::new();
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let subject = direct::read(locals[0])?; ctx.direct_iter_start(&mut it4, &mut locals, &mut rc_mask, 1, subject)?; }
    'b5: {
    if !ctx.direct_iter_next_keyed(&mut it4, &mut locals, &mut rc_mask, 1, 2, 3)? { break 'b5; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 2)?);
    }
    ctx.direct_iter_end(&mut locals, &mut rc_mask, 1);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    return Some(VmVal::NULL);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\same
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f2::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(1, value); }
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
pub fn fast_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F2.give_up(); return None; }
    let value = fast_u0_f2_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    return Some(ctx.direct_dup(direct::read(r0)?));
    return None;
}

// PHP: A11\pick
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f3::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F3.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F3.give_up(); return None; }
    let value = fast_u0_f3_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F3.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f3_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_index(direct::read(r0)?, direct::read(r1)?, FetchMode::Quiet)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b3: {
    if !direct::is_null(direct::read(locals[0])?) { break 'b3; }
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\chain
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f4::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
            let Some(a0) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(0, Reg(3), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(3)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(4)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(3));
            ctx.direct_consume(Reg(4));
            if let Err(exit) = ctx.direct_result_val(2, Reg(2), value) { return exit; }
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
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if RESTARTS_U0_F2.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>)?; let value = fast_u0_f2::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth + 1, direct::read(r0)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_dup(direct::read(r1)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    if RESTARTS_U0_F3.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(2), 2, phera_aot_u0_f3::<false>)?; let value = fast_u0_f3::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth + 1, direct::read(locals[0])?, direct::read(locals[1])?)?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0); direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 2)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\halve
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f5::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(2, value); }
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
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    if !ctx.direct_param_slot(f, 0, &mut locals, &mut rc_mask, 0) { return None; }
    { let value = ctx.direct_binary(BinaryOp::Divide, direct::read(locals[0])?, VmVal::from_i48_unchecked(2i64))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\name_of
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f6::<G>(ctx, f, this, called, depth, a0)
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

pub(crate) static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: A11\name_of (direct form)
#[inline]
pub fn fast_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F6.give_up(); return None; }
    let value = fast_u0_f6_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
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

// PHP: A11\with_default
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f7::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(3, value); }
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
pub fn fast_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F7.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F7.give_up(); return None; }
    let value = fast_u0_f7_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F7.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f7_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    'b2: {
    if locals[0].is_defined() { break 'b2; }
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\twice
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f8::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F8.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F8.give_up(); return None; }
    let value = fast_u0_f8_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F8.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f8_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut r1: VmVal = a1;
    if r1.is_defined() && !ctx.direct_param_ref(f, 1, r1) { return None; }
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_const(f, ConstId(4))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(r0)?, direct::read(locals[0])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[1])?, direct::read(r1)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\build
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f9::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(6, value); }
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
pub fn fast_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F9.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F9.give_up(); return None; }
    let value = fast_u0_f9_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F9.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f9_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_dup(direct::read(r1)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let v0 = direct::read(r0)?; let v1 = direct::read(locals[1])?; ctx.direct_assign_index(&mut locals, &mut rc_mask, 0, v0, v1)?; }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 2);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let v0 = direct::read(r1)?; ctx.direct_append(&mut locals, &mut rc_mask, 0, v0)?; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\literal
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f10::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(10, value); }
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
pub fn fast_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F10.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F10.give_up(); return None; }
    let value = fast_u0_f10_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F10.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f10_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_new_array(65535); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_dup(direct::read(r1)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    { let v0 = direct::read(locals[1])?; let v1 = direct::read(locals[2])?; ctx.direct_array_set(&mut locals, &mut rc_mask, 0, v0, v1)?; }
    { let v0 = direct::read(r0)?; let v1 = direct::read(r1)?; ctx.direct_array_set(&mut locals, &mut rc_mask, 0, v0, v1)?; }
    { let value = ctx.direct_dup(direct::read(r1)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let v0 = direct::read(locals[1])?; ctx.direct_array_push(&mut locals, &mut rc_mask, 0, v0)?; }
    { let value = ctx.direct_const(f, ConstId(7))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let v0 = direct::read(locals[1])?; ctx.direct_array_push(&mut locals, &mut rc_mask, 0, v0)?; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\grow
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f11::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    if !ctx.direct_param_slot(f, 0, &mut locals, &mut rc_mask, 0) { return None; }
    { let v0 = direct::read(r1)?; ctx.direct_append(&mut locals, &mut rc_mask, 0, v0)?; }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let v0 = direct::read(locals[1])?; let v1 = direct::read(r1)?; ctx.direct_assign_index(&mut locals, &mut rc_mask, 0, v0, v1)?; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\self_append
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
        if let Some(value) = value { return ctx.direct_entered_val(3, value); }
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
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    if !ctx.direct_param_slot(f, 0, &mut locals, &mut rc_mask, 0) { return None; }
    { let v0 = direct::read(locals[0])?; ctx.direct_append(&mut locals, &mut rc_mask, 0, v0)?; }
    { let value = ctx.direct_builtin_unary(BuiltinUnary::Count, direct::read(locals[0])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\overwrite
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f13::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(3, value); }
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
pub fn fast_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F13.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F13.give_up(); return None; }
    let value = fast_u0_f13_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F13.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f13_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    if !ctx.direct_param_slot(f, 0, &mut locals, &mut rc_mask, 0) { return None; }
    { let value = ctx.direct_const(f, ConstId(9))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let v0 = direct::read(r1)?; let v1 = direct::read(locals[1])?; ctx.direct_assign_index(&mut locals, &mut rc_mask, 0, v0, v1)?; }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::setName
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f19::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F19.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F19.give_up(); return None; }
    let value = fast_u0_f19_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F19.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f19_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::setRatio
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F20: Restarts = Restarts::new();

// PHP: A11\Box::setRatio (direct form)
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
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let mut value = VmVal::NULL; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::setNext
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
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::setLabel
pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f22::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F22.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F22.give_up(); return None; }
    let value = fast_u0_f22_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F22.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f22_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::bump
pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f23::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(6, value); }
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
pub fn fast_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F23.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F23.give_up(); return None; }
    let value = fast_u0_f23_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F23.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f23_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_prop(f, PathId(0), direct::read(this)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_binary(BinaryOp::Add, direct::read(locals[0])?, VmVal::from_i48_unchecked(1i64))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let object = direct::read(this)?; let v0 = direct::read(locals[0])?; ctx.direct_assign_prop(f, PathId(1), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 2);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 1)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::setAll
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            let Some(a2) = ctx.direct_peek_opt(Reg(2)) else { break 'enter None };
            fast_u0_f24::<G>(ctx, f, this, called, depth, a0, a1, a2)
        };
        if let Some(value) = value { return ctx.direct_entered_val(8, value); }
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
pub fn fast_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal, a2: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F24.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F24.give_up(); return None; }
    let value = fast_u0_f24_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F24.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f24_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal, a2: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut r1: VmVal = a1;
    let mut r2: VmVal = a2;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; let v1 = direct::read(r1)?; let v2 = direct::read(r2)?; let w0 = ctx.direct_prop_write(f, PathId(0), object, v0)?; let w1 = ctx.direct_prop_write(f, PathId(1), object, v1)?; let w2 = ctx.direct_prop_write(f, PathId(2), object, v2)?; ctx.direct_commit_prop(object, w0); ctx.direct_commit_prop(object, w1); ctx.direct_commit_prop(object, w2);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::bumpTwice
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f25::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(8, value); }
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
            let Some(receiver) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f23::<false>) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(0, Reg(1), value) { return exit; }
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
pub fn fast_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F25.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F25.give_up(); return None; }
    let value = fast_u0_f25_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F25.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f25_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    'b5: {
    if RESTARTS_U0_F23.off() { return None; }
    { let receiver = direct::read(locals[0])?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f23::<false>)?; let value = fast_u0_f23::<G>(ctx, g, receiver, DirectClass::NONE, depth + 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    break 'b5;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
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
            let Some(receiver) = ctx.direct_peek(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f23::<false>) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(0, Reg(2), value) { return exit; }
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
            let Some(receiver) = ctx.direct_peek(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f23::<false>) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(2, Reg(2), value) { return exit; }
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
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f29::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(5, value); }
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
pub fn fast_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F29.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F29.give_up(); return None; }
    let value = fast_u0_f29_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F29.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f29_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_const(f, ConstId(13))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let object = direct::read(this)?; let v0 = direct::read(locals[0])?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let mut value = VmVal::from_bool(true); if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::nothing
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f30::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(5, value); }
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
pub fn fast_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F30.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F30.give_up(); return None; }
    let value = fast_u0_f30_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F30.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f30_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_const(f, ConstId(15))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let object = direct::read(this)?; let v0 = direct::read(locals[0])?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let mut value = VmVal::NULL; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Box::__clone
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F32.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u0_f32::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(3, value); }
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
pub fn fast_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U0_F32.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F32.give_up(); return None; }
    let value = fast_u0_f32_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F32.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f32_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = VmVal::from_i48_unchecked(100i64); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let object = direct::read(this)?; let v0 = direct::read(locals[0])?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let mut value = VmVal::NULL; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\set_on
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            fast_u0_f33::<G>(ctx, f, this, called, depth, a0, a1)
        };
        if let Some(value) = value { return ctx.direct_entered_val(3, value); }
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
pub fn fast_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F33.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F33.give_up(); return None; }
    let value = fast_u0_f33_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F33.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f33_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut r1: VmVal = a1;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(r0)?; let v0 = direct::read(r1)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    return Some(ctx.direct_dup(direct::read(r0)?));
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Point::__construct
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            let Some(a1) = ctx.direct_peek_opt(Reg(1)) else { break 'enter None };
            let Some(a2) = ctx.direct_peek_opt(Reg(2)) else { break 'enter None };
            fast_u0_f34::<G>(ctx, f, this, called, depth, a0, a1, a2)
        };
        if let Some(value) = value { return ctx.direct_entered_val(3, value); }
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
pub fn fast_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal, a2: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F34.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F34.give_up(); return None; }
    let value = fast_u0_f34_body::<G>(ctx, f, this, called, depth, a0, a1, a2);
    RESTARTS_U0_F34.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f34_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal, a1: VmVal, a2: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut r1: VmVal = a1;
    if r1.is_defined() && !ctx.direct_param_ref(f, 1, r1) { return None; }
    let mut r2: VmVal = a2;
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; let v1 = direct::read(r1)?; let v2 = direct::read(r2)?; let w0 = ctx.direct_prop_write(f, PathId(0), object, v0)?; let w1 = ctx.direct_prop_write(f, PathId(1), object, v1)?; let w2 = ctx.direct_prop_write(f, PathId(2), object, v2)?; ctx.direct_commit_prop(object, w0); ctx.direct_commit_prop(object, w1); ctx.direct_commit_prop(object, w2);
    }
    return Some(VmVal::NULL);
    return None;
}

// PHP: A11\Locked::__construct
pub fn phera_aot_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F36.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f36::<G>(ctx, f, this, called, depth, a0)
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
    if let Err(exit) = ctx.assign_path_from_local(0, PathId(0), Reg(0), Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(1, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F36: Restarts = Restarts::new();

// PHP: A11\Locked::__construct (direct form)
#[inline]
pub fn fast_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F36.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F36.give_up(); return None; }
    let value = fast_u0_f36_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F36.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f36_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    return Some(VmVal::NULL);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Locked::retry
pub fn phera_aot_u0_f37<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F37.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f37::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f37<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F37.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F37.give_up(); return None; }
    let value = fast_u0_f37_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F37.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f37_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Locked::own
pub fn phera_aot_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F38.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f38::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F38.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F38.give_up(); return None; }
    let value = fast_u0_f38_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F38.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f38_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Hooked::$value::set
pub fn phera_aot_u0_f40<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F40.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f40::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(10, value); }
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
pub fn fast_u0_f40<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F40.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F40.give_up(); return None; }
    let value = fast_u0_f40_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F40.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f40_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if !ctx.direct_builtin(f, 0) { return None; }
    { let value = ctx.direct_dup(direct::read(r0)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_native(f, SymbolId(5), &[locals[0]])?; direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    'b7: {
    break 'b7;
    }
    { let object = direct::read(this)?; let v0 = direct::read(locals[1])?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 2);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let mut value = VmVal::NULL; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Hooked::put
pub fn phera_aot_u0_f41<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F41.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f41::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f41<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F41.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F41.give_up(); return None; }
    let value = fast_u0_f41_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F41.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f41_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Magic::__get
pub fn phera_aot_u0_f44<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F44.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f44::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f44<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F44.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F44.give_up(); return None; }
    let value = fast_u0_f44_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F44.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f44_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_elements(f, PathId(0), direct::read(this)?, &[direct::read(r0)?], true)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b3: {
    if !direct::is_null(direct::read(locals[0])?) { break 'b3; }
    { let value = VmVal::NULL; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Magic::put
pub fn phera_aot_u0_f45<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F45.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f45::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f45<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F45.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F45.give_up(); return None; }
    let value = fast_u0_f45_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F45.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f45_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Dyn::put
pub fn phera_aot_u0_f46<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F46.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f46::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f46<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F46.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F46.give_up(); return None; }
    let value = fast_u0_f46_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F46.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f46_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Noisy::__construct
pub fn phera_aot_u0_f47<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F47.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f47::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(1, value); }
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
pub fn fast_u0_f47<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F47.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F47.give_up(); return None; }
    let value = fast_u0_f47_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F47.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f47_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    return Some(VmVal::NULL);
    return None;
}

// PHP: A11\Holder::hold
pub fn phera_aot_u0_f49<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f49::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f49<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F49.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F49.give_up(); return None; }
    let value = fast_u0_f49_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F49.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f49_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\Lazy::set
pub fn phera_aot_u0_f52<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F52.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u0_f52::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(4, value); }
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
pub fn fast_u0_f52<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U0_F52.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F52.give_up(); return None; }
    let value = fast_u0_f52_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F52.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f52_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if this.is_undef() { return None; }
    let mut r0: VmVal = a0;
    let mut locals = [VmVal::UNDEF; 2];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let object = direct::read(this)?; let v0 = direct::read(r0)?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 0);
    direct::clear_slot(ctx, &mut locals, &mut rc_mask, 1);
    { let value = ctx.direct_dup(direct::read(this)?); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    return Some(direct::take_slot(&mut locals, &mut rc_mask, 0)?);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: A11\run
pub fn phera_aot_u0_f53<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b857: {    'b854: {    'b853: {    'b851: {    'b849: {    'b848: {    'b847: {    'b846: {    'b845: {    'b841: {    'b838: {    'b837: {    'b836: {    'b835: {    'b832: {    'b830: {    'b829: {    'b828: {    'b827: {    'b825: {    'b823: {    'b822: {    'b821: {    'b820: {    'b818: {    'b817: {    'b816: {    'b815: {    'b812: {    'b811: {    'b809: {    'b806: {    'b805: {    'b803: {    'b802: {    'b801: {    'b800: {    'b797: {    'b794: {    'b792: {    'b791: {    'b789: {    'b787: {    'b786: {    'b784: {    'b781: {    'b780: {    'b778: {    'b777: {    'b776: {    'b775: {    'b772: {    'b771: {    'b769: {    'b766: {    'b765: {    'b763: {    'b762: {    'b761: {    'b760: {    'b757: {    'b756: {    'b754: {    'b751: {    'b749: {    'b748: {    'b747: {    'b746: {    'b745: {    'b742: {    'b741: {    'b739: {    'b736: {    'b735: {    'b733: {    'b730: {    'b729: {    'b727: {    'b726: {    'b725: {    'b724: {    'b722: {    'b721: {    'b719: {    'b716: {    'b715: {    'b714: {    'b713: {    'b711: {    'b708: {    'b705: {    'b702: {    'b700: {    'b699: {    'b698: {    'b697: {    'b694: {    'b692: {    'b691: {    'b689: {    'b687: {    'b684: {    'b683: {    'b682: {    'b680: {    'b677: {    'b675: {    'b674: {    'b672: {    'b669: {    'b668: {    'b665: {    'b660: {    'b658: {    'b657: {    'b655: {    'b652: {    'b651: {    'b650: {    'b646: {    'b643: {    'b642: {    'b640: {    'b639: {    'b638: {    'b632: {    'b628: {    'b627: {    'b626: {    'b624: {    'b621: {    'b618: {    'b617: {    'b616: {    'b615: {    'b610: {    'b609: {    'b607: {    'b604: {    'b603: {    'b601: {    'b600: {    'b599: {    'b598: {    'b596: {    'b594: {    'b591: {    'b590: {    'b588: {    'b585: {    'b584: {    'b581: {    'b578: {    'b574: {    'b573: {    'b572: {    'b569: {    'b568: {    'b567: {    'b564: {    'b563: {    'b562: {    'b561: {    'b559: {    'b556: {    'b555: {    'b553: {    'b550: {    'b549: {    'b547: {    'b546: {    'b545: {    'b541: {    'b540: {    'b539: {    'b538: {    'b534: {    'b531: {    'b530: {    'b528: {    'b526: {    'b524: {    'b522: {    'b521: {    'b520: {    'b516: {    'b515: {    'b514: {    'b512: {    'b511: {    'b510: {    'b508: {    'b507: {    'b506: {    'b505: {    'b502: {    'b500: {    'b497: {    'b496: {    'b494: {    'b491: {    'b490: {    'b488: {    'b485: {    'b484: {    'b482: {    'b479: {    'b478: {    'b477: {    'b472: {    'b469: {    'b468: {    'b466: {    'b463: {    'b462: {    'b460: {    'b457: {    'b456: {    'b455: {    'b454: {    'b452: {    'b449: {    'b448: {    'b447: {    'b446: {    'b444: {    'b441: {    'b438: {    'b435: {    'b433: {    'b430: {    'b429: {    'b428: {    'b423: {    'b422: {    'b421: {    'b419: {    'b418: {    'b417: {    'b416: {    'b414: {    'b413: {    'b411: {    'b408: {    'b407: {    'b406: {    'b405: {    'b403: {    'b400: {    'b397: {    'b394: {    'b392: {    'b391: {    'b390: {    'b389: {    'b386: {    'b383: {    'b382: {    'b380: {    'b379: {    'b377: {    'b374: {    'b373: {    'b371: {    'b370: {    'b368: {    'b367: {    'b366: {    'b365: {    'b362: {    'b360: {    'b359: {    'b358: {    'b356: {    'b355: {    'b354: {    'b353: {    'b350: {    'b347: {    'b346: {    'b344: {    'b343: {    'b341: {    'b338: {    'b337: {    'b335: {    'b332: {    'b331: {    'b329: {    'b326: {    'b325: {    'b323: {    'b321: {    'b320: {    'b319: {    'b318: {    'b316: {    'b315: {    'b314: {    'b313: {    'b311: {    'b307: {    'b306: {    'b305: {    'b304: {    'b300: {    'b299: {    'b298: {    'b297: {    'b293: {    'b292: {    'b291: {    'b290: {    'b288: {    'b285: {    'b284: {    'b283: {    'b282: {    'b280: {    'b277: {    'b274: {    'b271: {    'b269: {    'b266: {    'b265: {    'b264: {    'b261: {    'b254: {    'b251: {    'b250: {    'b247: {    'b244: {    'b241: {    'b234: {    'b233: {    'b229: {    'b226: {    'b225: {    'b222: {    'b219: {    'b218: {    'b215: {    'b212: {    'b211: {    'b208: {    'b203: {    'b200: {    'b199: {    'b198: {    'b194: {    'b191: {    'b190: {    'b189: {    'b185: {    'b182: {    'b181: {    'b180: {    'b176: {    'b174: {    'b171: {    'b170: {    'b169: {    'b165: {    'b162: {    'b161: {    'b160: {    'b156: {    'b153: {    'b152: {    'b151: {    'b147: {    'b144: {    'b143: {    'b142: {    'b138: {    'b135: {    'b134: {    'b133: {    'b130: {    'b127: {    'b126: {    'b124: {    'b121: {    'b120: {    'b117: {    'b116: {    'b115: {    'b113: {    'b110: {    'b107: {    'b104: {    'b102: {    'b98: {    'b95: {    'b94: {    'b93: {    'b92: {    'b90: {    'b88: {    'b87: {    'b83: {    'b81: {    'b80: {    'b77: {    'b76: {    'b72: {    'b70: {    'b68: {    'b65: {    'b64: {    'b60: {    'b57: {    'b56: {    'b53: {    'b50: {    'b49: {    'b47: {    'b44: {    'b43: {    'b40: {    'b37: {    'b36: {    'b33: {    'b30: {    'b29: {    'b25: {    'b22: {    'b21: {    'b17: {    'b14: {    'b13: {    'b9: {    'b6: {    'b5: {    'b4: {    'b0: {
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
        241 => break 'b241,
        244 => break 'b244,
        247 => break 'b247,
        250 => break 'b250,
        251 => break 'b251,
        254 => break 'b254,
        261 => break 'b261,
        264 => break 'b264,
        265 => break 'b265,
        266 => break 'b266,
        269 => break 'b269,
        271 => break 'b271,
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
        344 => break 'b344,
        346 => break 'b346,
        347 => break 'b347,
        350 => break 'b350,
        353 => break 'b353,
        354 => break 'b354,
        355 => break 'b355,
        356 => break 'b356,
        358 => break 'b358,
        359 => break 'b359,
        360 => break 'b360,
        362 => break 'b362,
        365 => break 'b365,
        366 => break 'b366,
        367 => break 'b367,
        368 => break 'b368,
        370 => break 'b370,
        371 => break 'b371,
        373 => break 'b373,
        374 => break 'b374,
        377 => break 'b377,
        379 => break 'b379,
        380 => break 'b380,
        382 => break 'b382,
        383 => break 'b383,
        386 => break 'b386,
        389 => break 'b389,
        390 => break 'b390,
        391 => break 'b391,
        392 => break 'b392,
        394 => break 'b394,
        397 => break 'b397,
        400 => break 'b400,
        403 => break 'b403,
        405 => break 'b405,
        406 => break 'b406,
        407 => break 'b407,
        408 => break 'b408,
        411 => break 'b411,
        413 => break 'b413,
        414 => break 'b414,
        416 => break 'b416,
        417 => break 'b417,
        418 => break 'b418,
        419 => break 'b419,
        421 => break 'b421,
        422 => break 'b422,
        423 => break 'b423,
        428 => break 'b428,
        429 => break 'b429,
        430 => break 'b430,
        433 => break 'b433,
        435 => break 'b435,
        438 => break 'b438,
        441 => break 'b441,
        444 => break 'b444,
        446 => break 'b446,
        447 => break 'b447,
        448 => break 'b448,
        449 => break 'b449,
        452 => break 'b452,
        454 => break 'b454,
        455 => break 'b455,
        456 => break 'b456,
        457 => break 'b457,
        460 => break 'b460,
        462 => break 'b462,
        463 => break 'b463,
        466 => break 'b466,
        468 => break 'b468,
        469 => break 'b469,
        472 => break 'b472,
        477 => break 'b477,
        478 => break 'b478,
        479 => break 'b479,
        482 => break 'b482,
        484 => break 'b484,
        485 => break 'b485,
        488 => break 'b488,
        490 => break 'b490,
        491 => break 'b491,
        494 => break 'b494,
        496 => break 'b496,
        497 => break 'b497,
        500 => break 'b500,
        502 => break 'b502,
        505 => break 'b505,
        506 => break 'b506,
        507 => break 'b507,
        508 => break 'b508,
        510 => break 'b510,
        511 => break 'b511,
        512 => break 'b512,
        514 => break 'b514,
        515 => break 'b515,
        516 => break 'b516,
        520 => break 'b520,
        521 => break 'b521,
        522 => break 'b522,
        524 => break 'b524,
        526 => break 'b526,
        528 => break 'b528,
        530 => break 'b530,
        531 => break 'b531,
        534 => break 'b534,
        538 => break 'b538,
        539 => break 'b539,
        540 => break 'b540,
        541 => break 'b541,
        545 => break 'b545,
        546 => break 'b546,
        547 => break 'b547,
        549 => break 'b549,
        550 => break 'b550,
        553 => break 'b553,
        555 => break 'b555,
        556 => break 'b556,
        559 => break 'b559,
        561 => break 'b561,
        562 => break 'b562,
        563 => break 'b563,
        564 => break 'b564,
        567 => break 'b567,
        568 => break 'b568,
        569 => break 'b569,
        572 => break 'b572,
        573 => break 'b573,
        574 => break 'b574,
        578 => break 'b578,
        581 => break 'b581,
        584 => break 'b584,
        585 => break 'b585,
        588 => break 'b588,
        590 => break 'b590,
        591 => break 'b591,
        594 => break 'b594,
        596 => break 'b596,
        598 => break 'b598,
        599 => break 'b599,
        600 => break 'b600,
        601 => break 'b601,
        603 => break 'b603,
        604 => break 'b604,
        607 => break 'b607,
        609 => break 'b609,
        610 => break 'b610,
        615 => break 'b615,
        616 => break 'b616,
        617 => break 'b617,
        618 => break 'b618,
        621 => break 'b621,
        624 => break 'b624,
        626 => break 'b626,
        627 => break 'b627,
        628 => break 'b628,
        632 => break 'b632,
        638 => break 'b638,
        639 => break 'b639,
        640 => break 'b640,
        642 => break 'b642,
        643 => break 'b643,
        646 => break 'b646,
        650 => break 'b650,
        651 => break 'b651,
        652 => break 'b652,
        655 => break 'b655,
        657 => break 'b657,
        658 => break 'b658,
        660 => break 'b660,
        665 => break 'b665,
        668 => break 'b668,
        669 => break 'b669,
        672 => break 'b672,
        674 => break 'b674,
        675 => break 'b675,
        677 => break 'b677,
        680 => break 'b680,
        682 => break 'b682,
        683 => break 'b683,
        684 => break 'b684,
        687 => break 'b687,
        689 => break 'b689,
        691 => break 'b691,
        692 => break 'b692,
        694 => break 'b694,
        697 => break 'b697,
        698 => break 'b698,
        699 => break 'b699,
        700 => break 'b700,
        702 => break 'b702,
        705 => break 'b705,
        708 => break 'b708,
        711 => break 'b711,
        713 => break 'b713,
        714 => break 'b714,
        715 => break 'b715,
        716 => break 'b716,
        719 => break 'b719,
        721 => break 'b721,
        722 => break 'b722,
        724 => break 'b724,
        725 => break 'b725,
        726 => break 'b726,
        727 => break 'b727,
        729 => break 'b729,
        730 => break 'b730,
        733 => break 'b733,
        735 => break 'b735,
        736 => break 'b736,
        739 => break 'b739,
        741 => break 'b741,
        742 => break 'b742,
        745 => break 'b745,
        746 => break 'b746,
        747 => break 'b747,
        748 => break 'b748,
        749 => break 'b749,
        751 => break 'b751,
        754 => break 'b754,
        756 => break 'b756,
        757 => break 'b757,
        760 => break 'b760,
        761 => break 'b761,
        762 => break 'b762,
        763 => break 'b763,
        765 => break 'b765,
        766 => break 'b766,
        769 => break 'b769,
        771 => break 'b771,
        772 => break 'b772,
        775 => break 'b775,
        776 => break 'b776,
        777 => break 'b777,
        778 => break 'b778,
        780 => break 'b780,
        781 => break 'b781,
        784 => break 'b784,
        786 => break 'b786,
        787 => break 'b787,
        789 => break 'b789,
        791 => break 'b791,
        792 => break 'b792,
        794 => break 'b794,
        797 => break 'b797,
        800 => break 'b800,
        801 => break 'b801,
        802 => break 'b802,
        803 => break 'b803,
        805 => break 'b805,
        806 => break 'b806,
        809 => break 'b809,
        811 => break 'b811,
        812 => break 'b812,
        815 => break 'b815,
        816 => break 'b816,
        817 => break 'b817,
        818 => break 'b818,
        820 => break 'b820,
        821 => break 'b821,
        822 => break 'b822,
        823 => break 'b823,
        825 => break 'b825,
        827 => break 'b827,
        828 => break 'b828,
        829 => break 'b829,
        830 => break 'b830,
        832 => break 'b832,
        835 => break 'b835,
        836 => break 'b836,
        837 => break 'b837,
        838 => break 'b838,
        841 => break 'b841,
        845 => break 'b845,
        846 => break 'b846,
        847 => break 'b847,
        848 => break 'b848,
        849 => break 'b849,
        851 => break 'b851,
        853 => break 'b853,
        854 => break 'b854,
        857 => break 'b857,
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
            let Some(a0) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(4, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(12, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(20, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(28, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result_val(35, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            fast_u0_f5::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result_val(42, Reg(26), value) { return exit; }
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
            fast_u0_f7::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, VmVal::UNDEF)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(48, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result_val(55, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(63, Reg(26), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(0)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(71, Reg(28), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result_val(93, Reg(30), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f8::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(101, Reg(30), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(132, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(141, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(150, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(159, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(168, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(179, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(188, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(197, Reg(94), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(207, Reg(35), value) { return exit; }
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
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            fast_u0_f12::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            if let Err(exit) = ctx.direct_result_val(224, Reg(36), value) { return exit; }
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
    if let Err(exit) = ctx.load_const(234, Reg(38), ConstId(42)) { return exit; }
    if let Err(exit) = ctx.array_push(235, Reg(37), Reg(38)) { return exit; }
    if let Err(exit) = ctx.assign_take(236, Reg(7), Reg(37)) { return exit; }
    if ctx.clear_reg(Reg(38)) { return CompiledExit::Destructors { ip: 238 }; }
    if let Err(exit) = ctx.move_reg(238, Reg(94), Reg(7)) { return exit; }
    if ctx.load_int(Reg(95), 0i64) { return CompiledExit::Destructors { ip: 240 }; }
    'c240: {
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(12), 2, phera_aot_u0_f13::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f13::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(240, Reg(39), value) { return exit; }
            break 'c240;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(240, FunctionId(12), (Reg(94), 2), (false, Reg(39)), phera_aot_u0_f13::<G>) { return exit; }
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
    if let Err(exit) = ctx.move_reg(248, Reg(94), Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(249, SymbolId(15), (Reg(94), 1), Reg(40), CallResult::Used) { return exit; }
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
    if let Err(exit) = ctx.assign_take(259, Reg(9), Reg(40)) { return exit; }
    if let Err(exit) = ctx.clear_set(260, phera_bytecode::RegisterSet { first: Reg(41), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(261, Reg(97), Reg(9)) { return exit; }
    if let Err(exit) = ctx.load_const(262, Reg(98), ConstId(44)) { return exit; }
    'c263: {
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(10), 2, phera_aot_u0_f11::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(97)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(98)) else { break 'direct None };
            fast_u0_f11::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(97));
            ctx.direct_consume(Reg(98));
            if let Err(exit) = ctx.direct_result_val(263, Reg(94), value) { return exit; }
            break 'c263;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(263, FunctionId(10), (Reg(97), 2), (false, Reg(94)), phera_aot_u0_f11::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(264, SymbolId(15), (Reg(94), 1), Reg(44), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(265, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 267 }; }
    if let Err(exit) = ctx.load_const(267, Reg(44), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(268, Reg(44)) { return exit; }
    }
    if ctx.clear_reg(Reg(44)) { return CompiledExit::Destructors { ip: 270 }; }
    break 'b291;
    }
    if let Err(exit) = ctx.instance_of(271, Reg(44), Reg(43), SymbolId(22)) { return exit; }
    match ctx.is_truthy(272, Reg(44)) {
        Ok(true) => { break 'b274; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b290;
    }
    if let Err(exit) = ctx.assign_take(274, Reg(3), Reg(43)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(275, BuiltinUnary::GetClass, Reg(45), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(276, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 278 }; }
    if let Err(exit) = ctx.load_const(278, Reg(45), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(279, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 281 }; }
    match ctx.call_method_at(281, MethodSiteId(1), Reg(45)) {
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
    if let Err(exit) = ctx.call_prepared(283, Reg(45)) { return exit; }
    }
    if let Err(exit) = ctx.echo(284, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 286 }; }
    if let Err(exit) = ctx.load_const(286, Reg(45), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(287, Reg(45)) { return exit; }
    }
    if ctx.clear_reg(Reg(45)) { return CompiledExit::Destructors { ip: 289 }; }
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
    if let Err(exit) = ctx.call_prepared(292, Reg(45)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(293, Reg(10), Reg(45)) { return exit; }
    if ctx.load_int(Reg(46), 0i64) { return CompiledExit::Destructors { ip: 295 }; }
    if let Err(exit) = ctx.assign_reg(295, Reg(1), Reg(46)) { return exit; }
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
    if let Err(exit) = ctx.load_const(298, Reg(47), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(299, Reg(48), ConstId(45)) { return exit; }
    }
    if let Err(exit) = ctx.concat(300, Reg(47), Reg(47), Reg(48)) { return exit; }
    if let Err(exit) = ctx.concat(301, Reg(47), Reg(47), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(302, Reg(47)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(303, Reg(47), phera_aot_u0_f19::<G>) { return exit; }
    }
    match ctx.init_method_call(304, Reg(47), NameId(49)) {
        Ok(305) => {}
        Ok(306) => { break 'b306; }
        Ok(307) => { break 'b307; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(305, Reg(48), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(306, Reg(49), ConstId(46)) { return exit; }
    }
    if let Err(exit) = ctx.concat(307, Reg(48), Reg(48), Reg(49)) { return exit; }
    if let Err(exit) = ctx.concat(308, Reg(48), Reg(48), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(309, Reg(48)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(310, Reg(48), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 312 }; }
    if !G && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(48)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f23::<false>) else { break 'direct None };
            fast_u0_f23::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(48));
            if let Err(exit) = ctx.direct_result_val(312, Reg(49), value) { return exit; }
            break 'b316;
        }
    }
    match ctx.call_method_known(312, MethodSiteId(2), Reg(49), phera_aot_u0_f23::<G>) {
        Ok(313) => {}
        Ok(316) => { break 'b316; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(313, Reg(48), NameId(16)) {
        Ok(314) => {}
        Ok(315) => { break 'b315; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(48)) { return CompiledExit::Destructors { ip: 315 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(315, Reg(49), phera_aot_u0_f23::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(49)) { return CompiledExit::Destructors { ip: 317 }; }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), receiver, 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(1)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(317, Reg(47), value) { return exit; }
            break 'b321;
        }
    }
    match ctx.call_method_known(317, MethodSiteId(3), Reg(47), phera_aot_u0_f20::<G>) {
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
    if let Err(exit) = ctx.call_prepared_known(320, Reg(47), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(47)) { return CompiledExit::Destructors { ip: 322 }; }
    if let Err(exit) = ctx.inc_dec_local(322, IncDec::PostIncrement, Reg(50), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(323, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(297) { return exit; } state = 297; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(324, (Reg(51), Reg(10)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(325, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 327 }; }
    if let Err(exit) = ctx.load_const(327, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(328, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 330 }; }
    if let Err(exit) = ctx.fetch_prop_at(330, (Reg(51), Reg(10)), PathId(5), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(331, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 333 }; }
    if let Err(exit) = ctx.load_const(333, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(334, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 336 }; }
    if let Err(exit) = ctx.fetch_prop_at(336, (Reg(51), Reg(10)), PathId(6), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(337, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 339 }; }
    if let Err(exit) = ctx.load_const(339, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(340, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 342 }; }
    match ctx.init_call(342, SymbolId(23)) {
        Ok(343) => {}
        Ok(344) => { break 'b344; }
        Ok(346) => { break 'b346; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(343, PathId(7)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(344, ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared(345, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(346, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 348 }; }
    if let Err(exit) = ctx.load_const(348, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(349, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 351 }; }
    if let Err(exit) = ctx.load_const(351, Reg(51), ConstId(47)) { return exit; }
    if !G && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), receiver, 1, phera_aot_u0_f20::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(51)) else { break 'direct None };
            fast_u0_f20::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(352, Reg(51), value) { return exit; }
            break 'b356;
        }
    }
    match ctx.call_method_known(352, MethodSiteId(4), Reg(51), phera_aot_u0_f20::<G>) {
        Ok(353) => {}
        Ok(356) => { break 'b356; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(353, Reg(10), NameId(50)) {
        Ok(354) => {}
        Ok(355) => { break 'b355; }
        Ok(356) => { break 'b356; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(354, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(355, Reg(51), phera_aot_u0_f20::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 357 }; }
    match ctx.init_method_call(357, Reg(10), NameId(51)) {
        Ok(358) => {}
        Ok(359) => { break 'b359; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(358, SymbolId(12)) {
        Ok(359) => {}
        Ok(360) => { break 'b360; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(359, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.send_take(360, Reg(51)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(361, Reg(52), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 363 }; }
    if ctx.load_null(Reg(51)) { return CompiledExit::Destructors { ip: 364 }; }
    if !G && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), receiver, 1, phera_aot_u0_f21::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(51)) else { break 'direct None };
            fast_u0_f21::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(364, Reg(51), value) { return exit; }
            break 'b368;
        }
    }
    match ctx.call_method_known(364, MethodSiteId(5), Reg(51), phera_aot_u0_f21::<G>) {
        Ok(365) => {}
        Ok(368) => { break 'b368; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(365, Reg(10), NameId(51)) {
        Ok(366) => {}
        Ok(367) => { break 'b367; }
        Ok(368) => { break 'b368; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(366, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(367, Reg(51), phera_aot_u0_f21::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 369 }; }
    match ctx.init_call(369, SymbolId(23)) {
        Ok(370) => {}
        Ok(371) => { break 'b371; }
        Ok(373) => { break 'b373; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(370, PathId(8)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(371, ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared(372, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(373, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 375 }; }
    if let Err(exit) = ctx.load_const(375, Reg(51), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(376, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 378 }; }
    match ctx.init_call(378, SymbolId(23)) {
        Ok(379) => {}
        Ok(380) => { break 'b380; }
        Ok(382) => { break 'b382; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(379, PathId(9)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(380, ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared(381, Reg(51)) { return exit; }
    }
    if let Err(exit) = ctx.echo(382, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 384 }; }
    if let Err(exit) = ctx.load_const(384, Reg(51), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(385, Reg(51)) { return exit; }
    }
    if ctx.clear_reg(Reg(51)) { return CompiledExit::Destructors { ip: 387 }; }
    if let Err(exit) = ctx.load_const(387, Reg(52), ConstId(5)) { return exit; }
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(6), receiver, 1, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(52)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(388, Reg(52), value) { return exit; }
            break 'b392;
        }
    }
    match ctx.call_method_known(388, MethodSiteId(6), Reg(52), phera_aot_u0_f22::<G>) {
        Ok(389) => {}
        Ok(392) => { break 'b392; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(389, Reg(10), NameId(49)) {
        Ok(390) => {}
        Ok(391) => { break 'b391; }
        Ok(392) => { break 'b392; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(390, Reg(52)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(391, Reg(52), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(52)) { return CompiledExit::Destructors { ip: 393 }; }
    break 'b414;
    }
    if let Err(exit) = ctx.instance_of(394, Reg(52), Reg(51), SymbolId(13)) { return exit; }
    match ctx.is_truthy(395, Reg(52)) {
        Ok(true) => { break 'b397; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b413;
    }
    if let Err(exit) = ctx.assign_take(397, Reg(3), Reg(51)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(398, BuiltinUnary::GetClass, Reg(53), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(399, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 401 }; }
    if let Err(exit) = ctx.load_const(401, Reg(53), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(402, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 404 }; }
    match ctx.call_method_at(404, MethodSiteId(7), Reg(53)) {
        Ok(405) => {}
        Ok(407) => { break 'b407; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(405, Reg(3), NameId(47)) {
        Ok(406) => {}
        Ok(407) => { break 'b407; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(406, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.echo(407, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 409 }; }
    if let Err(exit) = ctx.load_const(409, Reg(53), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(410, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 412 }; }
    break 'b414;
    }
    return ctx.interpret_at(413);
    }
    if ctx.load_int(Reg(53), 42i64) { return CompiledExit::Destructors { ip: 415 }; }
    if !G && !RESTARTS_U0_F22.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(8), receiver, 1, phera_aot_u0_f22::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(53)) else { break 'direct None };
            fast_u0_f22::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(415, Reg(53), value) { return exit; }
            break 'b419;
        }
    }
    match ctx.call_method_known(415, MethodSiteId(8), Reg(53), phera_aot_u0_f22::<G>) {
        Ok(416) => {}
        Ok(419) => { break 'b419; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(416, Reg(10), NameId(49)) {
        Ok(417) => {}
        Ok(418) => { break 'b418; }
        Ok(419) => { break 'b419; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(417, Reg(53)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(418, Reg(53), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 420 }; }
    match ctx.init_call(420, SymbolId(24)) {
        Ok(421) => {}
        Ok(422) => { break 'b422; }
        Ok(423) => { break 'b423; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_path(421, PathId(10)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(422, Reg(53)) { return exit; }
    }
    if ctx.clear_reg(Reg(53)) { return CompiledExit::Destructors { ip: 424 }; }
    if let Err(exit) = ctx.load_const(424, Reg(54), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.load_const(425, Reg(99), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.load_const(426, Reg(100), ConstId(50)) { return exit; }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(9), receiver, 3, phera_aot_u0_f24::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(54)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(99)) else { break 'direct None };
            let Some(a2) = ctx.direct_peek(Reg(100)) else { break 'direct None };
            fast_u0_f24::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0, a1, a2)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(427, Reg(54), value) { return exit; }
            break 'b433;
        }
    }
    match ctx.call_method_known(427, MethodSiteId(9), Reg(54), phera_aot_u0_f24::<G>) {
        Ok(428) => {}
        Ok(433) => { break 'b433; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(428, Reg(10), NameId(52)) {
        Ok(429) => {}
        Ok(430) => { break 'b430; }
        Ok(433) => { break 'b433; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(429, Reg(54)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(430, Reg(99)) { return exit; }
    if let Err(exit) = ctx.send_value(431, Reg(100)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(432, Reg(54), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(54)) { return CompiledExit::Destructors { ip: 434 }; }
    break 'b455;
    }
    if let Err(exit) = ctx.instance_of(435, Reg(54), Reg(53), SymbolId(13)) { return exit; }
    match ctx.is_truthy(436, Reg(54)) {
        Ok(true) => { break 'b438; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b454;
    }
    if let Err(exit) = ctx.assign_take(438, Reg(3), Reg(53)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(439, BuiltinUnary::GetClass, Reg(55), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(440, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 442 }; }
    if let Err(exit) = ctx.load_const(442, Reg(55), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(443, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 445 }; }
    match ctx.call_method_at(445, MethodSiteId(10), Reg(55)) {
        Ok(446) => {}
        Ok(448) => { break 'b448; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(446, Reg(3), NameId(47)) {
        Ok(447) => {}
        Ok(448) => { break 'b448; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(447, Reg(55)) { return exit; }
    }
    if let Err(exit) = ctx.echo(448, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 450 }; }
    if let Err(exit) = ctx.load_const(450, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(451, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 453 }; }
    break 'b455;
    }
    return ctx.interpret_at(454);
    }
    if let Err(exit) = ctx.fetch_prop_at(455, (Reg(55), Reg(10)), PathId(11), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(456, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 458 }; }
    if let Err(exit) = ctx.load_const(458, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(459, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 461 }; }
    if let Err(exit) = ctx.fetch_prop_at(461, (Reg(55), Reg(10)), PathId(12), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(462, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 464 }; }
    if let Err(exit) = ctx.load_const(464, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(465, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 467 }; }
    if let Err(exit) = ctx.fetch_prop_at(467, (Reg(55), Reg(10)), PathId(13), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(468, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 470 }; }
    if let Err(exit) = ctx.load_const(470, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(471, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 473 }; }
    if let Err(exit) = ctx.load_const(473, Reg(55), ConstId(48)) { return exit; }
    if ctx.load_int(Reg(101), 7i64) { return CompiledExit::Destructors { ip: 475 }; }
    if let Err(exit) = ctx.load_const(475, Reg(102), ConstId(51)) { return exit; }
    if !G && !RESTARTS_U0_F24.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(11), receiver, 3, phera_aot_u0_f24::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(55)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(101)) else { break 'direct None };
            let Some(a2) = ctx.direct_peek(Reg(102)) else { break 'direct None };
            fast_u0_f24::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0, a1, a2)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(476, Reg(55), value) { return exit; }
            break 'b482;
        }
    }
    match ctx.call_method_known(476, MethodSiteId(11), Reg(55), phera_aot_u0_f24::<G>) {
        Ok(477) => {}
        Ok(482) => { break 'b482; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(477, Reg(10), NameId(52)) {
        Ok(478) => {}
        Ok(479) => { break 'b479; }
        Ok(482) => { break 'b482; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(478, Reg(55)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(479, Reg(101)) { return exit; }
    if let Err(exit) = ctx.send_value(480, Reg(102)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(481, Reg(55), phera_aot_u0_f24::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 483 }; }
    if let Err(exit) = ctx.fetch_prop_at(483, (Reg(55), Reg(10)), PathId(14), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(484, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 486 }; }
    if let Err(exit) = ctx.load_const(486, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(487, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 489 }; }
    if let Err(exit) = ctx.fetch_prop_at(489, (Reg(55), Reg(10)), PathId(15), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(490, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 492 }; }
    if let Err(exit) = ctx.load_const(492, Reg(55), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(493, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 495 }; }
    if let Err(exit) = ctx.fetch_prop_at(495, (Reg(55), Reg(10)), PathId(16), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(496, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 498 }; }
    if let Err(exit) = ctx.load_const(498, Reg(55), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(499, Reg(55)) { return exit; }
    }
    if ctx.clear_reg(Reg(55)) { return CompiledExit::Destructors { ip: 501 }; }
    if let Err(exit) = ctx.fetch_prop_at(501, (Reg(11), Reg(10)), PathId(17), FetchMode::Read, false) { return exit; }
    }
    if ctx.load_int(Reg(56), 0i64) { return CompiledExit::Destructors { ip: 503 }; }
    if let Err(exit) = ctx.assign_reg(503, Reg(1), Reg(56)) { return exit; }
    break 'b522;
    }
    if !G && !RESTARTS_U0_F25.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(12), receiver, 0, phera_aot_u0_f25::<false>) else { break 'direct None };
            fast_u0_f25::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(505, Reg(57), value) { return exit; }
            break 'b508;
        }
    }
    match ctx.call_method_known(505, MethodSiteId(12), Reg(57), phera_aot_u0_f25::<G>) {
        Ok(506) => {}
        Ok(508) => { break 'b508; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(506, Reg(10), NameId(53)) {
        Ok(507) => {}
        Ok(508) => { break 'b508; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(507, Reg(57), phera_aot_u0_f25::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 509 }; }
    match ctx.call_method_known(509, MethodSiteId(13), Reg(57), phera_aot_u0_f26::<G>) {
        Ok(510) => {}
        Ok(512) => { break 'b512; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(510, Reg(10), NameId(54)) {
        Ok(511) => {}
        Ok(512) => { break 'b512; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(511, Reg(57), phera_aot_u0_f26::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(57)) { return CompiledExit::Destructors { ip: 513 }; }
    match ctx.init_method_call(513, Reg(10), NameId(55)) {
        Ok(514) => {}
        Ok(515) => { break 'b515; }
        Ok(516) => { break 'b516; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(514, Reg(57), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(515, Reg(58), ConstId(52)) { return exit; }
    }
    if let Err(exit) = ctx.concat(516, Reg(57), Reg(57), Reg(58)) { return exit; }
    if let Err(exit) = ctx.concat(517, Reg(57), Reg(57), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(518, Reg(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(519, Reg(57), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(520, phera_bytecode::RegisterSet { first: Reg(57), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(521, IncDec::PostIncrement, Reg(59), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(522, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(505) { return exit; } state = 505; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(523, (Reg(60), Reg(10)), PathId(18), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(524, BinaryOp::Subtract, Reg(60), Reg(60), Reg(11)) { return exit; }
    if let Err(exit) = ctx.echo(525, Reg(60)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(526, Reg(60), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(527, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 529 }; }
    if let Err(exit) = ctx.fetch_prop_at(529, (Reg(60), Reg(10)), PathId(19), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(530, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 532 }; }
    if let Err(exit) = ctx.load_const(532, Reg(60), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(533, Reg(60)) { return exit; }
    }
    if ctx.clear_reg(Reg(60)) { return CompiledExit::Destructors { ip: 535 }; }
    if ctx.load_int(Reg(60), 0i64) { return CompiledExit::Destructors { ip: 536 }; }
    if let Err(exit) = ctx.assign_reg(536, Reg(1), Reg(60)) { return exit; }
    break 'b547;
    }
    match ctx.init_method_call(538, Reg(10), NameId(56)) {
        Ok(539) => {}
        Ok(540) => { break 'b540; }
        Ok(541) => { break 'b541; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(539, Reg(61), ConstId(12)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(540, Reg(62), ConstId(53)) { return exit; }
    }
    if let Err(exit) = ctx.concat(541, Reg(61), Reg(61), Reg(62)) { return exit; }
    if let Err(exit) = ctx.concat(542, Reg(61), Reg(61), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(543, Reg(61)) { return exit; }
    if let Err(exit) = ctx.call_prepared(544, Reg(61)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(545, phera_bytecode::RegisterSet { first: Reg(61), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(546, IncDec::PostIncrement, Reg(63), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(547, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(538) { return exit; } state = 538; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(548, (Reg(64), Reg(10)), PathId(20), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(549, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 551 }; }
    if let Err(exit) = ctx.load_const(551, Reg(64), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(552, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 554 }; }
    if let Err(exit) = ctx.fetch_prop_at(554, (Reg(64), Reg(10)), PathId(21), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(555, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 557 }; }
    if let Err(exit) = ctx.load_const(557, Reg(64), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(558, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 560 }; }
    match ctx.init_call(560, SymbolId(24)) {
        Ok(561) => {}
        Ok(562) => { break 'b562; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F29.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(14), receiver, 0, phera_aot_u0_f29::<false>) else { break 'direct None };
            fast_u0_f29::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(561, Reg(64), value) { return exit; }
            break 'b564;
        }
    }
    match ctx.call_method_known(561, MethodSiteId(14), Reg(64), phera_aot_u0_f29::<G>) {
        Ok(562) => {}
        Ok(564) => { break 'b564; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(562, Reg(10), NameId(57)) {
        Ok(563) => {}
        Ok(564) => { break 'b564; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(563, Reg(64), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(564, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(565, PathId(22)) { return exit; }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(15), receiver, 0, phera_aot_u0_f30::<false>) else { break 'direct None };
            fast_u0_f30::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(566, Reg(64), value) { return exit; }
            break 'b569;
        }
    }
    match ctx.call_method_known(566, MethodSiteId(15), Reg(64), phera_aot_u0_f30::<G>) {
        Ok(567) => {}
        Ok(569) => { break 'b569; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(567, Reg(10), NameId(58)) {
        Ok(568) => {}
        Ok(569) => { break 'b569; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(568, Reg(64), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(569, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(570, PathId(23)) { return exit; }
    match ctx.call_method_at(571, MethodSiteId(16), Reg(64)) {
        Ok(572) => {}
        Ok(574) => { break 'b574; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(572, Reg(10), NameId(59)) {
        Ok(573) => {}
        Ok(574) => { break 'b574; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(573, Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.identical(574, Reg(64), (Reg(64), Reg(10)), false) { return exit; }
    if let Err(exit) = ctx.send_value(575, Reg(64)) { return exit; }
    if let Err(exit) = ctx.send_path(576, PathId(24)) { return exit; }
    if let Err(exit) = ctx.call_prepared(577, Reg(64)) { return exit; }
    }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 579 }; }
    if let Err(exit) = ctx.move_reg(579, Reg(64), Reg(10)) { return exit; }
    if let Err(exit) = ctx.clone_object(580, Reg(65), Reg(64)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(581, Reg(12), Reg(65)) { return exit; }
    if ctx.clear_reg(Reg(64)) { return CompiledExit::Destructors { ip: 583 }; }
    if let Err(exit) = ctx.fetch_prop_at(583, (Reg(66), Reg(12)), PathId(25), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(584, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 586 }; }
    if let Err(exit) = ctx.load_const(586, Reg(66), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(587, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 589 }; }
    if let Err(exit) = ctx.fetch_prop_at(589, (Reg(66), Reg(10)), PathId(26), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(590, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 592 }; }
    if let Err(exit) = ctx.load_const(592, Reg(66), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(593, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 595 }; }
    if let Err(exit) = ctx.unset_path(595, PathId(27)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(596, Reg(66), ConstId(54)) { return exit; }
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(17), receiver, 1, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(66)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(597, Reg(66), value) { return exit; }
            break 'b601;
        }
    }
    match ctx.call_method_known(597, MethodSiteId(17), Reg(66), phera_aot_u0_f19::<G>) {
        Ok(598) => {}
        Ok(601) => { break 'b601; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(598, Reg(10), NameId(48)) {
        Ok(599) => {}
        Ok(600) => { break 'b600; }
        Ok(601) => { break 'b601; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(599, Reg(66)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(600, Reg(66), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 602 }; }
    if let Err(exit) = ctx.fetch_prop_at(602, (Reg(66), Reg(10)), PathId(28), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(603, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 605 }; }
    if let Err(exit) = ctx.load_const(605, Reg(66), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(606, Reg(66)) { return exit; }
    }
    if ctx.clear_reg(Reg(66)) { return CompiledExit::Destructors { ip: 608 }; }
    if let Err(exit) = ctx.make_reference(608, Reg(93), PathId(29)) { return exit; }
    }
    return ctx.interpret_at(609);
    }
    if ctx.clear_reg(Reg(93)) { return CompiledExit::Destructors { ip: 611 }; }
    if let Err(exit) = ctx.move_reg(611, Reg(67), Reg(13)) { return exit; }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 613 }; }
    if let Err(exit) = ctx.load_const(613, Reg(67), ConstId(55)) { return exit; }
    if !G && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(10)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(18), receiver, 1, phera_aot_u0_f19::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(67)) else { break 'direct None };
            fast_u0_f19::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(614, Reg(67), value) { return exit; }
            break 'b618;
        }
    }
    match ctx.call_method_known(614, MethodSiteId(18), Reg(67), phera_aot_u0_f19::<G>) {
        Ok(615) => {}
        Ok(618) => { break 'b618; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(615, Reg(10), NameId(48)) {
        Ok(616) => {}
        Ok(617) => { break 'b617; }
        Ok(618) => { break 'b618; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(616, Reg(67)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(617, Reg(67), phera_aot_u0_f19::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 619 }; }
    if let Err(exit) = ctx.move_reg(619, Reg(67), Reg(13)) { return exit; }
    if let Err(exit) = ctx.echo(620, Reg(67)) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 622 }; }
    if let Err(exit) = ctx.load_const(622, Reg(67), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(623, Reg(67)) { return exit; }
    }
    if ctx.clear_reg(Reg(67)) { return CompiledExit::Destructors { ip: 625 }; }
    if let Err(exit) = ctx.unset_path(625, PathId(31)) { return exit; }
    }
    match ctx.new_object(626, SymbolId(12)) {
        Ok(627) => {}
        Ok(628) => { break 'b628; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(627, Reg(67)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(628, Reg(14), Reg(67)) { return exit; }
    if ctx.load_int(Reg(68), 0i64) { return CompiledExit::Destructors { ip: 630 }; }
    if let Err(exit) = ctx.assign_reg(630, Reg(1), Reg(68)) { return exit; }
    break 'b640;
    }
    if let Err(exit) = ctx.move_reg(632, Reg(94), Reg(14)) { return exit; }
    if let Err(exit) = ctx.load_const(633, Reg(69), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.load_const(634, Reg(70), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.concat(635, Reg(69), Reg(69), Reg(70)) { return exit; }
    if let Err(exit) = ctx.concat(636, Reg(95), Reg(69), Reg(1)) { return exit; }
    'c637: {
    if !G && !RESTARTS_U0_F33.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(32), 2, phera_aot_u0_f33::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(94)) else { break 'direct None };
            let Some(a1) = ctx.direct_peek(Reg(95)) else { break 'direct None };
            fast_u0_f33::<G>(ctx, g, VmVal::UNDEF, DirectClass::NONE, depth, a0, a1)
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(94));
            ctx.direct_consume(Reg(95));
            if let Err(exit) = ctx.direct_result_val(637, Reg(69), value) { return exit; }
            break 'c637;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(637, FunctionId(32), (Reg(94), 2), (false, Reg(69)), phera_aot_u0_f33::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.clear_set(638, phera_bytecode::RegisterSet { first: Reg(69), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(639, IncDec::PostIncrement, Reg(71), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(640, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(632) { return exit; } state = 632; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(641, (Reg(72), Reg(14)), PathId(32), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(642, Reg(72)) { return exit; }
    }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 644 }; }
    if let Err(exit) = ctx.load_const(644, Reg(72), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(645, Reg(72)) { return exit; }
    }
    if ctx.clear_reg(Reg(72)) { return CompiledExit::Destructors { ip: 647 }; }
    if ctx.load_int(Reg(72), 0i64) { return CompiledExit::Destructors { ip: 648 }; }
    if let Err(exit) = ctx.assign_reg(648, Reg(1), Reg(72)) { return exit; }
    break 'b689;
    }
    match ctx.new_object(650, SymbolId(26)) {
        Ok(651) => {}
        Ok(652) => { break 'b652; }
        Ok(655) => { break 'b655; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(651, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(652, ConstId(1)) { return exit; }
    if let Err(exit) = ctx.send_const(653, ConstId(57)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(654, Reg(73), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(655, Reg(15), Reg(73)) { return exit; }
    match ctx.new_object(656, SymbolId(26)) {
        Ok(657) => {}
        Ok(658) => { break 'b658; }
        Ok(660) => { break 'b660; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(74), 10i64) { return CompiledExit::Destructors { ip: 658 }; }
    }
    if let Err(exit) = ctx.send_value(658, Reg(74)) { return exit; }
    if let Err(exit) = ctx.send_local(659, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.new_array(660, Reg(74), 1) { return exit; }
    if let Err(exit) = ctx.move_reg(661, Reg(75), Reg(1)) { return exit; }
    if let Err(exit) = ctx.array_push(662, Reg(74), Reg(75)) { return exit; }
    if let Err(exit) = ctx.send_value(663, Reg(74)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(664, Reg(74), phera_aot_u0_f34::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(75)) { return CompiledExit::Destructors { ip: 666 }; }
    if let Err(exit) = ctx.assign_take(666, Reg(16), Reg(74)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(667, (Reg(76), Reg(16)), PathId(33), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(668, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 670 }; }
    if let Err(exit) = ctx.load_const(670, Reg(76), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(671, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 673 }; }
    if let Err(exit) = ctx.fetch_prop_at(673, (Reg(76), Reg(16)), PathId(34), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(674, (Reg(77), Reg(76)), PathId(35), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 676 }; }
    if let Err(exit) = ctx.echo(676, Reg(77)) { return exit; }
    }
    if ctx.clear_reg(Reg(77)) { return CompiledExit::Destructors { ip: 678 }; }
    if let Err(exit) = ctx.load_const(678, Reg(76), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(679, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 681 }; }
    if let Err(exit) = ctx.fetch_prop_at(681, (Reg(94), Reg(16)), PathId(36), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(682, SymbolId(15), (Reg(94), 1), Reg(76), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(683, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 685 }; }
    if let Err(exit) = ctx.load_const(685, Reg(76), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(686, Reg(76)) { return exit; }
    }
    if ctx.clear_reg(Reg(76)) { return CompiledExit::Destructors { ip: 688 }; }
    if let Err(exit) = ctx.inc_dec_local(688, IncDec::PostIncrement, Reg(78), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(689, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(650) { return exit; } state = 650; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(690, SymbolId(27)) {
        Ok(691) => {}
        Ok(692) => { break 'b692; }
        Ok(694) => { break 'b694; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(79), 1i64) { return CompiledExit::Destructors { ip: 692 }; }
    }
    if let Err(exit) = ctx.send_value(692, Reg(79)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(693, Reg(79), phera_aot_u0_f36::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(694, Reg(17), Reg(79)) { return exit; }
    if ctx.load_int(Reg(81), 2i64) { return CompiledExit::Destructors { ip: 696 }; }
    if !G && !RESTARTS_U0_F37.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(17)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(19), receiver, 1, phera_aot_u0_f37::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(81)) else { break 'direct None };
            fast_u0_f37::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(696, Reg(81), value) { return exit; }
            break 'b700;
        }
    }
    match ctx.call_method_known(696, MethodSiteId(19), Reg(81), phera_aot_u0_f37::<G>) {
        Ok(697) => {}
        Ok(700) => { break 'b700; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(697, Reg(17), NameId(61)) {
        Ok(698) => {}
        Ok(699) => { break 'b699; }
        Ok(700) => { break 'b700; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(698, Reg(81)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(699, Reg(81), phera_aot_u0_f37::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(81)) { return CompiledExit::Destructors { ip: 701 }; }
    break 'b722;
    }
    if let Err(exit) = ctx.instance_of(702, Reg(81), Reg(80), SymbolId(22)) { return exit; }
    match ctx.is_truthy(703, Reg(81)) {
        Ok(true) => { break 'b705; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b721;
    }
    if let Err(exit) = ctx.assign_take(705, Reg(3), Reg(80)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(706, BuiltinUnary::GetClass, Reg(82), Reg(3)) { return exit; }
    if let Err(exit) = ctx.echo(707, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 709 }; }
    if let Err(exit) = ctx.load_const(709, Reg(82), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.echo(710, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 712 }; }
    match ctx.call_method_at(712, MethodSiteId(20), Reg(82)) {
        Ok(713) => {}
        Ok(715) => { break 'b715; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(713, Reg(3), NameId(47)) {
        Ok(714) => {}
        Ok(715) => { break 'b715; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(714, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.echo(715, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 717 }; }
    if let Err(exit) = ctx.load_const(717, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(718, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 720 }; }
    break 'b722;
    }
    return ctx.interpret_at(721);
    }
    if let Err(exit) = ctx.load_const(722, Reg(82), ConstId(58)) { return exit; }
    if !G && !RESTARTS_U0_F38.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(17)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(21), receiver, 1, phera_aot_u0_f38::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(82)) else { break 'direct None };
            fast_u0_f38::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(723, Reg(82), value) { return exit; }
            break 'b727;
        }
    }
    match ctx.call_method_known(723, MethodSiteId(21), Reg(82), phera_aot_u0_f38::<G>) {
        Ok(724) => {}
        Ok(727) => { break 'b727; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(724, Reg(17), NameId(62)) {
        Ok(725) => {}
        Ok(726) => { break 'b726; }
        Ok(727) => { break 'b727; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(725, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(726, Reg(82), phera_aot_u0_f38::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 728 }; }
    if let Err(exit) = ctx.fetch_prop_at(728, (Reg(82), Reg(17)), PathId(37), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(729, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 731 }; }
    if let Err(exit) = ctx.load_const(731, Reg(82), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.echo(732, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 734 }; }
    if let Err(exit) = ctx.fetch_prop_at(734, (Reg(82), Reg(17)), PathId(38), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(735, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 737 }; }
    if let Err(exit) = ctx.load_const(737, Reg(82), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(738, Reg(82)) { return exit; }
    }
    if ctx.clear_reg(Reg(82)) { return CompiledExit::Destructors { ip: 740 }; }
    match ctx.new_object(740, SymbolId(28)) {
        Ok(741) => {}
        Ok(742) => { break 'b742; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(741, Reg(82)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(742, Reg(18), Reg(82)) { return exit; }
    if let Err(exit) = ctx.load_const(743, Reg(83), ConstId(59)) { return exit; }
    match ctx.call_method_at(744, MethodSiteId(22), Reg(83)) {
        Ok(745) => {}
        Ok(748) => { break 'b748; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(745, Reg(18), NameId(63)) {
        Ok(746) => {}
        Ok(747) => { break 'b747; }
        Ok(748) => { break 'b748; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(746, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(747, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(748, (Reg(84), Reg(83)), PathId(39), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(83)) { return CompiledExit::Destructors { ip: 750 }; }
    if let Err(exit) = ctx.echo(750, Reg(84)) { return exit; }
    }
    if ctx.clear_reg(Reg(84)) { return CompiledExit::Destructors { ip: 752 }; }
    if let Err(exit) = ctx.load_const(752, Reg(83), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(753, Reg(83)) { return exit; }
    }
    if ctx.clear_reg(Reg(83)) { return CompiledExit::Destructors { ip: 755 }; }
    match ctx.new_object(755, SymbolId(29)) {
        Ok(756) => {}
        Ok(757) => { break 'b757; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(756, Reg(83)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(757, Reg(19), Reg(83)) { return exit; }
    if let Err(exit) = ctx.load_const(758, Reg(85), ConstId(60)) { return exit; }
    match ctx.call_method_at(759, MethodSiteId(23), Reg(85)) {
        Ok(760) => {}
        Ok(763) => { break 'b763; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(760, Reg(19), NameId(63)) {
        Ok(761) => {}
        Ok(762) => { break 'b762; }
        Ok(763) => { break 'b763; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(761, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(762, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 764 }; }
    if let Err(exit) = ctx.fetch_prop_at(764, (Reg(85), Reg(19)), PathId(40), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(765, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 767 }; }
    if let Err(exit) = ctx.load_const(767, Reg(85), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(768, Reg(85)) { return exit; }
    }
    if ctx.clear_reg(Reg(85)) { return CompiledExit::Destructors { ip: 770 }; }
    match ctx.new_object(770, SymbolId(30)) {
        Ok(771) => {}
        Ok(772) => { break 'b772; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(771, Reg(85)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(772, Reg(20), Reg(85)) { return exit; }
    if let Err(exit) = ctx.load_const(773, Reg(86), ConstId(61)) { return exit; }
    match ctx.call_method_at(774, MethodSiteId(24), Reg(86)) {
        Ok(775) => {}
        Ok(778) => { break 'b778; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(775, Reg(20), NameId(63)) {
        Ok(776) => {}
        Ok(777) => { break 'b777; }
        Ok(778) => { break 'b778; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(776, Reg(86)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(777, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 779 }; }
    if let Err(exit) = ctx.fetch_prop_at(779, (Reg(86), Reg(20)), PathId(41), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(780, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 782 }; }
    if let Err(exit) = ctx.load_const(782, Reg(86), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(783, Reg(86)) { return exit; }
    }
    if ctx.clear_reg(Reg(86)) { return CompiledExit::Destructors { ip: 785 }; }
    match ctx.new_object(785, SymbolId(31)) {
        Ok(786) => {}
        Ok(787) => { break 'b787; }
        Ok(789) => { break 'b789; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_class_name(786, Reg(86), SymbolId(32)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(787, Reg(86)) { return exit; }
    if let Err(exit) = ctx.call_prepared(788, Reg(86)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(789, Reg(21), Reg(86)) { return exit; }
    match ctx.init_method_call(790, Reg(21), NameId(64)) {
        Ok(791) => {}
        Ok(792) => { break 'b792; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(791);
    }
    if let Err(exit) = ctx.send_value(792, Reg(87)) { return exit; }
    if let Err(exit) = ctx.call_prepared(793, Reg(87)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(794, Reg(22), Reg(87)) { return exit; }
    if let Err(exit) = ctx.load_const(795, Reg(88), ConstId(62)) { return exit; }
    if let Err(exit) = ctx.echo(796, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 798 }; }
    if ctx.load_int(Reg(88), 5i64) { return CompiledExit::Destructors { ip: 799 }; }
    if !G && !RESTARTS_U0_F52.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(22)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(25), receiver, 1, phera_aot_u0_f52::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(88)) else { break 'direct None };
            fast_u0_f52::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(799, Reg(88), value) { return exit; }
            break 'b803;
        }
    }
    match ctx.call_method_known(799, MethodSiteId(25), Reg(88), phera_aot_u0_f52::<G>) {
        Ok(800) => {}
        Ok(803) => { break 'b803; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(800, Reg(22), NameId(65)) {
        Ok(801) => {}
        Ok(802) => { break 'b802; }
        Ok(803) => { break 'b803; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(801, Reg(88)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(802, Reg(88), phera_aot_u0_f52::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 804 }; }
    if let Err(exit) = ctx.fetch_prop_at(804, (Reg(88), Reg(22)), PathId(42), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(805, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 807 }; }
    if let Err(exit) = ctx.load_const(807, Reg(88), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(808, Reg(88)) { return exit; }
    }
    if ctx.clear_reg(Reg(88)) { return CompiledExit::Destructors { ip: 810 }; }
    match ctx.new_object(810, SymbolId(33)) {
        Ok(811) => {}
        Ok(812) => { break 'b812; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(811, Reg(88)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(812, Reg(23), Reg(88)) { return exit; }
    if let Err(exit) = ctx.load_const(813, Reg(89), ConstId(42)) { return exit; }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(26), receiver, 1, phera_aot_u0_f49::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(89)) else { break 'direct None };
            fast_u0_f49::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(814, Reg(89), value) { return exit; }
            break 'b818;
        }
    }
    match ctx.call_method_known(814, MethodSiteId(26), Reg(89), phera_aot_u0_f49::<G>) {
        Ok(815) => {}
        Ok(818) => { break 'b818; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(815, Reg(23), NameId(66)) {
        Ok(816) => {}
        Ok(817) => { break 'b817; }
        Ok(818) => { break 'b818; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(816, Reg(89)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(817, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 819 }; }
    match ctx.init_method_call(819, Reg(23), NameId(66)) {
        Ok(820) => {}
        Ok(821) => { break 'b821; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(820, SymbolId(34)) {
        Ok(821) => {}
        Ok(822) => { break 'b822; }
        Ok(823) => { break 'b823; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(821, ConstId(63)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(822, Reg(89), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(823, Reg(89)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(824, Reg(90), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(90)) { return CompiledExit::Destructors { ip: 826 }; }
    match ctx.init_method_call(826, Reg(23), NameId(66)) {
        Ok(827) => {}
        Ok(828) => { break 'b828; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.new_object(827, SymbolId(34)) {
        Ok(828) => {}
        Ok(829) => { break 'b829; }
        Ok(830) => { break 'b830; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(828, ConstId(64)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(829, Reg(89), phera_aot_u0_f47::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_take(830, Reg(89)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(831, Reg(90), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(90)) { return CompiledExit::Destructors { ip: 833 }; }
    if let Err(exit) = ctx.load_const(833, Reg(89), ConstId(65)) { return exit; }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(27), receiver, 1, phera_aot_u0_f49::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(89)) else { break 'direct None };
            fast_u0_f49::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(834, Reg(89), value) { return exit; }
            break 'b838;
        }
    }
    match ctx.call_method_known(834, MethodSiteId(27), Reg(89), phera_aot_u0_f49::<G>) {
        Ok(835) => {}
        Ok(838) => { break 'b838; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(835, Reg(23), NameId(66)) {
        Ok(836) => {}
        Ok(837) => { break 'b837; }
        Ok(838) => { break 'b838; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(836, Reg(89)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(837, Reg(89), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 839 }; }
    if let Err(exit) = ctx.load_const(839, Reg(89), ConstId(66)) { return exit; }
    if let Err(exit) = ctx.echo(840, Reg(89)) { return exit; }
    }
    if ctx.clear_reg(Reg(89)) { return CompiledExit::Destructors { ip: 842 }; }
    if ctx.load_int(Reg(89), 0i64) { return CompiledExit::Destructors { ip: 843 }; }
    if let Err(exit) = ctx.assign_reg(843, Reg(1), Reg(89)) { return exit; }
    break 'b851;
    }
    if !G && !RESTARTS_U0_F49.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(23)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(28), receiver, 1, phera_aot_u0_f49::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_peek(Reg(1)) else { break 'direct None };
            fast_u0_f49::<G>(ctx, g, receiver, DirectClass::NONE, depth, a0)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(845, Reg(90), value) { return exit; }
            break 'b849;
        }
    }
    match ctx.call_method_known(845, MethodSiteId(28), Reg(90), phera_aot_u0_f49::<G>) {
        Ok(846) => {}
        Ok(849) => { break 'b849; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(846, Reg(23), NameId(66)) {
        Ok(847) => {}
        Ok(848) => { break 'b848; }
        Ok(849) => { break 'b849; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(847, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(848, Reg(90), phera_aot_u0_f49::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(90)) { return CompiledExit::Destructors { ip: 850 }; }
    if let Err(exit) = ctx.inc_dec_local(850, IncDec::PostIncrement, Reg(91), Reg(1)) { return exit; }
    }
    match ctx.compare_int_branch(851, BinaryOp::Less, Reg(1), 3i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(845) { return exit; } state = 845; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(852, (Reg(92), Reg(23)), PathId(43), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(853, Reg(92)) { return exit; }
    }
    if ctx.clear_reg(Reg(92)) { return CompiledExit::Destructors { ip: 855 }; }
    if let Err(exit) = ctx.load_const(855, Reg(92), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.echo(856, Reg(92)) { return exit; }
    }
    return ctx.return_at(857, None);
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
