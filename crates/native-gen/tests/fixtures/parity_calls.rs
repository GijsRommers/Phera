//! Generated native AOT unit `parity_calls.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ClassBinding, ConstId, FetchMode, FinallyEntry, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b115: {    'b112: {    'b111: {    'b109: {    'b108: {    'b106: {    'b104: {    'b101: {    'b100: {    'b99: {    'b97: {    'b94: {    'b93: {    'b92: {    'b91: {    'b89: {    'b86: {    'b83: {    'b80: {    'b78: {    'b75: {    'b72: {    'b71: {    'b68: {    'b65: {    'b64: {    'b61: {    'b58: {    'b57: {    'b51: {    'b50: {    'b48: {    'b45: {    'b44: {    'b42: {    'b39: {    'b38: {    'b35: {    'b32: {    'b31: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b15: {    'b14: {    'b13: {    'b11: {    'b10: {    'b9: {    'b7: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        7 => break 'b7,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        17 => break 'b17,
        18 => break 'b18,
        21 => break 'b21,
        24 => break 'b24,
        25 => break 'b25,
        28 => break 'b28,
        31 => break 'b31,
        32 => break 'b32,
        35 => break 'b35,
        38 => break 'b38,
        39 => break 'b39,
        42 => break 'b42,
        44 => break 'b44,
        45 => break 'b45,
        48 => break 'b48,
        50 => break 'b50,
        51 => break 'b51,
        57 => break 'b57,
        58 => break 'b58,
        61 => break 'b61,
        64 => break 'b64,
        65 => break 'b65,
        68 => break 'b68,
        71 => break 'b71,
        72 => break 'b72,
        75 => break 'b75,
        78 => break 'b78,
        80 => break 'b80,
        83 => break 'b83,
        86 => break 'b86,
        89 => break 'b89,
        91 => break 'b91,
        92 => break 'b92,
        93 => break 'b93,
        94 => break 'b94,
        97 => break 'b97,
        99 => break 'b99,
        100 => break 'b100,
        101 => break 'b101,
        104 => break 'b104,
        106 => break 'b106,
        108 => break 'b108,
        109 => break 'b109,
        111 => break 'b111,
        112 => break 'b112,
        115 => break 'b115,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    if ctx.load_int(Reg(6), 100i64) { return CompiledExit::Destructors { ip: 2 }; }
    'c2: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            if let Err(exit) = ctx.direct_result(2, Reg(1), value) { return exit; }
            break 'c2;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(1), (Reg(6), 1), (false, Reg(1)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(3, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 5 }; }
    if let Err(exit) = ctx.load_const(5, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(6, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 8 }; }
    match ctx.init_static_call(8, (SymbolId(1), SymbolId(2)), ClassBinding::Explicit) {
        Ok(9) => {}
        Ok(10) => { break 'b10; }
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(9, ConstId(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(10, Reg(1), phera_aot_u0_f5::<G>) { return exit; }
    }
    if ctx.load_int(Reg(2), 200i64) { return CompiledExit::Destructors { ip: 12 }; }
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f4::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f4::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(12, Reg(2), value) { return exit; }
            break 'b17;
        }
    }
    match ctx.call_method_known(12, MethodSiteId(0), Reg(2), phera_aot_u0_f4::<G>) {
        Ok(13) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(13, Reg(1), NameId(1)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(14, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.call_prepared_known(16, Reg(2), phera_aot_u0_f4::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(17, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 22 }; }
    if ctx.load_int(Reg(6), 150i64) { return CompiledExit::Destructors { ip: 23 }; }
    'c23: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            if let Err(exit) = ctx.direct_result(23, Reg(1), value) { return exit; }
            break 'c23;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(23, FunctionId(5), (Reg(6), 1), (false, Reg(1)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(24, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(27, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 29 }; }
    if ctx.load_int(Reg(6), 1i64) { return CompiledExit::Destructors { ip: 30 }; }
    if let Err(exit) = ctx.call_direct_compiled(30, FunctionId(7), (Reg(6), 1), (false, Reg(1)), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(31, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 33 }; }
    if let Err(exit) = ctx.load_const(33, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(34, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 36 }; }
    if ctx.load_int(Reg(6), 5i64) { return CompiledExit::Destructors { ip: 37 }; }
    if let Err(exit) = ctx.call_direct_compiled(37, FunctionId(7), (Reg(6), 1), (false, Reg(1)), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(38, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 40 }; }
    if let Err(exit) = ctx.load_const(40, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(41, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 43 }; }
    if let Err(exit) = ctx.call_direct_compiled(43, FunctionId(9), (Reg(6), 0), (false, Reg(1)), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(44, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 46 }; }
    if let Err(exit) = ctx.load_const(46, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(47, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 49 }; }
    match ctx.init_call(49, SymbolId(6)) {
        Ok(50) => {}
        Ok(51) => { break 'b51; }
        Ok(57) => { break 'b57; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(1), 1i64) { return CompiledExit::Destructors { ip: 51 }; }
    }
    if let Err(exit) = ctx.send_value(51, Reg(1)) { return exit; }
    if ctx.load_int(Reg(1), 2i64) { return CompiledExit::Destructors { ip: 53 }; }
    if let Err(exit) = ctx.send_value(53, Reg(1)) { return exit; }
    if ctx.load_int(Reg(1), 3i64) { return CompiledExit::Destructors { ip: 55 }; }
    if let Err(exit) = ctx.send_value(55, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(56, Reg(1), phera_aot_u0_f11::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(57, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 59 }; }
    if let Err(exit) = ctx.load_const(59, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(60, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 62 }; }
    if let Err(exit) = ctx.load_const(62, Reg(6), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(63, FunctionId(11), (Reg(6), 1), (false, Reg(1)), phera_aot_u0_f12::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(64, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 66 }; }
    if let Err(exit) = ctx.load_const(66, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(67, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 69 }; }
    if ctx.load_int(Reg(6), 10i64) { return CompiledExit::Destructors { ip: 70 }; }
    if let Err(exit) = ctx.call_direct_compiled(70, FunctionId(12), (Reg(6), 1), (false, Reg(1)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(71, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 73 }; }
    if let Err(exit) = ctx.load_const(73, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(74, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 76 }; }
    if ctx.load_int(Reg(6), 9i64) { return CompiledExit::Destructors { ip: 77 }; }
    'c77: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 1, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            if let Err(exit) = ctx.direct_result(77, Reg(2), value) { return exit; }
            break 'c77;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(77, FunctionId(6), (Reg(6), 1), (false, Reg(2)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 79 }; }
    break 'b109;
    }
    if let Err(exit) = ctx.instance_of(80, Reg(2), Reg(1), SymbolId(10)) { return exit; }
    match ctx.is_truthy(81, Reg(2)) {
        Ok(true) => { break 'b83; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b108;
    }
    if let Err(exit) = ctx.assign_take(83, Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(84, BuiltinUnary::GetClass, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.echo(85, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 87 }; }
    if let Err(exit) = ctx.load_const(87, Reg(3), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(88, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 90 }; }
    match ctx.call_method_at(90, MethodSiteId(1), Reg(3)) {
        Ok(91) => {}
        Ok(93) => { break 'b93; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(91, Reg(0), NameId(2)) {
        Ok(92) => {}
        Ok(93) => { break 'b93; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(92, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.echo(93, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 95 }; }
    if let Err(exit) = ctx.load_const(95, Reg(3), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.echo(96, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 98 }; }
    match ctx.call_method_at(98, MethodSiteId(2), Reg(3)) {
        Ok(99) => {}
        Ok(101) => { break 'b101; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(99, Reg(0), NameId(3)) {
        Ok(100) => {}
        Ok(101) => { break 'b101; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(100, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(101, BuiltinUnary::Count, Reg(4), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 103 }; }
    if let Err(exit) = ctx.echo(103, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(104, Reg(3), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(105, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 107 }; }
    break 'b109;
    }
    return ctx.interpret_at(108);
    }
    if ctx.load_int(Reg(6), 10i64) { return CompiledExit::Destructors { ip: 110 }; }
    'c110: {
    if !G && !RESTARTS_U0_F15.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(14), 1, phera_aot_u0_f15::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            fast_u0_f15::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            if let Err(exit) = ctx.direct_result(110, Reg(3), value) { return exit; }
            break 'c110;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(110, FunctionId(14), (Reg(6), 1), (false, Reg(3)), phera_aot_u0_f15::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(111, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 113 }; }
    if let Err(exit) = ctx.load_const(113, Reg(3), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(114, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 116 }; }
    if ctx.load_int(Reg(3), 1i64) { return CompiledExit::Destructors { ip: 117 }; }
    return ctx.return_at(117, Some(Reg(3)));
}

// PHP: leaf
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F1.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(3, &RESTARTS_U0_F1, fast_u0_f1_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f1::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.binary_int(0, BinaryOp::Multiply, Reg(1), Reg(0), 2i32) { return exit; }
    if let Err(exit) = ctx.binary_int(1, BinaryOp::Add, Reg(1), Reg(1), 1i32) { return exit; }
    return ctx.return_at(2, Some(Reg(1)));
    }
    return ctx.return_at(3, None);
}

pub(crate) static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: leaf (direct form)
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
    { let value = direct::binary(BinaryOp::Multiply, r0?, &Value::Int(2i64))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: middle
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F2.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(8, &RESTARTS_U0_F2, fast_u0_f2_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f2::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b8: {    'b6: {    'b4: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    break 'b6;
    }
    'c3: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(3), value) { return exit; }
            break 'c3;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(3, FunctionId(0), (Reg(2), 1), (true, Reg(3)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_op(4, BinaryOp::Add, (Reg(1), Reg(3)), true) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(5, IncDec::PostIncrement, Reg(4), Reg(2)) { return exit; }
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

pub(crate) static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: middle (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip6 = false;
    { let value = Value::Int(0i64); direct::set(&mut r1, value); }
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    skip6 = true;
    'l3: loop {
    'b6: {
    if skip6 { skip6 = false; break 'b6; }
    if RESTARTS_U0_F1.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>)?; let value = fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r2.as_ref()?))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r3.as_ref()?)?; direct::set(&mut r1, value); }
    direct::clear(&mut r3);
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r2)?; direct::set(&mut r4, value); }
    }
    if direct::holds(BinaryOp::Less, r2.as_ref()?, r0?)? { budget = budget.checked_sub(1)?; continue 'l3; }
    break 'l3; }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Node::__construct
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(1, &RESTARTS_U0_F3, fast_u0_f3_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f3::<G>(ctx, f, this.get(), called, depth, l0.get());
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

pub(crate) static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: Node::__construct (direct form)
#[inline]
pub fn fast_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F3.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F3.give_up(); return None; }
    let value = fast_u0_f3_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F3.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f3_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    { let object = this?; let v0 = r0?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    return Some(Value::Null);
    return None;
}

// PHP: Node::depth
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(13, &RESTARTS_U0_F4, fast_u0_f4_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f4::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(13, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b13: {    'b9: {    'b7: {    'b6: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.compare_int_branch(0, BinaryOp::Identical, Reg(0), 0i32) {
        Ok(false) => { break 'b4; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(2), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    return ctx.return_at(2, Some(Reg(2)));
    }
    break 'b4;
    }
    if let Err(exit) = ctx.fetch_this(4, Reg(3)) { return exit; }
    match ctx.init_method_call(5, Reg(3), NameId(1)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.binary_int(6, BinaryOp::Subtract, Reg(4), Reg(0), 1i32) { return exit; }
    }
    if let Err(exit) = ctx.send_value(7, Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(4), phera_aot_u0_f4::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.load_const(10, Reg(5), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.concat(11, Reg(4), Reg(4), Reg(5)) { return exit; }
    return ctx.return_at(12, Some(Reg(4)));
    }
    return ctx.return_at(13, None);
}

pub(crate) static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: Node::depth (direct form)
#[inline]
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut s5_0: Option<Value> = None;
    'b4: {
    if !direct::holds(BinaryOp::Identical, r0?, &Value::Int(0i64))? { break 'b4; }
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = direct::copy(this?); direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0?, &Value::Int(1i64))?; direct::set(&mut r4, value); }
    s5_0 = Some(direct::copy(r4.as_ref()?));
    if RESTARTS_U0_F4.off() { return None; }
    { let receiver = r3.as_ref()?; let g = ctx.direct_method_named(f, NameId(1), receiver, 1, phera_aot_u0_f4::<false>)?; let value = fast_u0_f4::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(s5_0.as_ref()?))?; direct::clear(&mut s5_0); direct::set(&mut r4, value); }
    direct::clear(&mut r3);
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set(&mut r5, value); }
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Node::make
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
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
    match ctx.new_object(0, SymbolId(13)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f3::<G>) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

// PHP: count_down
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(8, &RESTARTS_U0_F6, fast_u0_f6_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f6::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b6: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.compare_int_branch(0, BinaryOp::Identical, Reg(0), 0i32) {
        Ok(false) => { break 'b3; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.return_at(2, Some(Reg(1)));
    }
    if ctx.load_int(Reg(2), 1i64) { return CompiledExit::Destructors { ip: 4 }; }
    if let Err(exit) = ctx.binary_int(4, BinaryOp::Subtract, Reg(5), Reg(0), 1i32) { return exit; }
    'c5: {
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(5)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(5));
            if let Err(exit) = ctx.direct_result(5, Reg(3), value) { return exit; }
            break 'c5;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(5, FunctionId(5), (Reg(5), 1), (false, Reg(3)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(7, Some(Reg(2)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: count_down (direct form)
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
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r5: Option<Value> = None;
    'b3: {
    if !direct::holds(BinaryOp::Identical, r0?, &Value::Int(0i64))? { break 'b3; }
    { let mut value = Value::Int(0i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = Value::Int(1i64); direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0?, &Value::Int(1i64))?; direct::set(&mut r5, value); }
    if RESTARTS_U0_F6.off() { return None; }
    { let g = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(r5.as_ref()?))?; direct::clear(&mut r5); direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: thrower
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F7.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(13, &RESTARTS_U0_F7, fast_u0_f7_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f7::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(13, value); }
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
    match ctx.compare_int_branch(0, BinaryOp::Greater, Reg(0), 2i32) {
        Ok(false) => { break 'b12; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(1, SymbolId(10)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(2, Reg(1), ConstId(5)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(6)) { return exit; }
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

pub(crate) static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: thrower (direct form)
#[inline]
pub fn fast_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F7.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F7.give_up(); return None; }
    let value = fast_u0_f7_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F7.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f7_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    'b12: {
    if !direct::holds(BinaryOp::Greater, r0?, &Value::Int(2i64))? { break 'b12; }
    return None;
    }
    { let mut value = direct::copy(r0?); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: catcher
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b46: {    'b45: {    'b38: {    'b37: {    'b36: {    'b29: {    'b28: {    'b27: {    'b26: {    'b25: {    'b22: {    'b21: {    'b20: {    'b16: {    'b15: {    'b14: {    'b11: {    'b8: {    'b7: {    'b6: {    'b5: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        11 => break 'b11,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        20 => break 'b20,
        21 => break 'b21,
        22 => break 'b22,
        25 => break 'b25,
        26 => break 'b26,
        27 => break 'b27,
        28 => break 'b28,
        29 => break 'b29,
        36 => break 'b36,
        37 => break 'b37,
        38 => break 'b38,
        45 => break 'b45,
        46 => break 'b46,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(4), ConstId(7)) { return exit; }
    'c1: {
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 1, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(1, Reg(5), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(6), (Reg(0), 1), (true, Reg(5)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.concat(2, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.move_reg(3, Reg(5), Reg(4)) { return exit; }
    return ctx.interpret_at(4);
    }
    match ctx.finally_call(5, Reg(2), Target(29), FinallyEntry::Return) {
        Ok(6) => {}
        Ok(29) => { break 'b29; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(6);
    }
    break 'b38;
    }
    if let Err(exit) = ctx.instance_of(8, Reg(6), Reg(3), SymbolId(10)) { return exit; }
    match ctx.is_truthy(9, Reg(6)) {
        Ok(true) => { break 'b11; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b28;
    }
    if let Err(exit) = ctx.assign_take(11, Reg(1), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(12, Reg(7), ConstId(8)) { return exit; }
    match ctx.call_method_at(13, MethodSiteId(0), Reg(8)) {
        Ok(14) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(14, Reg(1), NameId(10)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(15, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.concat(16, Reg(7), Reg(7), Reg(8)) { return exit; }
    if let Err(exit) = ctx.load_const(17, Reg(8), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.concat(18, Reg(7), Reg(7), Reg(8)) { return exit; }
    match ctx.call_method_at(19, MethodSiteId(1), Reg(8)) {
        Ok(20) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(20, Reg(1), NameId(2)) {
        Ok(21) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(21, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.concat(22, Reg(7), Reg(7), Reg(8)) { return exit; }
    if let Err(exit) = ctx.move_reg(23, Reg(8), Reg(7)) { return exit; }
    return ctx.interpret_at(24);
    }
    match ctx.finally_call(25, Reg(2), Target(29), FinallyEntry::Return) {
        Ok(26) => {}
        Ok(29) => { break 'b29; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(26);
    }
    break 'b38;
    }
    return ctx.interpret_at(28);
    }
    if let Err(exit) = ctx.load_const(29, Reg(9), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.load_const(30, Reg(10), ConstId(10)) { return exit; }
    if let Err(exit) = ctx.concat(31, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.concat(32, Reg(9), Reg(9), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(33, Reg(10), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.concat(34, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.echo(35, Reg(9)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(36, phera_bytecode::RegisterSet { first: Reg(9), others: 1 }) { return exit; }
    }
    match ctx.finally_return(37, Reg(2)) {
        Ok(38) => {}
        Ok(6) => { if let Some(exit) = ctx.check_yield(6) { return exit; } state = 6; continue 'dispatch; }
        Ok(26) => { if let Some(exit) = ctx.check_yield(26) { return exit; } state = 26; continue 'dispatch; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(38, Reg(9), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.load_const(39, Reg(10), ConstId(10)) { return exit; }
    if let Err(exit) = ctx.concat(40, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.concat(41, Reg(9), Reg(9), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(42, Reg(10), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.concat(43, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.echo(44, Reg(9)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(45, phera_bytecode::RegisterSet { first: Reg(9), others: 1 }) { return exit; }
    }
    return ctx.interpret_at(46);
    }
}

// PHP: trace_inner
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b22: {    'b19: {    'b18: {    'b15: {    'b8: {    'b3: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        8 => break 'b8,
        15 => break 'b15,
        18 => break 'b18,
        19 => break 'b19,
        22 => break 'b22,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(0), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(1, SymbolId(14), (Reg(9), 0), Reg(2), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(2, IterId(3), Reg(2)) { return exit; }
    }
    match ctx.iter_next(3, IterId(3), Reg(1), Target(19)) {
        Ok(4) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(4, Reg(4), ConstId(12)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(5, Reg(5), (Reg(1), Reg(4)), PathId(0), FetchMode::Quiet) { return exit; }
    match ctx.is_null(6, Reg(5)) {
        Ok(false) => { break 'b8; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(7, Reg(5), ConstId(13)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(8, Reg(6), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.concat(9, Reg(5), Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.load_const(10, Reg(6), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(11, Reg(7), (Reg(1), Reg(6)), PathId(1), FetchMode::Quiet) { return exit; }
    match ctx.is_null(12, Reg(7)) {
        Ok(false) => { break 'b15; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(13, Reg(8), ConstId(16)) { return exit; }
    if let Err(exit) = ctx.move_reg(14, Reg(7), Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.concat(15, Reg(5), Reg(5), Reg(7)) { return exit; }
    if let Err(exit) = ctx.append_local(16, Reg(0), Reg(5)) { return exit; }
    if let Err(exit) = ctx.clear_set(17, phera_bytecode::RegisterSet { first: Reg(4), others: 7 }) { return exit; }
    }
    if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(19, IterId(3)) { return exit; }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 21 }; }
    return ctx.return_at(21, Some(Reg(0)));
    }
    return ctx.return_at(22, None);
    }
}

// PHP: trace_outer
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(1), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(8), (Reg(3), 0), (false, Reg(2)), phera_aot_u0_f9::<G>) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(15), (Reg(1), 2), Reg(0), CallResult::Used) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
}

// PHP: uses_args
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b11: {    'b9: {    'b6: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        6 => break 'b6,
        9 => break 'b9,
        11 => break 'b11,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(3, Reg(1), ConstId(18)) { return exit; }
    if let Err(exit) = ctx.move_reg(4, Reg(2), Reg(1)) { return exit; }
    return ctx.interpret_at(5);
    }
    if let Err(exit) = ctx.move_reg(6, Reg(3), Reg(1)) { return exit; }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.call_native_direct(8, SymbolId(15), (Reg(2), 2), Reg(1), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.concat(9, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(10, Some(Reg(0)));
    }
    return ctx.return_at(11, None);
}

// PHP: uses_scope
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b17: {    'b16: {    'b15: {    'b13: {    'b12: {    'b9: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        9 => break 'b9,
        12 => break 'b12,
        13 => break 'b13,
        15 => break 'b15,
        16 => break 'b16,
        17 => break 'b17,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_call(0, SymbolId(17)) {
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
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 4 }; }
    if let Err(exit) = ctx.load_const(4, Reg(2), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.assign_reg(5, Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(3), ConstId(20)) { return exit; }
    if let Err(exit) = ctx.move_reg(7, Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.assign_path(8, PathId(0), Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.load_const(10, Reg(5), ConstId(18)) { return exit; }
    match ctx.init_call(11, SymbolId(18)) {
        Ok(12) => {}
        Ok(13) => { break 'b13; }
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(12, ConstId(21)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(13, ConstId(19)) { return exit; }
    if let Err(exit) = ctx.call_prepared(14, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(15, SymbolId(15), (Reg(5), 2), Reg(3), CallResult::Used) { return exit; }
    }
    return ctx.return_at(16, Some(Reg(3)));
    }
    return ctx.return_at(17, None);
}

// PHP: closures
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b18: {    'b15: {    'b14: {    'b13: {    'b12: {    'b11: {    'b8: {    'b5: {    'b4: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        8 => break 'b8,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        15 => break 'b15,
        18 => break 'b18,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_reg(1, Reg(1), Reg(4)) { return exit; }
    return ctx.interpret_at(2);
    }
    return ctx.interpret_at(3);
    }
    return ctx.interpret_at(4);
    }
    if let Err(exit) = ctx.assign_take(5, Reg(2), Reg(4)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(5), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.iter_start(7, IterId(6), Reg(5)) { return exit; }
    }
    match ctx.iter_next(8, IterId(6), Reg(3), Target(15)) {
        Ok(9) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(9, Reg(7), Reg(2)) { return exit; }
    match ctx.init_dynamic_call(10, Reg(7)) {
        Ok(11) => {}
        Ok(12) => { break 'b12; }
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(11, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(12, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(13, phera_bytecode::RegisterSet { first: Reg(7), others: 1 }) { return exit; }
    }
    if let Some(exit) = ctx.check_yield(8) { return exit; } state = 8; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(15, IterId(6)) { return exit; }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 17 }; }
    return ctx.return_at(17, Some(Reg(1)));
    }
    return ctx.return_at(18, None);
    }
}

// PHP: {closure:closures():79}
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.binary_op(0, BinaryOp::Add, Reg(3), Reg(0), Reg(2)) { return exit; }
    if let Err(exit) = ctx.assign_op(1, BinaryOp::Add, (Reg(1), Reg(3)), true) { return exit; }
    return ctx.return_at(2, None);
}

// PHP: loop_finally
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F15.off() {
        if direct::COMPACT_ENTRIES { return ctx.direct_borrowed_1(23, &RESTARTS_U0_F15, fast_u0_f15_body::<G>); }
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f15::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(23, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b23: {    'b22: {    'b21: {    'b20: {    'b18: {    'b15: {    'b13: {    'b12: {    'b11: {    'b9: {    'b8: {    'b7: {    'b5: {    'b0: {
    match state {
        0 => break 'b0,
        5 => break 'b5,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        15 => break 'b15,
        18 => break 'b18,
        20 => break 'b20,
        21 => break 'b21,
        22 => break 'b22,
        23 => break 'b23,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_reg(1, Reg(1), Reg(3)) { return exit; }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.assign_reg(3, Reg(2), Reg(4)) { return exit; }
    break 'b21;
    }
    match ctx.compare_int_branch(5, BinaryOp::Identical, Reg(2), 3i32) {
        Ok(false) => { break 'b9; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.finally_call(6, Reg(5), Target(15), FinallyEntry::Continue) {
        Ok(7) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b20;
    }
    break 'b9;
    }
    match ctx.compare_int_branch(9, BinaryOp::Identical, Reg(2), 7i32) {
        Ok(false) => { break 'b13; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.finally_call(10, Reg(5), Target(15), FinallyEntry::Break) {
        Ok(11) => {}
        Ok(15) => { break 'b15; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b22;
    }
    break 'b13;
    }
    if let Err(exit) = ctx.assign_op(13, BinaryOp::Add, (Reg(1), Reg(2)), false) { return exit; }
    break 'b18;
    }
    if ctx.load_int(Reg(7), 100i64) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.assign_op(16, BinaryOp::Add, (Reg(1), Reg(7)), false) { return exit; }
    match ctx.finally_return(17, Reg(5)) {
        Ok(18) => {}
        Ok(7) => { if let Some(exit) = ctx.check_yield(7) { return exit; } state = 7; continue 'dispatch; }
        Ok(11) => { if let Some(exit) = ctx.check_yield(11) { return exit; } state = 11; continue 'dispatch; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(7), 100i64) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.assign_op(19, BinaryOp::Add, (Reg(1), Reg(7)), false) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(20, IncDec::PostIncrement, Reg(8), Reg(2)) { return exit; }
    }
    match ctx.compare_branch(21, BinaryOp::Less, Reg(2), Reg(0)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    }
    return ctx.return_at(22, Some(Reg(1)));
    }
    return ctx.return_at(23, None);
    }
}

pub(crate) static RESTARTS_U0_F15: Restarts = Restarts::new();

// PHP: loop_finally (direct form)
#[inline]
pub fn fast_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F15.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F15.give_up(); return None; }
    let value = fast_u0_f15_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F15.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f15_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut budget: u32 = direct::LOOP_BUDGET;
    let mut skip21 = false;
    { let value = Value::Int(0i64); direct::set(&mut r3, value); }
    { let value = direct::copy(r3.as_ref()?); direct::set(&mut r1, value); }
    { let value = Value::Int(0i64); direct::set(&mut r4, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r2, value); }
    skip21 = true;
    'l5: loop {
    'b21: {
    if skip21 { skip21 = false; break 'b21; }
    'b9: {
    if !direct::holds(BinaryOp::Identical, r2.as_ref()?, &Value::Int(3i64))? { break 'b9; }
    return None;
    }
    'b13: {
    if !direct::holds(BinaryOp::Identical, r2.as_ref()?, &Value::Int(7i64))? { break 'b13; }
    return None;
    }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    'b18: {
    break 'b18;
    }
    { let value = Value::Int(100i64); direct::set(&mut r7, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r7.as_ref()?)?; direct::set(&mut r1, value); }
    { let value = direct::inc_dec(IncDec::PostIncrement, &mut r2)?; direct::set(&mut r8, value); }
    }
    if direct::holds(BinaryOp::Less, r2.as_ref()?, r0?)? { budget = budget.checked_sub(1)?; continue 'l5; }
    break 'l5; }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>, &RESTARTS_U0_F1).leaf()),
    (2, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>, &RESTARTS_U0_F2)),
    (3, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>, &RESTARTS_U0_F3).leaf()),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>, &RESTARTS_U0_F4)),
    (5, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>)),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6)),
    (7, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>, &RESTARTS_U0_F7).leaf()),
    (8, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>)),
    (9, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>)),
    (10, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>)),
    (11, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>)),
    (12, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>)),
    (13, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>)),
    (14, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>)),
    (15, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>, &RESTARTS_U0_F15)),
];
