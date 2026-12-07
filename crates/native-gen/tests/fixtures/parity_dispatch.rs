//! Generated native AOT unit `parity_dispatch.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, CallResult, ClassBinding, ConstId, FetchMode, FunctionId, MethodSiteId, NameId, PathId, Reg, SymbolId};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, DirectThis, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b268: {    'b266: {    'b263: {    'b260: {    'b259: {    'b258: {    'b256: {    'b254: {    'b252: {    'b250: {    'b247: {    'b245: {    'b242: {    'b239: {    'b238: {    'b237: {    'b236: {    'b235: {    'b234: {    'b233: {    'b231: {    'b228: {    'b227: {    'b225: {    'b224: {    'b223: {    'b221: {    'b220: {    'b218: {    'b215: {    'b214: {    'b213: {    'b212: {    'b211: {    'b210: {    'b209: {    'b207: {    'b204: {    'b203: {    'b201: {    'b200: {    'b199: {    'b197: {    'b196: {    'b194: {    'b191: {    'b190: {    'b188: {    'b187: {    'b186: {    'b184: {    'b183: {    'b181: {    'b178: {    'b177: {    'b176: {    'b174: {    'b171: {    'b170: {    'b169: {    'b167: {    'b164: {    'b163: {    'b162: {    'b161: {    'b159: {    'b156: {    'b155: {    'b154: {    'b153: {    'b151: {    'b148: {    'b147: {    'b144: {    'b141: {    'b140: {    'b137: {    'b134: {    'b133: {    'b130: {    'b127: {    'b126: {    'b123: {    'b120: {    'b119: {    'b116: {    'b113: {    'b112: {    'b109: {    'b106: {    'b105: {    'b102: {    'b99: {    'b98: {    'b95: {    'b92: {    'b91: {    'b88: {    'b87: {    'b84: {    'b83: {    'b80: {    'b79: {    'b76: {    'b75: {    'b72: {    'b69: {    'b68: {    'b65: {    'b64: {    'b61: {    'b60: {    'b57: {    'b56: {    'b53: {    'b52: {    'b49: {    'b48: {    'b45: {    'b42: {    'b41: {    'b38: {    'b35: {    'b34: {    'b31: {    'b28: {    'b27: {    'b24: {    'b21: {    'b20: {    'b17: {    'b14: {    'b13: {    'b10: {    'b7: {    'b6: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        6 => break 'b6,
        7 => break 'b7,
        10 => break 'b10,
        13 => break 'b13,
        14 => break 'b14,
        17 => break 'b17,
        20 => break 'b20,
        21 => break 'b21,
        24 => break 'b24,
        27 => break 'b27,
        28 => break 'b28,
        31 => break 'b31,
        34 => break 'b34,
        35 => break 'b35,
        38 => break 'b38,
        41 => break 'b41,
        42 => break 'b42,
        45 => break 'b45,
        48 => break 'b48,
        49 => break 'b49,
        52 => break 'b52,
        53 => break 'b53,
        56 => break 'b56,
        57 => break 'b57,
        60 => break 'b60,
        61 => break 'b61,
        64 => break 'b64,
        65 => break 'b65,
        68 => break 'b68,
        69 => break 'b69,
        72 => break 'b72,
        75 => break 'b75,
        76 => break 'b76,
        79 => break 'b79,
        80 => break 'b80,
        83 => break 'b83,
        84 => break 'b84,
        87 => break 'b87,
        88 => break 'b88,
        91 => break 'b91,
        92 => break 'b92,
        95 => break 'b95,
        98 => break 'b98,
        99 => break 'b99,
        102 => break 'b102,
        105 => break 'b105,
        106 => break 'b106,
        109 => break 'b109,
        112 => break 'b112,
        113 => break 'b113,
        116 => break 'b116,
        119 => break 'b119,
        120 => break 'b120,
        123 => break 'b123,
        126 => break 'b126,
        127 => break 'b127,
        130 => break 'b130,
        133 => break 'b133,
        134 => break 'b134,
        137 => break 'b137,
        140 => break 'b140,
        141 => break 'b141,
        144 => break 'b144,
        147 => break 'b147,
        148 => break 'b148,
        151 => break 'b151,
        153 => break 'b153,
        154 => break 'b154,
        155 => break 'b155,
        156 => break 'b156,
        159 => break 'b159,
        161 => break 'b161,
        162 => break 'b162,
        163 => break 'b163,
        164 => break 'b164,
        167 => break 'b167,
        169 => break 'b169,
        170 => break 'b170,
        171 => break 'b171,
        174 => break 'b174,
        176 => break 'b176,
        177 => break 'b177,
        178 => break 'b178,
        181 => break 'b181,
        183 => break 'b183,
        184 => break 'b184,
        186 => break 'b186,
        187 => break 'b187,
        188 => break 'b188,
        190 => break 'b190,
        191 => break 'b191,
        194 => break 'b194,
        196 => break 'b196,
        197 => break 'b197,
        199 => break 'b199,
        200 => break 'b200,
        201 => break 'b201,
        203 => break 'b203,
        204 => break 'b204,
        207 => break 'b207,
        209 => break 'b209,
        210 => break 'b210,
        211 => break 'b211,
        212 => break 'b212,
        213 => break 'b213,
        214 => break 'b214,
        215 => break 'b215,
        218 => break 'b218,
        220 => break 'b220,
        221 => break 'b221,
        223 => break 'b223,
        224 => break 'b224,
        225 => break 'b225,
        227 => break 'b227,
        228 => break 'b228,
        231 => break 'b231,
        233 => break 'b233,
        234 => break 'b234,
        235 => break 'b235,
        236 => break 'b236,
        237 => break 'b237,
        238 => break 'b238,
        239 => break 'b239,
        242 => break 'b242,
        245 => break 'b245,
        247 => break 'b247,
        250 => break 'b250,
        252 => break 'b252,
        254 => break 'b254,
        256 => break 'b256,
        258 => break 'b258,
        259 => break 'b259,
        260 => break 'b260,
        263 => break 'b263,
        266 => break 'b266,
        268 => break 'b268,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    return ctx.interpret_at(0);
    }
    return ctx.interpret_at(1);
    }
    return ctx.interpret_at(2);
    }
    return ctx.interpret_at(3);
    }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 5 }; }
    'c5: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(5, Reg(0), value) { return exit; }
            break 'c5;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(5, FunctionId(0), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(6, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.load_const(8, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(9, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 11 }; }
    if ctx.load_int(Reg(2), 1i64) { return CompiledExit::Destructors { ip: 12 }; }
    'c12: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(12, Reg(0), value) { return exit; }
            break 'c12;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(12, FunctionId(0), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(13, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.load_const(15, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(16, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 18 }; }
    if ctx.load_int(Reg(2), -2i64) { return CompiledExit::Destructors { ip: 19 }; }
    'c19: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(19, Reg(0), value) { return exit; }
            break 'c19;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(19, FunctionId(0), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(20, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 22 }; }
    if let Err(exit) = ctx.load_const(22, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(23, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 25 }; }
    if ctx.load_int(Reg(2), 3i64) { return CompiledExit::Destructors { ip: 26 }; }
    'c26: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(26, Reg(0), value) { return exit; }
            break 'c26;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(26, FunctionId(0), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(27, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 29 }; }
    if let Err(exit) = ctx.load_const(29, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(30, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 32 }; }
    if ctx.load_int(Reg(2), 40i64) { return CompiledExit::Destructors { ip: 33 }; }
    'c33: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(33, Reg(0), value) { return exit; }
            break 'c33;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(33, FunctionId(0), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(34, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 36 }; }
    if let Err(exit) = ctx.load_const(36, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(37, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 39 }; }
    if ctx.load_int(Reg(2), 7i64) { return CompiledExit::Destructors { ip: 40 }; }
    'c40: {
    if !G && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(0), 1, phera_aot_u0_f1::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f1::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(40, Reg(0), value) { return exit; }
            break 'c40;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(40, FunctionId(0), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f1::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(41, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 43 }; }
    if let Err(exit) = ctx.load_const(43, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(44, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 46 }; }
    if let Err(exit) = ctx.load_const(46, Reg(2), ConstId(2)) { return exit; }
    'c47: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(47, Reg(0), value) { return exit; }
            break 'c47;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(47, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(48, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 50 }; }
    if let Err(exit) = ctx.load_const(50, Reg(2), ConstId(3)) { return exit; }
    'c51: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(51, Reg(0), value) { return exit; }
            break 'c51;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(51, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(52, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 54 }; }
    if let Err(exit) = ctx.load_const(54, Reg(2), ConstId(4)) { return exit; }
    'c55: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(55, Reg(0), value) { return exit; }
            break 'c55;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(55, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(56, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 58 }; }
    if let Err(exit) = ctx.load_const(58, Reg(2), ConstId(5)) { return exit; }
    'c59: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(59, Reg(0), value) { return exit; }
            break 'c59;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(59, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(60, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 62 }; }
    if let Err(exit) = ctx.load_const(62, Reg(2), ConstId(6)) { return exit; }
    'c63: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(63, Reg(0), value) { return exit; }
            break 'c63;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(63, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(64, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 66 }; }
    if let Err(exit) = ctx.load_const(66, Reg(2), ConstId(7)) { return exit; }
    'c67: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(67, Reg(0), value) { return exit; }
            break 'c67;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(67, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(68, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 70 }; }
    if let Err(exit) = ctx.load_const(70, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(71, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 73 }; }
    if ctx.load_null(Reg(2)) { return CompiledExit::Destructors { ip: 74 }; }
    'c74: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(74, Reg(0), value) { return exit; }
            break 'c74;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(74, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(75, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 77 }; }
    if ctx.load_bool(Reg(2), true) { return CompiledExit::Destructors { ip: 78 }; }
    'c78: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(78, Reg(0), value) { return exit; }
            break 'c78;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(78, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(79, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 81 }; }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 82 }; }
    'c82: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(82, Reg(0), value) { return exit; }
            break 'c82;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(82, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(83, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 85 }; }
    if let Err(exit) = ctx.load_const(85, Reg(2), ConstId(10)) { return exit; }
    'c86: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(86, Reg(0), value) { return exit; }
            break 'c86;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(86, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(87, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 89 }; }
    if let Err(exit) = ctx.load_const(89, Reg(2), ConstId(11)) { return exit; }
    'c90: {
    if !G && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(1), 1, phera_aot_u0_f2::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f2::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(90, Reg(0), value) { return exit; }
            break 'c90;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(90, FunctionId(1), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f2::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(91, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 93 }; }
    if let Err(exit) = ctx.load_const(93, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(94, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 96 }; }
    if let Err(exit) = ctx.load_const(96, Reg(2), ConstId(12)) { return exit; }
    'c97: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(97, Reg(0), value) { return exit; }
            break 'c97;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(97, FunctionId(2), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(98, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 100 }; }
    if let Err(exit) = ctx.load_const(100, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(101, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 103 }; }
    if let Err(exit) = ctx.load_const(103, Reg(2), ConstId(13)) { return exit; }
    'c104: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(104, Reg(0), value) { return exit; }
            break 'c104;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(104, FunctionId(2), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(105, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 107 }; }
    if let Err(exit) = ctx.load_const(107, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(108, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 110 }; }
    if ctx.load_int(Reg(2), 10i64) { return CompiledExit::Destructors { ip: 111 }; }
    'c111: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(111, Reg(0), value) { return exit; }
            break 'c111;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(111, FunctionId(2), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(112, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 114 }; }
    if let Err(exit) = ctx.load_const(114, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(115, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 117 }; }
    if let Err(exit) = ctx.load_const(117, Reg(2), ConstId(14)) { return exit; }
    'c118: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(118, Reg(0), value) { return exit; }
            break 'c118;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(118, FunctionId(2), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(119, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 121 }; }
    if let Err(exit) = ctx.load_const(121, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(122, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 124 }; }
    if let Err(exit) = ctx.load_const(124, Reg(2), ConstId(15)) { return exit; }
    'c125: {
    if !G && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(2), 1, phera_aot_u0_f3::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f3::<G>(ctx, g, None, DirectClass::NONE, depth, Some(a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(125, Reg(0), value) { return exit; }
            break 'c125;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(125, FunctionId(2), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f3::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(126, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 128 }; }
    if let Err(exit) = ctx.load_const(128, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(129, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 131 }; }
    if let Err(exit) = ctx.load_const(131, Reg(2), ConstId(16)) { return exit; }
    'c132: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(132, Reg(0), value) { return exit; }
            break 'c132;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(132, FunctionId(3), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(133, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 135 }; }
    if let Err(exit) = ctx.load_const(135, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(136, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 138 }; }
    if let Err(exit) = ctx.load_const(138, Reg(2), ConstId(17)) { return exit; }
    'c139: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(139, Reg(0), value) { return exit; }
            break 'c139;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(139, FunctionId(3), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(140, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 142 }; }
    if let Err(exit) = ctx.load_const(142, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(143, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 145 }; }
    if let Err(exit) = ctx.load_const(145, Reg(2), ConstId(18)) { return exit; }
    'c146: {
    if !G && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(g) = ctx.direct_function(f, FunctionId(3), 1, phera_aot_u0_f4::<false>) else { break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            fast_u0_f4::<G>(ctx, g, None, DirectClass::NONE, depth, Some(&a0))
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(2));
            if let Err(exit) = ctx.direct_result(146, Reg(0), value) { return exit; }
            break 'c146;
        }
    }
    if let Err(exit) = ctx.call_direct_compiled(146, FunctionId(3), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f4::<G>) { return exit; }
    }
    }
    if let Err(exit) = ctx.echo(147, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 149 }; }
    if let Err(exit) = ctx.load_const(149, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(150, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 152 }; }
    match ctx.new_object(152, SymbolId(5)) {
        Ok(153) => {}
        Ok(154) => { break 'b154; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(153, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.call_direct_compiled(154, FunctionId(23), (Reg(2), 1), (false, Reg(1)), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(155, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 157 }; }
    if let Err(exit) = ctx.load_const(157, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(158, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 160 }; }
    match ctx.init_static_call(160, (SymbolId(6), SymbolId(7)), ClassBinding::Explicit) {
        Ok(161) => {}
        Ok(162) => { break 'b162; }
        Ok(163) => { break 'b163; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(161, Reg(2), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.call_direct_compiled(162, FunctionId(23), (Reg(2), 1), (false, Reg(0)), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(163, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 165 }; }
    if let Err(exit) = ctx.load_const(165, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(166, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 168 }; }
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 168, (0, phera_aot_u0_f9::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f9::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(168, Reg(0), value) { return exit; }
            break 'b170;
        }
    }
    match ctx.init_static_call(168, (SymbolId(5), SymbolId(8)), ClassBinding::Explicit) {
        Ok(169) => {}
        Ok(170) => { break 'b170; }
        Ok(171) => { break 'b171; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(169, Reg(0), phera_aot_u0_f9::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(170, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 172 }; }
    if let Err(exit) = ctx.load_const(172, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(173, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 175 }; }
    if !G && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 175, (0, phera_aot_u0_f9::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f9::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(175, Reg(0), value) { return exit; }
            break 'b177;
        }
    }
    match ctx.init_static_call(175, (SymbolId(6), SymbolId(8)), ClassBinding::Explicit) {
        Ok(176) => {}
        Ok(177) => { break 'b177; }
        Ok(178) => { break 'b178; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(176, Reg(0), phera_aot_u0_f9::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(177, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 179 }; }
    if let Err(exit) = ctx.load_const(179, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(180, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 182 }; }
    match ctx.new_object(182, SymbolId(5)) {
        Ok(183) => {}
        Ok(184) => { break 'b184; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(183, Reg(0)) { return exit; }
    }
    if ctx.load_int(Reg(1), 1i64) { return CompiledExit::Destructors { ip: 185 }; }
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f14::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f14::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(0));
            if let Err(exit) = ctx.direct_result(185, Reg(1), value) { return exit; }
            break 'b190;
        }
    }
    match ctx.call_method_known(185, MethodSiteId(0), Reg(1), phera_aot_u0_f14::<G>) {
        Ok(186) => {}
        Ok(190) => { break 'b190; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(186, Reg(0), NameId(0)) {
        Ok(187) => {}
        Ok(188) => { break 'b188; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(187, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 189 }; }
    if let Err(exit) = ctx.call_prepared_known(189, Reg(1), phera_aot_u0_f14::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(190, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 192 }; }
    if let Err(exit) = ctx.load_const(192, Reg(0), ConstId(19)) { return exit; }
    if let Err(exit) = ctx.echo(193, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 195 }; }
    match ctx.new_object(195, SymbolId(6)) {
        Ok(196) => {}
        Ok(197) => { break 'b197; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(196, Reg(0)) { return exit; }
    }
    if ctx.load_int(Reg(1), 5i64) { return CompiledExit::Destructors { ip: 198 }; }
    if !G && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 1, phera_aot_u0_f14::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f14::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(0));
            if let Err(exit) = ctx.direct_result(198, Reg(1), value) { return exit; }
            break 'b203;
        }
    }
    match ctx.call_method_known(198, MethodSiteId(1), Reg(1), phera_aot_u0_f14::<G>) {
        Ok(199) => {}
        Ok(203) => { break 'b203; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(199, Reg(0), NameId(0)) {
        Ok(200) => {}
        Ok(201) => { break 'b201; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(200, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 202 }; }
    if let Err(exit) = ctx.call_prepared_known(202, Reg(1), phera_aot_u0_f14::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(203, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 205 }; }
    if let Err(exit) = ctx.load_const(205, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(206, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 208 }; }
    match ctx.new_object(208, SymbolId(6)) {
        Ok(209) => {}
        Ok(210) => { break 'b210; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(209, Reg(0)) { return exit; }
    }
    match ctx.call_method_known(210, MethodSiteId(2), Reg(1), phera_aot_u0_f15::<G>) {
        Ok(211) => {}
        Ok(214) => { break 'b214; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(211, Reg(0), NameId(1)) {
        Ok(212) => {}
        Ok(213) => { break 'b213; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 213 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(213, Reg(1), phera_aot_u0_f15::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(214, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 216 }; }
    if let Err(exit) = ctx.load_const(216, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(217, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 219 }; }
    match ctx.new_object(219, SymbolId(6)) {
        Ok(220) => {}
        Ok(221) => { break 'b221; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(220, Reg(0)) { return exit; }
    }
    if ctx.load_int(Reg(1), 100i64) { return CompiledExit::Destructors { ip: 222 }; }
    if !G && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 1, phera_aot_u0_f17::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(1)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f17::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(0));
            if let Err(exit) = ctx.direct_result(222, Reg(1), value) { return exit; }
            break 'b227;
        }
    }
    match ctx.call_method_known(222, MethodSiteId(3), Reg(1), phera_aot_u0_f17::<G>) {
        Ok(223) => {}
        Ok(227) => { break 'b227; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(223, Reg(0), NameId(2)) {
        Ok(224) => {}
        Ok(225) => { break 'b225; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(224, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 226 }; }
    if let Err(exit) = ctx.call_prepared_known(226, Reg(1), phera_aot_u0_f17::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(227, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 229 }; }
    if let Err(exit) = ctx.load_const(229, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(230, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 232 }; }
    match ctx.new_object(232, SymbolId(9)) {
        Ok(233) => {}
        Ok(234) => { break 'b234; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(233, Reg(0)) { return exit; }
    }
    match ctx.call_method_known(234, MethodSiteId(4), Reg(1), phera_aot_u0_f22::<G>) {
        Ok(235) => {}
        Ok(238) => { break 'b238; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(235, Reg(0), NameId(3)) {
        Ok(236) => {}
        Ok(237) => { break 'b237; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 237 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(237, Reg(1), phera_aot_u0_f22::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(238, Reg(1)) { return exit; }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 240 }; }
    if let Err(exit) = ctx.load_const(240, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(241, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 243 }; }
    if let Err(exit) = ctx.load_const(243, Reg(0), ConstId(11)) { return exit; }
    if let Err(exit) = ctx.echo(244, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(245, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(246, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 248 }; }
    if ctx.load_bool(Reg(0), true) { return CompiledExit::Destructors { ip: 249 }; }
    if let Err(exit) = ctx.echo(249, Reg(0)) { return exit; }
    }
    if ctx.load_bool(Reg(0), false) { return CompiledExit::Destructors { ip: 251 }; }
    if let Err(exit) = ctx.echo(251, Reg(0)) { return exit; }
    }
    if ctx.load_null(Reg(0)) { return CompiledExit::Destructors { ip: 253 }; }
    if let Err(exit) = ctx.echo(253, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(254, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(255, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 257 }; }
    match ctx.new_object(257, SymbolId(10)) {
        Ok(258) => {}
        Ok(259) => { break 'b259; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(258, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.echo(259, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 261 }; }
    if let Err(exit) = ctx.load_const(261, Reg(0), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(262, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 264 }; }
    if ctx.load_int(Reg(0), -42i64) { return CompiledExit::Destructors { ip: 265 }; }
    if let Err(exit) = ctx.echo(265, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(266, Reg(0), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(267, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 269 }; }
    if ctx.load_int(Reg(0), 1i64) { return CompiledExit::Destructors { ip: 270 }; }
    return ctx.return_at(270, Some(Reg(0)));
}

// PHP: op_name
pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F1.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f1::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(22, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b22: {    'b20: {    'b18: {    'b16: {    'b14: {    'b12: {    'b10: {    'b8: {    'b0: {
    match resume {
        0 => break 'b0,
        8 => break 'b8,
        10 => break 'b10,
        12 => break 'b12,
        14 => break 'b14,
        16 => break 'b16,
        18 => break 'b18,
        20 => break 'b20,
        22 => break 'b22,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(1), Reg(0)) { return exit; }
    match ctx.switch_int(Reg(1)) {
        Some(0) => { break 'b8; }
        Some(1) => { break 'b10; }
        Some(-2) => { break 'b12; }
        Some(3) => { break 'b14; }
        Some(40) => { break 'b18; }
        Some(_) => { break 'b20; }
        _ => {}
    }
    match ctx.compare_int_branch(1, BinaryOp::Equal, Reg(1), 0i32) {
        Ok(true) => { break 'b8; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.compare_int_branch(2, BinaryOp::Equal, Reg(1), 1i32) {
        Ok(true) => { break 'b10; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.compare_int_branch(3, BinaryOp::Equal, Reg(1), -2i32) {
        Ok(true) => { break 'b12; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.compare_int_branch(4, BinaryOp::Equal, Reg(1), 3i32) {
        Ok(true) => { break 'b14; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.compare_int_branch(5, BinaryOp::Equal, Reg(1), 1i32) {
        Ok(true) => { break 'b16; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    match ctx.compare_int_branch(6, BinaryOp::Equal, Reg(1), 40i32) {
        Ok(true) => { break 'b18; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b20;
    }
    if let Err(exit) = ctx.load_const(8, Reg(2), ConstId(21)) { return exit; }
    return ctx.return_at(9, Some(Reg(2)));
    }
    if let Err(exit) = ctx.load_const(10, Reg(3), ConstId(22)) { return exit; }
    return ctx.return_at(11, Some(Reg(3)));
    }
    if let Err(exit) = ctx.load_const(12, Reg(4), ConstId(23)) { return exit; }
    return ctx.return_at(13, Some(Reg(4)));
    }
    if let Err(exit) = ctx.load_const(14, Reg(5), ConstId(24)) { return exit; }
    return ctx.return_at(15, Some(Reg(5)));
    }
    if let Err(exit) = ctx.load_const(16, Reg(6), ConstId(25)) { return exit; }
    return ctx.return_at(17, Some(Reg(6)));
    }
    if let Err(exit) = ctx.load_const(18, Reg(7), ConstId(26)) { return exit; }
    return ctx.return_at(19, Some(Reg(7)));
    }
    if let Err(exit) = ctx.load_const(20, Reg(8), ConstId(27)) { return exit; }
    return ctx.return_at(21, Some(Reg(8)));
    }
    return ctx.return_at(22, None);
}

pub(crate) static RESTARTS_U0_F1: Restarts = Restarts::new();

// PHP: op_name (direct form)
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
    { let value = direct::copy(r0?); direct::set(&mut r1, value); }
    'b20: {
    'b18: {
    'b16: {
    'b14: {
    'b12: {
    'b10: {
    'b8: {
    match direct::switch_int(r1.as_ref()) {
        Some(0) => { break 'b8; }
        Some(1) => { break 'b10; }
        Some(-2) => { break 'b12; }
        Some(3) => { break 'b14; }
        Some(40) => { break 'b18; }
        Some(_) => { break 'b20; }
        None => return None,
    }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, &Value::Int(0i64))? { break 'b8; }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, &Value::Int(1i64))? { break 'b10; }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, &Value::Int(-2i64))? { break 'b12; }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, &Value::Int(3i64))? { break 'b14; }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, &Value::Int(1i64))? { break 'b16; }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, &Value::Int(40i64))? { break 'b18; }
    break 'b20;
    }
    { let mut value = ctx.direct_const(f, ConstId(21))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(22))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(23))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(24))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(25))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(26))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(27))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: unit_of
pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F2.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f2::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(28, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b28: {    'b26: {    'b24: {    'b22: {    'b20: {    'b18: {    'b16: {    'b14: {    'b0: {
    match resume {
        0 => break 'b0,
        14 => break 'b14,
        16 => break 'b16,
        18 => break 'b18,
        20 => break 'b20,
        22 => break 'b22,
        24 => break 'b24,
        26 => break 'b26,
        28 => break 'b28,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(2)) { return exit; }
    let arm = match ctx.switch_str(Reg(1)) {
        Some(b"year") => 0u32,
        Some(b"month") => 1u32,
        Some(b"day") => 2u32,
        Some(b"a\"b\\c\x0a") => 3u32,
        Some(b"") => 4u32,
        Some(_) => 5,
        None => 4294967295,
    };
    match arm {
        0 => { break 'b14; }
        1 => { if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(3)) { return exit; } break 'b16; }
        2 => { if let Err(exit) = ctx.load_const(5, Reg(2), ConstId(4)) { return exit; } break 'b18; }
        3 => { if let Err(exit) = ctx.load_const(7, Reg(2), ConstId(5)) { return exit; } break 'b20; }
        4 => { if let Err(exit) = ctx.load_const(9, Reg(2), ConstId(6)) { return exit; } break 'b22; }
        5 => { if let Err(exit) = ctx.load_const(11, Reg(2), ConstId(4)) { return exit; } break 'b26; }
        _ => {}
    }
    match ctx.compare_branch(2, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b14; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(3)) { return exit; }
    match ctx.compare_branch(4, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b16; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(5, Reg(2), ConstId(4)) { return exit; }
    match ctx.compare_branch(6, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b18; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(7, Reg(2), ConstId(5)) { return exit; }
    match ctx.compare_branch(8, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b20; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(9, Reg(2), ConstId(6)) { return exit; }
    match ctx.compare_branch(10, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b22; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(11, Reg(2), ConstId(4)) { return exit; }
    match ctx.compare_branch(12, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b24; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b26;
    }
    if ctx.load_int(Reg(2), 1i64) { return CompiledExit::Destructors { ip: 15 }; }
    return ctx.return_at(15, Some(Reg(2)));
    }
    if ctx.load_int(Reg(3), 2i64) { return CompiledExit::Destructors { ip: 17 }; }
    return ctx.return_at(17, Some(Reg(3)));
    }
    if ctx.load_int(Reg(4), 3i64) { return CompiledExit::Destructors { ip: 19 }; }
    return ctx.return_at(19, Some(Reg(4)));
    }
    if ctx.load_int(Reg(5), 4i64) { return CompiledExit::Destructors { ip: 21 }; }
    return ctx.return_at(21, Some(Reg(5)));
    }
    if ctx.load_int(Reg(6), 5i64) { return CompiledExit::Destructors { ip: 23 }; }
    return ctx.return_at(23, Some(Reg(6)));
    }
    if ctx.load_int(Reg(7), 6i64) { return CompiledExit::Destructors { ip: 25 }; }
    return ctx.return_at(25, Some(Reg(7)));
    }
    if ctx.load_int(Reg(8), 0i64) { return CompiledExit::Destructors { ip: 27 }; }
    return ctx.return_at(27, Some(Reg(8)));
    }
    return ctx.return_at(28, None);
}

pub(crate) static RESTARTS_U0_F2: Restarts = Restarts::new();

// PHP: unit_of (direct form)
#[inline]
pub fn fast_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F2.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F2.give_up(); return None; }
    let value = fast_u0_f2_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F2.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f2_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r1, value); }
    { let value = ctx.direct_const(f, ConstId(2))?; direct::set(&mut r2, value); }
    'b26: {
    'b24: {
    'b22: {
    'b20: {
    'b18: {
    'b16: {
    'b14: {
    match direct::switch_str(r1.as_ref()) {
        Some(b"year") => { break 'b14; }
        Some(b"month") => { direct::set(&mut r2, ctx.direct_const(f, ConstId(3))?); break 'b16; }
        Some(b"day") => { direct::set(&mut r2, ctx.direct_const(f, ConstId(4))?); break 'b18; }
        Some(b"a\"b\\c\x0a") => { direct::set(&mut r2, ctx.direct_const(f, ConstId(5))?); break 'b20; }
        Some(b"") => { direct::set(&mut r2, ctx.direct_const(f, ConstId(6))?); break 'b22; }
        Some(_) => { direct::set(&mut r2, ctx.direct_const(f, ConstId(4))?); break 'b26; }
        None => return None,
    }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b14; }
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b16; }
    { let value = ctx.direct_const(f, ConstId(4))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b18; }
    { let value = ctx.direct_const(f, ConstId(5))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b20; }
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b22; }
    { let value = ctx.direct_const(f, ConstId(4))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b24; }
    break 'b26;
    }
    { let mut value = Value::Int(1i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Int(2i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Int(3i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Int(4i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Int(5i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Int(6i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = Value::Int(0i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: numeric_case
pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F3.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f3::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(20, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b20: {    'b18: {    'b16: {    'b14: {    'b12: {    'b10: {    'b0: {
    match resume {
        0 => break 'b0,
        10 => break 'b10,
        12 => break 'b12,
        14 => break 'b14,
        16 => break 'b16,
        18 => break 'b18,
        20 => break 'b20,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.move_reg(0, Reg(1), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(2), ConstId(28)) { return exit; }
    match ctx.compare_branch(2, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b10; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(14)) { return exit; }
    match ctx.compare_branch(4, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b12; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(5, Reg(2), ConstId(29)) { return exit; }
    match ctx.compare_branch(6, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b14; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(7, Reg(2), ConstId(13)) { return exit; }
    match ctx.compare_branch(8, BinaryOp::Equal, Reg(1), Reg(2)) {
        Ok(true) => { break 'b16; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b18;
    }
    if let Err(exit) = ctx.load_const(10, Reg(2), ConstId(28)) { return exit; }
    return ctx.return_at(11, Some(Reg(2)));
    }
    if let Err(exit) = ctx.load_const(12, Reg(3), ConstId(14)) { return exit; }
    return ctx.return_at(13, Some(Reg(3)));
    }
    if let Err(exit) = ctx.load_const(14, Reg(4), ConstId(29)) { return exit; }
    return ctx.return_at(15, Some(Reg(4)));
    }
    if let Err(exit) = ctx.load_const(16, Reg(5), ConstId(30)) { return exit; }
    return ctx.return_at(17, Some(Reg(5)));
    }
    if let Err(exit) = ctx.load_const(18, Reg(6), ConstId(31)) { return exit; }
    return ctx.return_at(19, Some(Reg(6)));
    }
    return ctx.return_at(20, None);
}

pub(crate) static RESTARTS_U0_F3: Restarts = Restarts::new();

// PHP: numeric_case (direct form)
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
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r1, value); }
    { let value = ctx.direct_const(f, ConstId(28))?; direct::set(&mut r2, value); }
    'b18: {
    'b16: {
    'b14: {
    'b12: {
    'b10: {
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b10; }
    { let value = ctx.direct_const(f, ConstId(14))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b12; }
    { let value = ctx.direct_const(f, ConstId(29))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b14; }
    { let value = ctx.direct_const(f, ConstId(13))?; direct::set(&mut r2, value); }
    if direct::holds(BinaryOp::Equal, r1.as_ref()?, r2.as_ref()?)? { break 'b16; }
    break 'b18;
    }
    { let mut value = ctx.direct_const(f, ConstId(28))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(14))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(29))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(30))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let mut value = ctx.direct_const(f, ConstId(31))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: no_default
pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F4.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f4::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(28, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b28: {    'b25: {    'b21: {    'b17: {    'b13: {    'b11: {    'b0: {
    match resume {
        0 => break 'b0,
        11 => break 'b11,
        13 => break 'b13,
        17 => break 'b17,
        21 => break 'b21,
        25 => break 'b25,
        28 => break 'b28,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.assign_const(0, Reg(1), ConstId(32)) { return exit; }
    if let Err(exit) = ctx.move_reg(1, Reg(3), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(2, Reg(4), ConstId(16)) { return exit; }
    let arm = match ctx.switch_str(Reg(3)) {
        Some(b"a") => 0u32,
        Some(b"b") => 1u32,
        Some(b"c") => 2u32,
        Some(b"d") => 3u32,
        Some(_) => 4,
        None => 4294967295,
    };
    match arm {
        0 => { break 'b11; }
        1 => { if let Err(exit) = ctx.load_const(4, Reg(4), ConstId(33)) { return exit; } break 'b13; }
        2 => { if let Err(exit) = ctx.load_const(6, Reg(4), ConstId(17)) { return exit; } break 'b17; }
        3 => { if let Err(exit) = ctx.load_const(8, Reg(4), ConstId(34)) { return exit; } break 'b21; }
        4 => { if let Err(exit) = ctx.load_const(8, Reg(4), ConstId(34)) { return exit; } break 'b25; }
        _ => {}
    }
    match ctx.compare_branch(3, BinaryOp::Equal, Reg(3), Reg(4)) {
        Ok(true) => { break 'b11; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(4, Reg(4), ConstId(33)) { return exit; }
    match ctx.compare_branch(5, BinaryOp::Equal, Reg(3), Reg(4)) {
        Ok(true) => { break 'b13; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(6, Reg(4), ConstId(17)) { return exit; }
    match ctx.compare_branch(7, BinaryOp::Equal, Reg(3), Reg(4)) {
        Ok(true) => { break 'b17; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.load_const(8, Reg(4), ConstId(34)) { return exit; }
    match ctx.compare_branch(9, BinaryOp::Equal, Reg(3), Reg(4)) {
        Ok(true) => { break 'b21; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b25;
    }
    if let Err(exit) = ctx.load_const(11, Reg(4), ConstId(35)) { return exit; }
    if let Err(exit) = ctx.assign_concat(12, Reg(1), Reg(4), false) { return exit; }
    }
    if let Err(exit) = ctx.load_const(13, Reg(4), ConstId(36)) { return exit; }
    if let Err(exit) = ctx.assign_concat(14, Reg(1), Reg(4), false) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 16 }; }
    break 'b25;
    }
    if let Err(exit) = ctx.load_const(17, Reg(4), ConstId(37)) { return exit; }
    if let Err(exit) = ctx.assign_concat(18, Reg(1), Reg(4), false) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 20 }; }
    break 'b25;
    }
    if let Err(exit) = ctx.load_const(21, Reg(4), ConstId(38)) { return exit; }
    if let Err(exit) = ctx.assign_concat(22, Reg(1), Reg(4), false) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 24 }; }
    break 'b25;
    }
    if let Err(exit) = ctx.load_const(25, Reg(5), ConstId(39)) { return exit; }
    if let Err(exit) = ctx.concat(26, Reg(4), Reg(1), Reg(5)) { return exit; }
    return ctx.return_at(27, Some(Reg(4)));
    }
    return ctx.return_at(28, None);
}

pub(crate) static RESTARTS_U0_F4: Restarts = Restarts::new();

// PHP: no_default (direct form)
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
    let mut r1: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(32))?; direct::set(&mut r1, value); }
    { let value = direct::copy(r0?); direct::set(&mut r3, value); }
    { let value = ctx.direct_const(f, ConstId(16))?; direct::set(&mut r4, value); }
    'b25: {
    'b21: {
    'b17: {
    'b13: {
    'b11: {
    match direct::switch_str(r3.as_ref()) {
        Some(b"a") => { break 'b11; }
        Some(b"b") => { direct::set(&mut r4, ctx.direct_const(f, ConstId(33))?); break 'b13; }
        Some(b"c") => { direct::set(&mut r4, ctx.direct_const(f, ConstId(17))?); break 'b17; }
        Some(b"d") => { direct::set(&mut r4, ctx.direct_const(f, ConstId(34))?); break 'b21; }
        Some(_) => { direct::set(&mut r4, ctx.direct_const(f, ConstId(34))?); break 'b25; }
        None => return None,
    }
    if direct::holds(BinaryOp::Equal, r3.as_ref()?, r4.as_ref()?)? { break 'b11; }
    { let value = ctx.direct_const(f, ConstId(33))?; direct::set(&mut r4, value); }
    if direct::holds(BinaryOp::Equal, r3.as_ref()?, r4.as_ref()?)? { break 'b13; }
    { let value = ctx.direct_const(f, ConstId(17))?; direct::set(&mut r4, value); }
    if direct::holds(BinaryOp::Equal, r3.as_ref()?, r4.as_ref()?)? { break 'b17; }
    { let value = ctx.direct_const(f, ConstId(34))?; direct::set(&mut r4, value); }
    if direct::holds(BinaryOp::Equal, r3.as_ref()?, r4.as_ref()?)? { break 'b21; }
    break 'b25;
    }
    { let value = ctx.direct_const(f, ConstId(35))?; direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r4.as_ref()?)?; direct::set(&mut r1, value); }
    }
    { let value = ctx.direct_const(f, ConstId(36))?; direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r4.as_ref()?)?; direct::set(&mut r1, value); }
    direct::clear(&mut r3);
    break 'b25;
    }
    { let value = ctx.direct_const(f, ConstId(37))?; direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r4.as_ref()?)?; direct::set(&mut r1, value); }
    direct::clear(&mut r3);
    break 'b25;
    }
    { let value = ctx.direct_const(f, ConstId(38))?; direct::set(&mut r4, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r4.as_ref()?)?; direct::set(&mut r1, value); }
    direct::clear(&mut r3);
    }
    { let value = ctx.direct_const(f, ConstId(39))?; direct::set(&mut r5, value); }
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(40)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: Model::getKeyName
pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F6.off() {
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

// PHP: Model::getKeyName (direct form)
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
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::qualified
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f7::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b6: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(41)) { return exit; }
    if let Err(exit) = ctx.fetch_this(1, Reg(1)) { return exit; }
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(2, Reg(2), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(2, MethodSiteId(0), Reg(2), phera_aot_u0_f6::<G>) {
        Ok(3) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(3, Reg(1), NameId(8)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 5 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(2), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(6, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(7, Some(Reg(0)));
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: Model::qualified (direct form)
#[inline]
pub fn fast_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F7.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F7.give_up(); return None; }
    let value = fast_u0_f7_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F7.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f7_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(41))?; direct::set(&mut r0, value); }
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    'b6: {
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r1.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b6;
    }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::make
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(11)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(1, Reg(0)) { return exit; }
    }
    return ctx.return_at(2, Some(Reg(0)));
    }
    return ctx.return_at(3, None);
}

// PHP: Model::label
pub fn phera_aot_u0_f9<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F9.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f9::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 0, (0, phera_aot_u0_f10::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f10::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(0), value) { return exit; }
            break 'b2;
        }
    }
    match ctx.init_static_call(0, (SymbolId(12), SymbolId(13)), ClassBinding::Forward) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(1, Reg(0), phera_aot_u0_f10::<G>) { return exit; }
    }
    if let Err(exit) = ctx.fetch_class_name(2, Reg(1), SymbolId(11)) { return exit; }
    }
    if let Err(exit) = ctx.concat(3, Reg(0), Reg(0), Reg(1)) { return exit; }
    return ctx.return_at(4, Some(Reg(0)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F9: Restarts = Restarts::new();

// PHP: Model::label (direct form)
#[inline]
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
    if RESTARTS_U0_F10.off() { return None; }
    { let (g, how, gc) = ctx.direct_static(f, 0, (0, phera_aot_u0_f10::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f10::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r0, value); }
    { let value = ctx.direct_class_name(f, SymbolId(11), (this, called))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::prefix
pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F10.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f10::<G>(ctx, f, this.get(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(42)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F10: Restarts = Restarts::new();

// PHP: Model::prefix (direct form)
#[inline]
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
    { let mut value = ctx.direct_const(f, ConstId(42))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::describe
pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f11::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(10, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b10: {    'b8: {    'b7: {    'b6: {    'b5: {    'b0: {
    match resume {
        0 => break 'b0,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_class_name(0, Reg(0), SymbolId(11)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(1), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(0), Reg(0), Reg(1)) { return exit; }
    if let Err(exit) = ctx.fetch_this(3, Reg(1)) { return exit; }
    if !G && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f12::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f12::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(1));
            if let Err(exit) = ctx.direct_result(4, Reg(2), value) { return exit; }
            break 'b8;
        }
    }
    match ctx.call_method_known(4, MethodSiteId(0), Reg(2), phera_aot_u0_f12::<G>) {
        Ok(5) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(5, Reg(1), NameId(10)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(1)) { return CompiledExit::Destructors { ip: 7 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(7, Reg(2), phera_aot_u0_f12::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(0), Reg(0), Reg(2)) { return exit; }
    return ctx.return_at(9, Some(Reg(0)));
    }
    return ctx.return_at(10, None);
}

pub(crate) static RESTARTS_U0_F11: Restarts = Restarts::new();

// PHP: Model::describe (direct form)
#[inline]
pub fn fast_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F11.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F11.give_up(); return None; }
    let value = fast_u0_f11_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F11.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f11_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    let mut r2: Option<Value> = None;
    { let value = ctx.direct_class_name(f, SymbolId(11), (this, called))?; direct::set(&mut r0, value); }
    { let value = ctx.direct_const(f, ConstId(43))?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let value = direct::copy(this?); direct::set(&mut r1, value); }
    'b8: {
    if RESTARTS_U0_F12.off() { return None; }
    { let receiver = r1.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f12::<false>)?; let value = fast_u0_f12::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b8;
    }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r2.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::kind
pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F12.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f12::<G>(ctx, f, this.get(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(44)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F12: Restarts = Restarts::new();

// PHP: Model::kind (direct form)
#[inline]
pub fn fast_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F12.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F12.give_up(); return None; }
    let value = fast_u0_f12_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F12.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f12_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    { let mut value = ctx.direct_const(f, ConstId(44))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::fail
pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f13::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(13, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b13: {    'b12: {    'b11: {    'b10: {    'b9: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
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
    match ctx.new_object(1, SymbolId(14)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(2, Reg(1), ConstId(6)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(45)) { return exit; }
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

pub(crate) static RESTARTS_U0_F13: Restarts = Restarts::new();

// PHP: Model::fail (direct form)
#[inline]
pub fn fast_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F13.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F13.give_up(); return None; }
    let value = fast_u0_f13_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F13.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f13_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    'b12: {
    if !direct::holds(BinaryOp::Greater, r0?, &Value::Int(2i64))? { break 'b12; }
    return None;
    }
    { let mut value = direct::copy(r0?); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::tryFail
pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F14.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f14::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(28, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b28: {    'b27: {    'b26: {    'b24: {    'b23: {    'b22: {    'b18: {    'b17: {    'b16: {    'b13: {    'b10: {    'b9: {    'b7: {    'b5: {    'b4: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        7 => break 'b7,
        9 => break 'b9,
        10 => break 'b10,
        13 => break 'b13,
        16 => break 'b16,
        17 => break 'b17,
        18 => break 'b18,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        26 => break 'b26,
        27 => break 'b27,
        28 => break 'b28,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(3), ConstId(46)) { return exit; }
    if let Err(exit) = ctx.fetch_this(1, Reg(4)) { return exit; }
    if !G && !RESTARTS_U0_F13.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(4)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 1, phera_aot_u0_f13::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f13::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            ctx.direct_consume(Reg(4));
            if let Err(exit) = ctx.direct_result(2, Reg(5), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(2, MethodSiteId(0), Reg(5), phera_aot_u0_f13::<G>) {
        Ok(3) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(3, Reg(4), NameId(13)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(4, Reg(0)) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 6 }; }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(5), phera_aot_u0_f13::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(7, Reg(3), Reg(3), Reg(5)) { return exit; }
    return ctx.return_at(8, Some(Reg(3)));
    }
    break 'b28;
    }
    if let Err(exit) = ctx.instance_of(10, Reg(4), Reg(2), SymbolId(14)) { return exit; }
    match ctx.is_truthy(11, Reg(4)) {
        Ok(true) => { break 'b13; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b27;
    }
    if let Err(exit) = ctx.assign_take(13, Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(14, Reg(6), ConstId(47)) { return exit; }
    match ctx.call_method_at(15, MethodSiteId(1), Reg(7)) {
        Ok(16) => {}
        Ok(18) => { break 'b18; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(16, Reg(1), NameId(14)) {
        Ok(17) => {}
        Ok(18) => { break 'b18; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(17, Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.concat(18, Reg(6), Reg(6), Reg(7)) { return exit; }
    if let Err(exit) = ctx.load_const(19, Reg(7), ConstId(48)) { return exit; }
    if let Err(exit) = ctx.concat(20, Reg(6), Reg(6), Reg(7)) { return exit; }
    match ctx.call_method_at(21, MethodSiteId(2), Reg(7)) {
        Ok(22) => {}
        Ok(24) => { break 'b24; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(22, Reg(1), NameId(15)) {
        Ok(23) => {}
        Ok(24) => { break 'b24; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(23, Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.concat(24, Reg(6), Reg(6), Reg(7)) { return exit; }
    return ctx.return_at(25, Some(Reg(6)));
    }
    break 'b28;
    }
    return ctx.interpret_at(27);
    }
    return ctx.return_at(28, None);
}

pub(crate) static RESTARTS_U0_F14: Restarts = Restarts::new();

// PHP: Model::tryFail (direct form)
#[inline]
pub fn fast_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F14.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F14.give_up(); return None; }
    let value = fast_u0_f14_body::<G>(ctx, f, this, called, depth, a0);
    RESTARTS_U0_F14.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f14_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(46))?; direct::set(&mut r3, value); }
    { let value = direct::copy(this?); direct::set(&mut r4, value); }
    'b7: {
    if RESTARTS_U0_F13.off() { return None; }
    { let receiver = r4.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 1, phera_aot_u0_f13::<false>)?; let value = fast_u0_f13::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(r0?))?; direct::set(&mut r5, value); }
    break 'b7;
    }
    { let value = direct::binary(BinaryOp::Concat, r3.as_ref()?, r5.as_ref()?)?; direct::set(&mut r3, value); }
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Model::trace
pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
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
    if let Err(exit) = ctx.fetch_this(0, Reg(0)) { return exit; }
    match ctx.call_method_known(1, MethodSiteId(0), Reg(1), phera_aot_u0_f16::<G>) {
        Ok(2) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(2, Reg(0), NameId(16)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 4 }; }
    }
    if let Err(exit) = ctx.call_prepared_known(4, Reg(1), phera_aot_u0_f16::<G>) { return exit; }
    }
    return ctx.return_at(5, Some(Reg(1)));
    }
    return ctx.return_at(6, None);
}

// PHP: Model::where
pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f16::<G>(ctx, resume); }
    'b24: {    'b22: {    'b16: {    'b10: {    'b5: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        5 => break 'b5,
        10 => break 'b10,
        16 => break 'b16,
        22 => break 'b22,
        24 => break 'b24,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.call_native_direct(0, SymbolId(15), (Reg(8), 0), Reg(1), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(1, Reg(0), Reg(1)) { return exit; }
    if ctx.load_int(Reg(2), 0i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.load_const(3, Reg(3), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.fetch_path(4, Reg(4), PathId(0), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.load_const(5, Reg(5), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.concat(6, Reg(4), Reg(4), Reg(5)) { return exit; }
    if ctx.load_int(Reg(5), 0i64) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.load_const(8, Reg(6), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.fetch_path(9, Reg(7), PathId(1), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.concat(10, Reg(4), Reg(4), Reg(7)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(5), ConstId(51)) { return exit; }
    if let Err(exit) = ctx.concat(12, Reg(4), Reg(4), Reg(5)) { return exit; }
    if ctx.load_int(Reg(5), 1i64) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.load_const(14, Reg(6), ConstId(49)) { return exit; }
    if let Err(exit) = ctx.fetch_path(15, Reg(7), PathId(2), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.concat(16, Reg(4), Reg(4), Reg(7)) { return exit; }
    if let Err(exit) = ctx.load_const(17, Reg(5), ConstId(43)) { return exit; }
    if let Err(exit) = ctx.concat(18, Reg(4), Reg(4), Reg(5)) { return exit; }
    if ctx.load_int(Reg(5), 1i64) { return CompiledExit::Destructors { ip: 20 }; }
    if let Err(exit) = ctx.load_const(20, Reg(6), ConstId(50)) { return exit; }
    if let Err(exit) = ctx.fetch_path(21, Reg(7), PathId(3), FetchMode::Read) { return exit; }
    }
    if let Err(exit) = ctx.concat(22, Reg(4), Reg(4), Reg(7)) { return exit; }
    return ctx.return_at(23, Some(Reg(4)));
    }
    return ctx.return_at(24, None);
}

pub(crate) static RESTARTS_U0_F16: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F16: [u64; 1] = [0x2];

// PHP: Model::where (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
    if G { return CompiledExit::InterpretFrame { ip: resume }; }
    let depth = ctx.direct_depth();
    let f = ctx.direct_here();
    let called = ctx.direct_called();
    let lent = ctx.direct_lend_this();
    let this = lent.get();
    let mut refs = false;
    let mut r0: Option<Value> = ctx.framed_take(Reg(0), &mut refs);
    let mut r1: Option<Value> = ctx.framed_take(Reg(1), &mut refs);
    let mut r2: Option<Value> = ctx.framed_take(Reg(2), &mut refs);
    let mut r3: Option<Value> = ctx.framed_take(Reg(3), &mut refs);
    let mut r4: Option<Value> = ctx.framed_take(Reg(4), &mut refs);
    let mut r5: Option<Value> = ctx.framed_take(Reg(5), &mut refs);
    let mut r6: Option<Value> = ctx.framed_take(Reg(6), &mut refs);
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F16.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b1: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 1 => break 'b1, _ => return None, }
    at = 2147483648; return None;
    }
    at = 1;
    { let value = direct::take(&mut r1)?; direct::set(&mut r0, value); }
    at = 2;
    { let value = Value::Int(0i64); direct::set(&mut r2, value); }
    at = 3;
    { let value = ctx.direct_const(f, ConstId(49))?; direct::set(&mut r3, value); }
    at = 4;
    { let value = direct::index(&direct::index(r0.as_ref()?, r2.as_ref()?, FetchMode::Read)?, r3.as_ref()?, FetchMode::Read)?; direct::set(&mut r4, value); }
    at = 5;
    { let value = ctx.direct_const(f, ConstId(43))?; direct::set(&mut r5, value); }
    at = 6;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 7;
    { let value = Value::Int(0i64); direct::set(&mut r5, value); }
    at = 8;
    { let value = ctx.direct_const(f, ConstId(50))?; direct::set(&mut r6, value); }
    at = 9;
    { let value = direct::index(&direct::index(r0.as_ref()?, r5.as_ref()?, FetchMode::Read)?, r6.as_ref()?, FetchMode::Read)?; direct::set(&mut r7, value); }
    at = 10;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r7.as_ref()?)?; direct::set(&mut r4, value); }
    at = 11;
    { let value = ctx.direct_const(f, ConstId(51))?; direct::set(&mut r5, value); }
    at = 12;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 13;
    { let value = Value::Int(1i64); direct::set(&mut r5, value); }
    at = 14;
    { let value = ctx.direct_const(f, ConstId(49))?; direct::set(&mut r6, value); }
    at = 15;
    { let value = direct::index(&direct::index(r0.as_ref()?, r5.as_ref()?, FetchMode::Read)?, r6.as_ref()?, FetchMode::Read)?; direct::set(&mut r7, value); }
    at = 16;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r7.as_ref()?)?; direct::set(&mut r4, value); }
    at = 17;
    { let value = ctx.direct_const(f, ConstId(43))?; direct::set(&mut r5, value); }
    at = 18;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 19;
    { let value = Value::Int(1i64); direct::set(&mut r5, value); }
    at = 20;
    { let value = ctx.direct_const(f, ConstId(50))?; direct::set(&mut r6, value); }
    at = 21;
    { let value = direct::index(&direct::index(r0.as_ref()?, r5.as_ref()?, FetchMode::Read)?, r6.as_ref()?, FetchMode::Read)?; direct::set(&mut r7, value); }
    at = 22;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r7.as_ref()?)?; direct::set(&mut r4, value); }
    at = 23;
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { r4 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F16.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r6 { ctx.framed_put(Reg(6), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Model::down
pub fn phera_aot_u0_f17<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F17.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f17::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(12, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b12: {    'b9: {    'b7: {    'b6: {    'b3: {    'b0: {
    match resume {
        0 => break 'b0,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        9 => break 'b9,
        12 => break 'b12,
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
    if let Err(exit) = ctx.fetch_this(4, Reg(3)) { return exit; }
    match ctx.init_method_call(5, Reg(3), NameId(2)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.binary_int(6, BinaryOp::Subtract, Reg(4), Reg(0), 1i32) { return exit; }
    }
    if let Err(exit) = ctx.send_value(7, Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(4), phera_aot_u0_f17::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 10 }; }
    if let Err(exit) = ctx.binary_op(10, BinaryOp::Add, Reg(2), Reg(2), Reg(4)) { return exit; }
    return ctx.return_at(11, Some(Reg(2)));
    }
    return ctx.return_at(12, None);
}

pub(crate) static RESTARTS_U0_F17: Restarts = Restarts::new();

// PHP: Model::down (direct form)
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
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut s5_0: Option<Value> = None;
    'b3: {
    if !direct::holds(BinaryOp::Identical, r0?, &Value::Int(0i64))? { break 'b3; }
    { let mut value = Value::Int(0i64); if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    }
    { let value = Value::Int(1i64); direct::set(&mut r2, value); }
    { let value = direct::copy(this?); direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Subtract, r0?, &Value::Int(1i64))?; direct::set(&mut r4, value); }
    s5_0 = Some(direct::copy(r4.as_ref()?));
    if RESTARTS_U0_F17.off() { return None; }
    { let receiver = r3.as_ref()?; let g = ctx.direct_method_named(f, NameId(2), receiver, 1, phera_aot_u0_f17::<false>)?; let value = fast_u0_f17::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1, Some(s5_0.as_ref()?))?; direct::clear(&mut s5_0); direct::set(&mut r4, value); }
    direct::clear(&mut r3);
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r4.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: {initializer}
pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b0: {
    match resume {
        0 => break 'b0,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(52)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
}

// PHP: User::kind
pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F19.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f19::<G>(ctx, f, this.get(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(53)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F19: Restarts = Restarts::new();

// PHP: User::kind (direct form)
#[inline]
pub fn fast_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F19.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F19.give_up(); return None; }
    let value = fast_u0_f19_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F19.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f19_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    { let mut value = ctx.direct_const(f, ConstId(53))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: User::qualified
pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F20.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f20::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(5, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b5: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(54)) { return exit; }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let caller_this = ctx.direct_this();
            let caller_called = ctx.direct_called();
            let Some((g, how, gc)) = ctx.direct_static(f, 1, (0, phera_aot_u0_f7::<false>), caller_this.as_ref(), caller_called) else { if let Some(this) = caller_this { direct::discard(this); } break 'direct None };
            let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };
            let value = fast_u0_f7::<G>(ctx, g, this.as_ref(), gc, depth);
            if let Some(this) = this { direct::discard(this); } value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(1, Reg(1), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.init_static_call(1, (SymbolId(16), SymbolId(17)), ClassBinding::Forward) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(3, Reg(0), Reg(0), Reg(1)) { return exit; }
    }
    return ctx.return_at(4, Some(Reg(0)));
    }
    return ctx.return_at(5, None);
}

pub(crate) static RESTARTS_U0_F20: Restarts = Restarts::new();

// PHP: User::qualified (direct form)
#[inline]
pub fn fast_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F20.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F20.give_up(); return None; }
    let value = fast_u0_f20_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F20.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f20_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r0: Option<Value> = None;
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(54))?; direct::set(&mut r0, value); }
    if RESTARTS_U0_F7.off() { return None; }
    { let (g, how, gc) = ctx.direct_static(f, 1, (0, phera_aot_u0_f7::<false>), this, called)?; let this = match how { DirectThis::None => None, DirectThis::Caller => Some(this?) }; let value = fast_u0_f7::<G>(ctx, g, this, gc, depth + 1)?; direct::set(&mut r1, value); }
    { let value = direct::binary(BinaryOp::Concat, r0.as_ref()?, r1.as_ref()?)?; direct::set(&mut r0, value); }
    { let mut value = direct::take(&mut r0)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Magic::__call
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F21.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f21::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(13, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b13: {    'b9: {    'b0: {
    match resume {
        0 => break 'b0,
        9 => break 'b9,
        13 => break 'b13,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.load_const(0, Reg(2), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.load_const(1, Reg(3), ConstId(55)) { return exit; }
    if let Err(exit) = ctx.concat(2, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.concat(3, Reg(2), Reg(2), Reg(0)) { return exit; }
    if let Err(exit) = ctx.load_const(4, Reg(3), ConstId(56)) { return exit; }
    if let Err(exit) = ctx.concat(5, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(6, Reg(4), ConstId(57)) { return exit; }
    if let Err(exit) = ctx.move_reg(7, Reg(5), Reg(1)) { return exit; }
    if let Err(exit) = ctx.call_native_direct(8, SymbolId(18), (Reg(4), 2), Reg(3), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.concat(9, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.load_const(10, Reg(3), ConstId(58)) { return exit; }
    if let Err(exit) = ctx.concat(11, Reg(2), Reg(2), Reg(3)) { return exit; }
    return ctx.return_at(12, Some(Reg(2)));
    }
    return ctx.return_at(13, None);
}

pub(crate) static RESTARTS_U0_F21: Restarts = Restarts::new();

// PHP: Magic::__call (direct form)
#[inline]
pub fn fast_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F21.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F21.give_up(); return None; }
    let value = fast_u0_f21_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F21.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f21_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    { let value = ctx.direct_const(f, ConstId(6))?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(55))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r0?)?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(56))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(57))?; direct::set(&mut r4, value); }
    { let value = direct::copy(r1?); direct::set(&mut r5, value); }
    { let value = ctx.direct_native(f, SymbolId(18), &[r4.take(), r5.take()])?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let value = ctx.direct_const(f, ConstId(58))?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Magic::run
pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b10: {    'b9: {    'b6: {    'b5: {    'b4: {    'b0: {
    match resume {
        0 => break 'b0,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        9 => break 'b9,
        10 => break 'b10,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_this(0, Reg(0)) { return exit; }
    if ctx.load_int(Reg(1), 1i64) { return CompiledExit::Destructors { ip: 2 }; }
    if ctx.load_int(Reg(3), 2i64) { return CompiledExit::Destructors { ip: 3 }; }
    match ctx.call_method_at(3, MethodSiteId(0), Reg(1)) {
        Ok(4) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(19)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_value(5, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(6, Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(0)) { return CompiledExit::Destructors { ip: 8 }; }
    if let Err(exit) = ctx.call_prepared(8, Reg(1)) { return exit; }
    }
    return ctx.return_at(9, Some(Reg(1)));
    }
    return ctx.return_at(10, None);
}

// PHP: Shout::__toString
pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F23.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f23::<G>(ctx, f, this.get(), called, depth);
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
    if let Err(exit) = ctx.load_const(0, Reg(0), ConstId(59)) { return exit; }
    return ctx.return_at(1, Some(Reg(0)));
    }
    return ctx.interpret_at(2);
}

pub(crate) static RESTARTS_U0_F23: Restarts = Restarts::new();

// PHP: Shout::__toString (direct form)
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
    { let mut value = ctx.direct_const(f, ConstId(59))?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: show
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f24::<G>(ctx, resume); }
    'b16: {    'b14: {    'b13: {    'b12: {    'b8: {    'b7: {    'b6: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        16 => break 'b16,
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
    match ctx.init_method_call(1, Reg(0), NameId(8)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(1), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.load_const(3, Reg(2), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.concat(4, Reg(1), Reg(1), Reg(2)) { return exit; }
    match ctx.call_method_at(5, MethodSiteId(1), Reg(2)) {
        Ok(6) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(6, Reg(0), NameId(21)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(7, Reg(2)) { return exit; }
    }
    if let Err(exit) = ctx.concat(8, Reg(1), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.load_const(9, Reg(2), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.concat(10, Reg(1), Reg(1), Reg(2)) { return exit; }
    if !G && !RESTARTS_U0_F11.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f11::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f11::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(11, Reg(2), value) { return exit; }
            break 'b14;
        }
    }
    match ctx.call_method_known(11, MethodSiteId(2), Reg(2), phera_aot_u0_f11::<G>) {
        Ok(12) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(12, Reg(0), NameId(22)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(13, Reg(2), phera_aot_u0_f11::<G>) { return exit; }
    }
    if let Err(exit) = ctx.concat(14, Reg(1), Reg(1), Reg(2)) { return exit; }
    return ctx.return_at(15, Some(Reg(1)));
    }
    return ctx.return_at(16, None);
}

pub(crate) static RESTARTS_U0_F24: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F24: [u64; 1] = [0x100];

// PHP: show (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
    if G { return CompiledExit::InterpretFrame { ip: resume }; }
    let depth = ctx.direct_depth();
    let f = ctx.direct_here();
    let called = ctx.direct_called();
    let lent = ctx.direct_lend_this();
    let this = lent.get();
    let mut refs = false;
    let mut r0: Option<Value> = ctx.framed_take(Reg(0), &mut refs);
    let mut r1: Option<Value> = ctx.framed_take(Reg(1), &mut refs);
    let mut r2: Option<Value> = ctx.framed_take(Reg(2), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F24.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b8: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 8 => break 'b8, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r1, value); }
    break 'b3;
    }
    at = 3;
    { let value = ctx.direct_const(f, ConstId(0))?; direct::set(&mut r2, value); }
    at = 4;
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    at = 2147483653; return None;
    }
    at = 8;
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    at = 9;
    { let value = ctx.direct_const(f, ConstId(0))?; direct::set(&mut r2, value); }
    at = 10;
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    'b14: {
    at = 11;
    if RESTARTS_U0_F11.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f11::<false>)?; let value = fast_u0_f11::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b14;
    }
    at = 14;
    { let value = direct::binary(BinaryOp::Concat, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r1, value); }
    at = 15;
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { r1 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F24.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (1, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>, &RESTARTS_U0_F1).leaf()),
    (2, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>, &RESTARTS_U0_F2).leaf()),
    (3, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>, &RESTARTS_U0_F3).leaf()),
    (4, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>, &RESTARTS_U0_F4).leaf()),
    (5, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>)),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6).leaf()),
    (7, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>, &RESTARTS_U0_F7)),
    (8, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>)),
    (9, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f9::<false>, phera_aot_u0_f9::<true>, &RESTARTS_U0_F9)),
    (10, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>, &RESTARTS_U0_F10).leaf()),
    (11, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>, &RESTARTS_U0_F11)),
    (12, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>, &RESTARTS_U0_F12).leaf()),
    (13, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>, &RESTARTS_U0_F13).leaf()),
    (14, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>, &RESTARTS_U0_F14)),
    (15, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>)),
    (16, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f16::<false>, phera_aot_u0_f16::<true>, &RESTARTS_U0_F16, &RESUMES_U0_F16)),
    (17, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f17::<false>, phera_aot_u0_f17::<true>, &RESTARTS_U0_F17)),
    (18, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f18::<false>, phera_aot_u0_f18::<true>)),
    (19, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>, &RESTARTS_U0_F19).leaf()),
    (20, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>, &RESTARTS_U0_F20)),
    (21, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>, &RESTARTS_U0_F21).leaf()),
    (22, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>)),
    (23, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>, &RESTARTS_U0_F23).leaf()),
    (24, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>, &RESTARTS_U0_F24, &RESUMES_U0_F24)),
];
