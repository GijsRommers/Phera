//! Generated native AOT unit `parity_cross_lib.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, CallResult, ConstId, FetchMode, MethodSiteId, NameId, PathId, Reg, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectMask, Restarts, VmVal};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u1_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.return_at(2, Some(Reg(0)));
}

// PHP: lib_double
pub fn phera_aot_u1_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U1_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u1_f1::<G>(ctx, f, this, called, depth, a0)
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
    if let Err(exit) = ctx.binary_int(0, BinaryOp::Multiply, Reg(1), Reg(0), 2i32) { return exit; }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U1_F1: Restarts = Restarts::new();

// PHP: lib_double (direct form)
#[inline]
pub fn fast_u1_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U1_F1.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U1_F1.give_up(); return None; }
    let value = fast_u1_f1_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U1_F1.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u1_f1_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_binary(BinaryOp::Multiply, direct::read(r0)?, VmVal::from_i48_unchecked(2i64))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let mut value = direct::take_slot(&mut locals, &mut rc_mask, 0)?; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: lib_fail
pub fn phera_aot_u1_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U1_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u1_f2::<G>(ctx, f, this, called, depth, a0)
        };
        if let Some(value) = value { return ctx.direct_entered_val(13, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b13: {    'b12: {    'b11: {    'b10: {    'b9: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.compare_int_branch(0, BinaryOp::Less, Reg(0), 0i32) {
        Ok(false) => { break 'b12; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(1, SymbolId(0)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(2, Reg(1), ConstId(0)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(1)) { return exit; }
    }
    if let Err(exit) = ctx.concat(4, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(5, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.send_take(7, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(8, Reg(1)) { return exit; }
    }
    return ctx.interpret_at(9);
    }
    if let Err(exit) = ctx.clear_set(10, phera_bytecode::RegisterSet { first: Reg(1), others: 1 }) { return exit; }
    }
    break 'b12;
    }
    return ctx.return_at(12, Some(Reg(0)));
    }
    return ctx.return_at(13, None);
}

pub(crate) static RESTARTS_U1_F2: Restarts = Restarts::new();

// PHP: lib_fail (direct form)
#[inline]
pub fn fast_u1_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U1_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U1_F2.give_up(); return None; }
    let value = fast_u1_f2_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U1_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u1_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut r0: VmVal = a0;
    if r0.is_defined() && !ctx.direct_param_ref(f, 0, r0) { return None; }
    'b12: {
    if !ctx.direct_holds(BinaryOp::Less, direct::read(r0)?, VmVal::from_i48_unchecked(0i64))? { break 'b12; }
    return None;
    }
    { let mut value = ctx.direct_dup(direct::read(r0)?); if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
}

// PHP: lib_trace
pub fn phera_aot_u1_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b17: {    'b15: {    'b9: {    'b4: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        4 => break 'b4,
        9 => break 'b9,
        15 => break 'b15,
        17 => break 'b17,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.call_native_direct(0, SymbolId(1), (Reg(8), 0), Reg(0), CallResult::Used) { return exit; }
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    if let Err(exit) = ctx.load_const(2, Reg(3), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.fetch_path(3, Reg(4), PathId(0), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.load_const(4, Reg(5), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(4), Reg(4), Reg(5)) { return exit; }
    if ctx.load_int(Reg(5), 0i64) { return CompiledExit::Destructors { ip: 7 }; }
    if let Err(exit) = ctx.load_const(7, Reg(6), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.fetch_path(8, Reg(7), PathId(1), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.concat(9, Reg(4), Reg(4), Reg(7)) { return exit; }
    if let Err(exit) = ctx.load_const(10, Reg(5), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.concat(11, Reg(4), Reg(4), Reg(5)) { return exit; }
    if ctx.load_int(Reg(5), 1i64) { return CompiledExit::Destructors { ip: 13 }; }
    if let Err(exit) = ctx.load_const(13, Reg(6), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.fetch_path(14, Reg(7), PathId(2), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.concat(15, Reg(4), Reg(4), Reg(7)) { return exit; }
    return ctx.return_at(16, Some(Reg(4)));
    }
    return ctx.return_at(17, None);
}

// PHP: LibBase::__construct
pub fn phera_aot_u1_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U1_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            let Some(a0) = ctx.direct_peek_opt(Reg(0)) else { break 'enter None };
            fast_u1_f4::<G>(ctx, f, this, called, depth, a0)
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
    if let Err(exit) = ctx.load_const(1, Reg(0), ConstId(6)) { return exit; }
    }
    if let Err(exit) = ctx.assign_prop_at(2, (Reg(0), Reg(0)), PathId(0), true) { return exit; }
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U1_F4: Restarts = Restarts::new();

// PHP: LibBase::__construct (direct form)
#[inline]
pub fn fast_u1_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    if G || RESTARTS_U1_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U1_F4.give_up(); return None; }
    let value = fast_u1_f4_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U1_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u1_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32, a0: VmVal) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    if a0.is_defined() { let v = ctx.direct_dup(a0); direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, v); }
    if !ctx.direct_param_slot(f, 0, &mut locals, &mut rc_mask, 0) { return None; }
    'b2: {
    if locals[0].is_defined() { break 'b2; }
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    }
    { let object = direct::read(this)?; let v0 = direct::read(locals[0])?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    return Some(VmVal::NULL);
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: LibBase::name
pub fn phera_aot_u1_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U1_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u1_f5::<G>(ctx, f, this, called, depth)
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(7)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U1_F5: Restarts = Restarts::new();

// PHP: LibBase::name (direct form)
#[inline]
pub fn fast_u1_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U1_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U1_F5.give_up(); return None; }
    let value = fast_u1_f5_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U1_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u1_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    { let mut value = ctx.direct_const(f, ConstId(7))?; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
}

// PHP: LibBase::tag
pub fn phera_aot_u1_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U1_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u1_f6::<G>(ctx, f, this, called, depth)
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

pub(crate) static RESTARTS_U1_F6: Restarts = Restarts::new();

// PHP: LibBase::tag (direct form)
#[inline]
pub fn fast_u1_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U1_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U1_F6.give_up(); return None; }
    let value = fast_u1_f6_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U1_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u1_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 1];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_prop(f, PathId(0), direct::read(this)?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let mut value = direct::take_slot(&mut locals, &mut rc_mask, 0)?; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}

// PHP: LibBase::create
pub fn phera_aot_u1_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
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
    match ctx.new_object(0, SymbolId(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u1_f4::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

// PHP: LibBase::who
pub fn phera_aot_u1_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U1_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_peek_this();
        let value = 'enter: {
            fast_u1_f8::<G>(ctx, f, this, called, depth)
        };
        if let Some(value) = value { return ctx.direct_entered_val(18, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b18: {    'b16: {    'b15: {    'b14: {    'b12: {    'b8: {    'b7: {    'b6: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        12 => break 'b12,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        18 => break 'b18,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_class_name(0, Reg(0), SymbolId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if !G && !RESTARTS_U1_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u1_f5::<false>) else { break 'direct None };
            fast_u1_f5::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(3, Reg(2), value) { return exit; }
            break 'b8;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(0), Reg(2), phera_aot_u1_f5::<G>) {
        Ok(4) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(4, Reg(1)) { return exit; }
    match ctx.init_method_call(5, Reg(1), NameId(4)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 7 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(7, Reg(2), phera_aot_u1_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(0), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(9, Reg(1), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(10, Reg(0), Reg(0), Reg(1)) { return exit; }
    if !G && !RESTARTS_U1_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_peek(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u1_f6::<false>) else { break 'direct None };
            fast_u1_f6::<G>(ctx, g, receiver, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result_val(11, Reg(2), value) { return exit; }
            break 'b16;
        }
    }
    match ctx.call_method_known(11, MethodSiteId(1), Reg(2), phera_aot_u1_f6::<G>) {
        Ok(12) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.fetch_this(12, Reg(1)) { return exit; }
    match ctx.init_method_call(13, Reg(1), NameId(2)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 15 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(2), phera_aot_u1_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(16, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(17, Some(Reg(0)));
    }
    return ctx.return_at(18, None);
}

pub(crate) static RESTARTS_U1_F8: Restarts = Restarts::new();

// PHP: LibBase::who (direct form)
#[inline]
pub fn fast_u1_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    if G || RESTARTS_U1_F8.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U1_F8.give_up(); return None; }
    let value = fast_u1_f8_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U1_F8.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u1_f8_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: VmVal, called: DirectClass, depth: u32) -> Option<VmVal> {
    let mut locals = [VmVal::UNDEF; 3];
    let mut rc_mask: u64 = 0;
    let res = (|| -> Option<VmVal> {
    { let value = ctx.direct_class_name(f, SymbolId(2), (this, called))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[0])?, direct::read(locals[1])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b8: {
    if RESTARTS_U1_F5.off() { return None; }
    { let receiver = direct::read(locals[1])?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u1_f5::<false>)?; let value = fast_u1_f5::<G>(ctx, g, receiver, DirectClass::NONE, depth + 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    break 'b8;
    }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[0])?, direct::read(locals[2])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let value = ctx.direct_const(f, ConstId(8))?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 1, value); }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[0])?, direct::read(locals[1])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    'b16: {
    if RESTARTS_U1_F6.off() { return None; }
    { let receiver = direct::read(locals[1])?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u1_f6::<false>)?; let value = fast_u1_f6::<G>(ctx, g, receiver, DirectClass::NONE, depth + 1)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 2, value); }
    break 'b16;
    }
    { let value = ctx.direct_binary(BinaryOp::Concat, direct::read(locals[0])?, direct::read(locals[2])?)?; direct::set_slot(ctx, &mut locals, &mut rc_mask, 0, value); }
    { let mut value = direct::take_slot(&mut locals, &mut rc_mask, 0)?; if !ctx.direct_return(f, &mut value) { ctx.direct_discard(value); return None; } return Some(value); }
    return None;
    })();
    if !DirectMask::is_zero(rc_mask) { ctx.direct_release(&locals, rc_mask); }
    res
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u1_f0::<false>, phera_aot_u1_f0::<true>)),
    (1, CompiledBodyPair::compact_with_guarded(phera_aot_u1_f1::<false>, phera_aot_u1_f1::<true>, &RESTARTS_U1_F1).leaf()),
    (2, CompiledBodyPair::compact_with_guarded(phera_aot_u1_f2::<false>, phera_aot_u1_f2::<true>, &RESTARTS_U1_F2).leaf()),
    (3, CompiledBodyPair::lowered_with_guarded(phera_aot_u1_f3::<false>, phera_aot_u1_f3::<true>)),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u1_f4::<false>, phera_aot_u1_f4::<true>, &RESTARTS_U1_F4).leaf()),
    (5, CompiledBodyPair::compact_with_guarded(phera_aot_u1_f5::<false>, phera_aot_u1_f5::<true>, &RESTARTS_U1_F5).leaf()),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u1_f6::<false>, phera_aot_u1_f6::<true>, &RESTARTS_U1_F6).leaf()),
    (7, CompiledBodyPair::lowered_with_guarded(phera_aot_u1_f7::<false>, phera_aot_u1_f7::<true>)),
    (8, CompiledBodyPair::compact_with_guarded(phera_aot_u1_f8::<false>, phera_aot_u1_f8::<true>, &RESTARTS_U1_F8)),
];
