//! Generated native AOT unit `parity_calls.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, BuiltinUnary, CallResult, ClassBinding, ConstId, FetchMode, FinallyEntry, FunctionId, IncDec, IterId, MethodSiteId, NameId, PathId, Reg, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, Iter, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b124: {    'b121: {    'b120: {    'b118: {    'b117: {    'b115: {    'b113: {    'b110: {    'b109: {    'b108: {    'b106: {    'b103: {    'b102: {    'b101: {    'b100: {    'b98: {    'b95: {    'b92: {    'b89: {    'b87: {    'b84: {    'b81: {    'b80: {    'b77: {    'b74: {    'b71: {    'b61: {    'b58: {    'b57: {    'b51: {    'b50: {    'b48: {    'b45: {    'b44: {    'b42: {    'b39: {    'b38: {    'b35: {    'b32: {    'b31: {    'b28: {    'b25: {    'b24: {    'b21: {    'b18: {    'b17: {    'b15: {    'b14: {    'b13: {    'b11: {    'b10: {    'b9: {    'b7: {    'b4: {    'b3: {    'b1: {    'b0: {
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
        71 => break 'b71,
        74 => break 'b74,
        77 => break 'b77,
        80 => break 'b80,
        81 => break 'b81,
        84 => break 'b84,
        87 => break 'b87,
        89 => break 'b89,
        92 => break 'b92,
        95 => break 'b95,
        98 => break 'b98,
        100 => break 'b100,
        101 => break 'b101,
        102 => break 'b102,
        103 => break 'b103,
        106 => break 'b106,
        108 => break 'b108,
        109 => break 'b109,
        110 => break 'b110,
        113 => break 'b113,
        115 => break 'b115,
        117 => break 'b117,
        118 => break 'b118,
        120 => break 'b120,
        121 => break 'b121,
        124 => break 'b124,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    if ctx.load_int(Reg(7), 100i64) { return CompiledExit::Destructors { ip: 2 }; }
    if let Err(exit) = ctx.call_direct_compiled(2, FunctionId(1), (Reg(7), 1), (false, Reg(1)), phera_aot_u0_f2::<G>) { return exit; }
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
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f4::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f4::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(a0));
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
    if ctx.load_int(Reg(7), 150i64) { return CompiledExit::Destructors { ip: 23 }; }
    'c23: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(7));
            if let Err(exit) = ctx.direct_result(23, Reg(1), value) { return exit; }
            break 'c23;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(23, FunctionId(5), (Reg(7), 1), (false, Reg(1)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(24, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 26 }; }
    if let Err(exit) = ctx.load_const(26, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(27, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 29 }; }
    if ctx.load_int(Reg(7), 1i64) { return CompiledExit::Destructors { ip: 30 }; }
    if let Err(exit) = ctx.call_direct_compiled(30, FunctionId(7), (Reg(7), 1), (false, Reg(1)), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(31, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 33 }; }
    if let Err(exit) = ctx.load_const(33, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(34, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 36 }; }
    if ctx.load_int(Reg(7), 5i64) { return CompiledExit::Destructors { ip: 37 }; }
    if let Err(exit) = ctx.call_direct_compiled(37, FunctionId(7), (Reg(7), 1), (false, Reg(1)), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(38, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 40 }; }
    if let Err(exit) = ctx.load_const(40, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(41, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 43 }; }
    'c43: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(9), 0, phera_aot_u0_f10::<false>) else { break 'direct None };
            fast_u0_f10::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(43, Reg(1), value) { return exit; }
            break 'c43;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(43, FunctionId(9), (Reg(7), 0), (false, Reg(1)), phera_aot_u0_f10::<G>) { return exit; }
    }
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
    if let Err(exit) = ctx.new_array(62, Reg(1), 0) { return exit; }
    if let Err(exit) = ctx.load_const(63, Reg(2), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.load_const(64, Reg(3), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.array_set(65, Reg(1), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(66, Reg(2), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.load_const(67, Reg(3), ConstId(5)) { return exit; }
    if let Err(exit) = ctx.array_set(68, Reg(1), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.move_reg(69, Reg(7), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_direct_compiled(70, FunctionId(11), (Reg(7), 1), (false, Reg(1)), phera_aot_u0_f12::<G>) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(71, &[Reg(2), Reg(3)]) { return exit; }
    if let Err(exit) = ctx.echo(73, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 75 }; }
    if let Err(exit) = ctx.load_const(75, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(76, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 78 }; }
    if ctx.load_int(Reg(7), 10i64) { return CompiledExit::Destructors { ip: 79 }; }
    if let Err(exit) = ctx.call_direct_compiled(79, FunctionId(12), (Reg(7), 1), (false, Reg(1)), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(80, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 82 }; }
    if let Err(exit) = ctx.load_const(82, Reg(1), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(83, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 85 }; }
    if ctx.load_int(Reg(7), 9i64) { return CompiledExit::Destructors { ip: 86 }; }
    'c86: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 1, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(7)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(7));
            if let Err(exit) = ctx.direct_result(86, Reg(2), value) { return exit; }
            break 'c86;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(86, FunctionId(6), (Reg(7), 1), (false, Reg(2)), phera_aot_u0_f7::<G>) { return exit; }
    }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 88 }; }
    break 'b118;
    }
    if let Err(exit) = ctx.instance_of(89, Reg(2), Reg(1), SymbolId(10)) { return exit; }
    match ctx.is_truthy(90, Reg(2)) {
        Ok(true) => { break 'b92; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b117;
    }
    if let Err(exit) = ctx.assign_take(92, Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.builtin_unary(93, BuiltinUnary::GetClass, Reg(4), Reg(0)) { return exit; }
    if let Err(exit) = ctx.echo(94, Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 96 }; }
    if let Err(exit) = ctx.load_const(96, Reg(4), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.echo(97, Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 99 }; }
    match ctx.call_method_at(99, MethodSiteId(1), Reg(4)) {
        Ok(100) => {}
        Ok(102) => { break 'b102; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(100, Reg(0), NameId(2)) {
        Ok(101) => {}
        Ok(102) => { break 'b102; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(101, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.echo(102, Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 104 }; }
    if let Err(exit) = ctx.load_const(104, Reg(4), ConstId(7)) { return exit; }
    if let Err(exit) = ctx.echo(105, Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 107 }; }
    match ctx.call_method_at(107, MethodSiteId(2), Reg(4)) {
        Ok(108) => {}
        Ok(110) => { break 'b110; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(108, Reg(0), NameId(3)) {
        Ok(109) => {}
        Ok(110) => { break 'b110; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(109, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.builtin_unary(110, BuiltinUnary::Count, Reg(5), Reg(4)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 112 }; }
    if let Err(exit) = ctx.echo(112, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(113, Reg(4), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(114, Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 116 }; }
    break 'b118;
    }
    return ctx.interpret_at(117);
    }
    if ctx.load_int(Reg(7), 10i64) { return CompiledExit::Destructors { ip: 119 }; }
    if let Err(exit) = ctx.call_direct_compiled(119, FunctionId(14), (Reg(7), 1), (false, Reg(4)), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(120, Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 122 }; }
    if let Err(exit) = ctx.load_const(122, Reg(4), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(123, Reg(4)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 125 }; }
    if ctx.load_int(Reg(4), 1i64) { return CompiledExit::Destructors { ip: 126 }; }
    return ctx.return_at(126, Some(Reg(4)));
}

// PHP: leaf
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f1::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(3, value); }
    }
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

static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: leaf (direct form)
pub fn fast_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F1.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F1.give_up(); return None; }
    let value = fast_u0_f1_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F1.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f1_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    { let value = direct::binary(BinaryOp::Multiply, r0.as_ref()?, &Value::Int(2i64))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: middle
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b10: {    'b8: {    'b6: {    'b5: {    'b0: {
    match state {
        0 => break 'b0,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_reg(1, Reg(1), Reg(3)) { return exit; }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.assign_reg(3, Reg(2), Reg(4)) { return exit; }
    break 'b8;
    }
    'c5: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(5, Reg(5), value) { return exit; }
            break 'c5;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(5, FunctionId(0), (Reg(2), 1), (true, Reg(5)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.assign_op(6, BinaryOp::Add, (Reg(1), Reg(5)), true) { return exit; }
    if let Err(exit) = ctx.inc_dec_local(7, IncDec::PostIncrement, Reg(7), Reg(2)) { return exit; }
    }
    match ctx.compare_branch(8, BinaryOp::Less, Reg(2), Reg(0)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(9, Some(Reg(1)));
    }
    return ctx.return_at(10, None);
    }
}

// PHP: Node::__construct
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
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

// PHP: Node::depth
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f4::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(13, value); }
    }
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
    if let Err(exit) = ctx.load_const(10, Reg(5), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.concat(11, Reg(4), Reg(4), Reg(5)) { return exit; }
    return ctx.return_at(12, Some(Reg(4)));
    }
    return ctx.return_at(13, None);
}

static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: Node::depth (direct form)
pub fn fast_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F4.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F4.give_up(); return None; }
    let value = fast_u0_f4_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F4.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f4_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    'b4: {
    if !direct::holds(BinaryOp::Identical, r0.as_ref()?, &Value::Int(0i64))? { break 'b4; }
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = direct::copy(this?); direct::set(&mut r3, value); }
    return None;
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
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f6::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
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
    if let Err(exit) = ctx.binary_int(4, BinaryOp::Subtract, Reg(6), Reg(0), 1i32) { return exit; }
    'c5: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(6)) else { break 'direct None };
            fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(6));
            if let Err(exit) = ctx.direct_result(5, Reg(3), value) { return exit; }
            break 'c5;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(5, FunctionId(5), (Reg(6), 1), (false, Reg(3)), phera_aot_u0_f6::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(7, Some(Reg(2)));
    }
    return ctx.return_at(8, None);
}

static RESTARTS_U0_F6: Restarts = Restarts::new();

// PHP: count_down (direct form)
pub fn fast_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F6.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F6.give_up(); return None; }
    let value = fast_u0_f6_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F6.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f6_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r6: Option<Value> = None;
    'b3: {
    if !direct::holds(BinaryOp::Identical, r0.as_ref()?, &Value::Int(0i64))? { break 'b3; }
    { let mut value = Value::Int(0i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = Value::Int(1i64); direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r6, value); }
    { let g = ctx.direct_function(f, FunctionId(5), 1, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, None, DirectClass::NONE, depth + 1, Some(direct::take(&mut r6)?))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: thrower
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f7::<G>(ctx, f, this.as_ref(), called, depth, ctx.direct_copy(Reg(0)));
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(14, value); }
    }
    'b14: {    'b13: {    'b10: {    'b9: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        9 => break 'b9,
        10 => break 'b10,
        13 => break 'b13,
        14 => break 'b14,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.compare_int_branch(0, BinaryOp::Greater, Reg(0), 2i32) {
        Ok(false) => { break 'b13; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(1, SymbolId(10)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(2, Reg(1), ConstId(8)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(9)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.move_reg(5, Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.send_value(7, Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_prepared(8, Reg(1)) { return exit; }
    }
    return ctx.interpret_at(9);
    }
    if let Err(exit) = ctx.clear_regs(10, &[Reg(1), Reg(2)]) { return exit; }
    break 'b13;
    }
    return ctx.return_at(13, Some(Reg(0)));
    }
    return ctx.return_at(14, None);
}

static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: thrower (direct form)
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
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    'b13: {
    if !direct::holds(BinaryOp::Greater, r0.as_ref()?, &Value::Int(2i64))? { break 'b13; }
    return None;
    }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: catcher
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b41: {    'b38: {    'b31: {    'b30: {    'b29: {    'b28: {    'b27: {    'b26: {    'b25: {    'b22: {    'b21: {    'b20: {    'b16: {    'b15: {    'b14: {    'b11: {    'b8: {    'b7: {    'b6: {    'b5: {    'b2: {    'b0: {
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
        30 => break 'b30,
        31 => break 'b31,
        38 => break 'b38,
        41 => break 'b41,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(4), ConstId(10)) { return exit; }
    'c1: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(6), 1, phera_aot_u0_f7::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            fast_u0_f7::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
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
    match ctx.finally_call(5, Reg(2), Target(31), FinallyEntry::Return) {
        Ok(6) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(6);
    }
    break 'b29;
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
    if let Err(exit) = ctx.load_const(12, Reg(7), ConstId(11)) { return exit; }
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
    if let Err(exit) = ctx.load_const(17, Reg(8), ConstId(12)) { return exit; }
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
    match ctx.finally_call(25, Reg(2), Target(31), FinallyEntry::Return) {
        Ok(26) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.interpret_at(26);
    }
    break 'b29;
    }
    return ctx.interpret_at(28);
    }
    match ctx.finally_call(29, Reg(2), Target(31), FinallyEntry::Fallthrough) {
        Ok(30) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b41;
    }
    if let Err(exit) = ctx.load_const(31, Reg(9), ConstId(8)) { return exit; }
    if let Err(exit) = ctx.load_const(32, Reg(10), ConstId(13)) { return exit; }
    if let Err(exit) = ctx.concat(33, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.concat(34, Reg(9), Reg(9), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(35, Reg(10), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.concat(36, Reg(9), Reg(9), Reg(10)) { return exit; }
    if let Err(exit) = ctx.echo(37, Reg(9)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(38, &[Reg(9), Reg(10)]) { return exit; }
    match ctx.finally_return(40, Reg(2)) {
        Ok(41) => {}
        Ok(6) => { if let Some(exit) = ctx.check_yield(6) { return exit; } state = 6; continue 'dispatch; }
        Ok(26) => { if let Some(exit) = ctx.check_yield(26) { return exit; } state = 26; continue 'dispatch; }
        Ok(30) => { if let Some(exit) = ctx.check_yield(30) { return exit; } state = 30; continue 'dispatch; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    return ctx.return_at(41, None);
    }
}

// PHP: trace_inner
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f9::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(28, value); }
    }
    let mut state = resume;
    'dispatch: loop {
    'b28: {    'b25: {    'b18: {    'b16: {    'b10: {    'b8: {    'b3: {    'b2: {    'b0: {
    match state {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        8 => break 'b8,
        10 => break 'b10,
        16 => break 'b16,
        18 => break 'b18,
        25 => break 'b25,
        28 => break 'b28,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(0), ConstId(14)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(1, SymbolId(14), (Reg(11), 0), Reg(3), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.iter_start(2, IterId(4), Reg(3)) { return exit; }
    }
    match ctx.iter_next(3, IterId(4), Reg(1), Target(25)) {
        Ok(4) => {}
        Ok(25) => { break 'b25; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(4, Reg(5), ConstId(15)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(5, Reg(6), (Reg(1), Reg(5)), PathId(0), FetchMode::Quiet) { return exit; }
    match ctx.is_null(6, Reg(6)) {
        Ok(true) => { break 'b8; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b10;
    }
    if let Err(exit) = ctx.load_const(8, Reg(7), ConstId(16)) { return exit; }
    if let Err(exit) = ctx.move_reg(9, Reg(6), Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(10, Reg(7), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.concat(11, Reg(6), Reg(6), Reg(7)) { return exit; }
    if let Err(exit) = ctx.load_const(12, Reg(7), ConstId(18)) { return exit; }
    if let Err(exit) = ctx.fetch_index_at(13, Reg(8), (Reg(1), Reg(7)), PathId(1), FetchMode::Quiet) { return exit; }
    match ctx.is_null(14, Reg(8)) {
        Ok(true) => { break 'b16; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b18;
    }
    if let Err(exit) = ctx.load_const(16, Reg(9), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.move_reg(17, Reg(8), Reg(9)) { return exit; }
    }
    if let Err(exit) = ctx.concat(18, Reg(6), Reg(6), Reg(8)) { return exit; }
    if let Err(exit) = ctx.append_local(19, Reg(0), Reg(6)) { return exit; }
    if let Err(exit) = ctx.clear_regs(20, &[Reg(5), Reg(6), Reg(7), Reg(8)]) { return exit; }
    if let Some(exit) = ctx.check_yield(3) { return exit; } state = 3; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(25, IterId(4)) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 27 }; }
    return ctx.return_at(27, Some(Reg(0)));
    }
    return ctx.return_at(28, None);
    }
}

static RESTARTS_U0_F9: Restarts = Restarts::new();

// PHP: trace_inner (direct form)
pub fn fast_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F9.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F9.give_up(); return None; }
    let value = fast_u0_f9_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F9.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f9_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r6: Option<Value> = None;
    let mut r7: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut r9: Option<Value> = None;
    let mut it4 = Iter::new();
    { let value = ctx.direct_const(f, ConstId(14))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_native(f, SymbolId(14), &[])?; direct::set(&mut r3, value); }
    direct::iter_start(&mut it4, r3.as_ref()?)?;
    'b25: {
    if !direct::iter_next(&mut it4, &mut r1)? { break 'b25; }
    { let value = ctx.direct_const(f, ConstId(15))?; direct::set(&mut r5, value); }
    { let value = direct::index(r1.as_ref()?, r5.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r6, value); }
    'b10: {
    'b8: {
    if direct::is_null(r6.as_ref()?) { break 'b8; }
    break 'b10;
    }
    { let value = ctx.direct_const(f, ConstId(16))?; direct::set(&mut r7, value); }
    { let value = direct::copy(r7.as_ref()?); direct::set(&mut r6, value); }
    }
    { let value = ctx.direct_const(f, ConstId(17))?; direct::set(&mut r7, value); }
    { let value = direct::binary(BinaryOp::Concat, r6.as_ref()?, r7.as_ref()?)?; direct::set(&mut r6, value); }
    { let value = ctx.direct_const(f, ConstId(18))?; direct::set(&mut r7, value); }
    { let value = direct::index(r1.as_ref()?, r7.as_ref()?, FetchMode::Quiet)?; direct::set(&mut r8, value); }
    'b18: {
    'b16: {
    if direct::is_null(r8.as_ref()?) { break 'b16; }
    break 'b18;
    }
    { let value = ctx.direct_const(f, ConstId(19))?; direct::set(&mut r9, value); }
    { let value = direct::copy(r9.as_ref()?); direct::set(&mut r8, value); }
    }
    { let value = direct::binary(BinaryOp::Concat, r6.as_ref()?, r8.as_ref()?)?; direct::set(&mut r6, value); }
    return None;
    }
    direct::iter_end(&mut it4);
    direct::clear(&mut r3);
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: trace_outer
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let this = ctx.direct_this();
        let called = ctx.direct_called();
        let value = fast_u0_f10::<G>(ctx, f, this.as_ref(), called, depth);
        if let Some(this) = this { direct::discard(this); }
        if let Some(value) = value { return ctx.direct_entered(4, value); }
    }
    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(2), ConstId(20)) { return exit; }
    'c1: {
    if !G {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>) else { break 'direct None };
            fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth)
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(1, Reg(3), value) { return exit; }
            break 'c1;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(1, FunctionId(8), (Reg(4), 0), (false, Reg(3)), phera_aot_u0_f9::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.call_native_direct(2, SymbolId(15), (Reg(2), 2), Reg(0), CallResult::Used) { return exit; }
    }
    return ctx.return_at(3, Some(Reg(0)));
    }
    return ctx.return_at(4, None);
}

static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: trace_outer (direct form)
pub fn fast_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F10.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F10.give_up(); return None; }
    let value = fast_u0_f10_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F10.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f10_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(20))?; direct::set(&mut r2, value); }
    { let g = ctx.direct_function(f, FunctionId(8), 0, phera_aot_u0_f9::<false>)?; let value = fast_u0_f9::<G>(ctx, g, None, DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    { let value = ctx.direct_native(f, SymbolId(15), &[r2.take(), r3.take()])?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: uses_args
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b10: {    'b8: {    'b6: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        6 => break 'b6,
        8 => break 'b8,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(17)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.load_const(3, Reg(1), ConstId(21)) { return exit; }
    if let Err(exit) = ctx.move_reg(4, Reg(3), Reg(1)) { return exit; }
    return ctx.interpret_at(5);
    }
    if let Err(exit) = ctx.move_reg(6, Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(7, SymbolId(15), (Reg(3), 2), Reg(1), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(9, Some(Reg(0)));
    }
    return ctx.return_at(10, None);
}

// PHP: uses_scope
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b16: {    'b15: {    'b14: {    'b12: {    'b11: {    'b8: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        8 => break 'b8,
        11 => break 'b11,
        12 => break 'b12,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.init_call(0, SymbolId(17)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(1, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(2, Reg(2)) { return exit; }
    }
    if ctx.clear_reg(Reg(2)) { return CompiledExit::Destructors { ip: 4 }; }
    if let Err(exit) = ctx.assign_const(4, Reg(1), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.load_const(5, Reg(3), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.move_reg(6, Reg(4), Reg(1)) { return exit; }
    if let Err(exit) = ctx.assign_path(7, PathId(0), Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.load_const(9, Reg(6), ConstId(21)) { return exit; }
    match ctx.init_call(10, SymbolId(18)) {
        Ok(11) => {}
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_const(11, ConstId(2)) { return exit; }
    }
    if let Err(exit) = ctx.send_const(12, ConstId(4)) { return exit; }
    if let Err(exit) = ctx.call_prepared(13, Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(14, SymbolId(15), (Reg(6), 2), Reg(3), CallResult::Used) { return exit; }
    }
    return ctx.return_at(15, Some(Reg(3)));
    }
    return ctx.return_at(16, None);
}

// PHP: closures
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b25: {    'b22: {    'b19: {    'b18: {    'b17: {    'b14: {    'b5: {    'b4: {    'b3: {    'b0: {
    match state {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        14 => break 'b14,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        22 => break 'b22,
        25 => break 'b25,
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
    if let Err(exit) = ctx.assign_take(5, Reg(2), Reg(5)) { return exit; }
    if let Err(exit) = ctx.new_array(6, Reg(6), 3) { return exit; }
    if ctx.load_int(Reg(7), 1i64) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.array_push(8, Reg(6), Reg(7)) { return exit; }
    if ctx.load_int(Reg(7), 2i64) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.array_push(10, Reg(6), Reg(7)) { return exit; }
    if ctx.load_int(Reg(7), 3i64) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.array_push(12, Reg(6), Reg(7)) { return exit; }
    if let Err(exit) = ctx.iter_start(13, IterId(8), Reg(6)) { return exit; }
    }
    match ctx.iter_next(14, IterId(8), Reg(3), Target(22)) {
        Ok(15) => {}
        Ok(22) => { break 'b22; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(15, Reg(9), Reg(2)) { return exit; }
    match ctx.init_dynamic_call(16, Reg(9)) {
        Ok(17) => {}
        Ok(18) => { break 'b18; }
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(17, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(18, Reg(10)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(19, &[Reg(9), Reg(10)]) { return exit; }
    if let Some(exit) = ctx.check_yield(14) { return exit; } state = 14; continue 'dispatch;
    }
    if let Err(exit) = ctx.iter_end(22, IterId(8)) { return exit; }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 24 }; }
    return ctx.return_at(24, Some(Reg(1)));
    }
    return ctx.return_at(25, None);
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
    let mut state = resume;
    'dispatch: loop {
    'b26: {    'b25: {    'b24: {    'b23: {    'b19: {    'b18: {    'b17: {    'b13: {    'b12: {    'b11: {    'b9: {    'b8: {    'b7: {    'b5: {    'b0: {
    match state {
        0 => break 'b0,
        5 => break 'b5,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        26 => break 'b26,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_reg(1, Reg(1), Reg(3)) { return exit; }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.assign_reg(3, Reg(2), Reg(4)) { return exit; }
    break 'b24;
    }
    match ctx.compare_int_branch(5, BinaryOp::Identical, Reg(2), 3i32) {
        Ok(false) => { break 'b9; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.finally_call(6, Reg(5), Target(19), FinallyEntry::Continue) {
        Ok(7) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b23;
    }
    break 'b9;
    }
    match ctx.compare_int_branch(9, BinaryOp::Identical, Reg(2), 7i32) {
        Ok(false) => { break 'b13; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.finally_call(10, Reg(5), Target(19), FinallyEntry::Break) {
        Ok(11) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b25;
    }
    break 'b13;
    }
    if let Err(exit) = ctx.assign_op(13, BinaryOp::Add, (Reg(1), Reg(2)), false) { return exit; }
    if let Err(exit) = ctx.move_reg(14, Reg(8), Reg(1)) { return exit; }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 16 }; }
    break 'b17;
    }
    match ctx.finally_call(17, Reg(5), Target(19), FinallyEntry::Fallthrough) {
        Ok(18) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    break 'b23;
    }
    if ctx.load_int(Reg(7), 100i64) { return CompiledExit::Destructors { ip: 20 }; }
    if let Err(exit) = ctx.assign_op(20, BinaryOp::Add, (Reg(1), Reg(7)), false) { return exit; }
    if let Err(exit) = ctx.move_reg(21, Reg(8), Reg(1)) { return exit; }
    match ctx.finally_return(22, Reg(5)) {
        Ok(23) => {}
        Ok(7) => { if let Some(exit) = ctx.check_yield(7) { return exit; } state = 7; continue 'dispatch; }
        Ok(11) => { if let Some(exit) = ctx.check_yield(11) { return exit; } state = 11; continue 'dispatch; }
        Ok(18) => { if let Some(exit) = ctx.check_yield(18) { return exit; } state = 18; continue 'dispatch; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.inc_dec_local(23, IncDec::PostIncrement, Reg(9), Reg(2)) { return exit; }
    }
    match ctx.compare_branch(24, BinaryOp::Less, Reg(2), Reg(0)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    }
    return ctx.return_at(25, Some(Reg(1)));
    }
    return ctx.return_at(26, None);
    }
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub const ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>)),
    (2, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>)),
    (3, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>)),
    (4, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>)),
    (5, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>)),
    (6, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>)),
    (7, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>)),
    (8, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>)),
    (9, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>)),
    (10, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>)),
    (11, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>)),
    (12, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>)),
    (13, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>)),
    (14, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>)),
    (15, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>)),
];
