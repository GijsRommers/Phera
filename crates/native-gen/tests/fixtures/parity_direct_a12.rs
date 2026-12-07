//! Generated native AOT unit `parity_direct_a12.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, CallResult, CastKind, ConstId, FetchMode, FunctionId, IncDec, MethodSiteId, NameId, PathId, Reg, StaticId, SymbolId, Target};
use phera_vm::native_aot::direct::{self, DirectClass, DirectFn, Restarts, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

// PHP: {main}
pub fn phera_aot_u0_f0<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    let mut state = resume;
    'dispatch: loop {
    'b397: {    'b394: {    'b393: {    'b391: {    'b388: {    'b387: {    'b385: {    'b382: {    'b379: {    'b377: {    'b376: {    'b375: {    'b371: {    'b366: {    'b365: {    'b363: {    'b360: {    'b359: {    'b357: {    'b354: {    'b353: {    'b351: {    'b350: {    'b349: {    'b348: {    'b347: {    'b346: {    'b345: {    'b344: {    'b342: {    'b341: {    'b340: {    'b336: {    'b332: {    'b331: {    'b327: {    'b324: {    'b323: {    'b321: {    'b320: {    'b319: {    'b316: {    'b313: {    'b312: {    'b310: {    'b309: {    'b308: {    'b305: {    'b302: {    'b301: {    'b300: {    'b299: {    'b298: {    'b297: {    'b296: {    'b294: {    'b291: {    'b290: {    'b289: {    'b288: {    'b286: {    'b283: {    'b282: {    'b281: {    'b280: {    'b278: {    'b275: {    'b273: {    'b272: {    'b271: {    'b270: {    'b268: {    'b265: {    'b264: {    'b262: {    'b259: {    'b258: {    'b256: {    'b255: {    'b254: {    'b251: {    'b248: {    'b247: {    'b246: {    'b243: {    'b240: {    'b239: {    'b237: {    'b236: {    'b235: {    'b232: {    'b229: {    'b228: {    'b227: {    'b226: {    'b225: {    'b223: {    'b220: {    'b219: {    'b218: {    'b217: {    'b216: {    'b214: {    'b211: {    'b210: {    'b209: {    'b208: {    'b207: {    'b205: {    'b202: {    'b201: {    'b200: {    'b199: {    'b198: {    'b196: {    'b193: {    'b192: {    'b190: {    'b189: {    'b188: {    'b185: {    'b182: {    'b181: {    'b179: {    'b178: {    'b177: {    'b174: {    'b171: {    'b170: {    'b168: {    'b167: {    'b166: {    'b163: {    'b160: {    'b159: {    'b158: {    'b157: {    'b156: {    'b154: {    'b151: {    'b150: {    'b149: {    'b148: {    'b147: {    'b145: {    'b143: {    'b141: {    'b140: {    'b139: {    'b138: {    'b137: {    'b135: {    'b132: {    'b131: {    'b130: {    'b129: {    'b128: {    'b126: {    'b123: {    'b122: {    'b120: {    'b117: {    'b115: {    'b114: {    'b112: {    'b109: {    'b108: {    'b106: {    'b103: {    'b102: {    'b100: {    'b99: {    'b98: {    'b97: {    'b95: {    'b92: {    'b91: {    'b90: {    'b89: {    'b88: {    'b87: {    'b86: {    'b84: {    'b81: {    'b80: {    'b78: {    'b75: {    'b74: {    'b73: {    'b72: {    'b70: {    'b67: {    'b66: {    'b65: {    'b64: {    'b62: {    'b59: {    'b56: {    'b54: {    'b52: {    'b51: {    'b50: {    'b47: {    'b44: {    'b43: {    'b41: {    'b38: {    'b37: {    'b35: {    'b34: {    'b33: {    'b30: {    'b27: {    'b26: {    'b25: {    'b24: {    'b23: {    'b21: {    'b18: {    'b17: {    'b16: {    'b15: {    'b14: {    'b12: {    'b11: {    'b9: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match state {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        9 => break 'b9,
        11 => break 'b11,
        12 => break 'b12,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        17 => break 'b17,
        18 => break 'b18,
        21 => break 'b21,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        26 => break 'b26,
        27 => break 'b27,
        30 => break 'b30,
        33 => break 'b33,
        34 => break 'b34,
        35 => break 'b35,
        37 => break 'b37,
        38 => break 'b38,
        41 => break 'b41,
        43 => break 'b43,
        44 => break 'b44,
        47 => break 'b47,
        50 => break 'b50,
        51 => break 'b51,
        52 => break 'b52,
        54 => break 'b54,
        56 => break 'b56,
        59 => break 'b59,
        62 => break 'b62,
        64 => break 'b64,
        65 => break 'b65,
        66 => break 'b66,
        67 => break 'b67,
        70 => break 'b70,
        72 => break 'b72,
        73 => break 'b73,
        74 => break 'b74,
        75 => break 'b75,
        78 => break 'b78,
        80 => break 'b80,
        81 => break 'b81,
        84 => break 'b84,
        86 => break 'b86,
        87 => break 'b87,
        88 => break 'b88,
        89 => break 'b89,
        90 => break 'b90,
        91 => break 'b91,
        92 => break 'b92,
        95 => break 'b95,
        97 => break 'b97,
        98 => break 'b98,
        99 => break 'b99,
        100 => break 'b100,
        102 => break 'b102,
        103 => break 'b103,
        106 => break 'b106,
        108 => break 'b108,
        109 => break 'b109,
        112 => break 'b112,
        114 => break 'b114,
        115 => break 'b115,
        117 => break 'b117,
        120 => break 'b120,
        122 => break 'b122,
        123 => break 'b123,
        126 => break 'b126,
        128 => break 'b128,
        129 => break 'b129,
        130 => break 'b130,
        131 => break 'b131,
        132 => break 'b132,
        135 => break 'b135,
        137 => break 'b137,
        138 => break 'b138,
        139 => break 'b139,
        140 => break 'b140,
        141 => break 'b141,
        143 => break 'b143,
        145 => break 'b145,
        147 => break 'b147,
        148 => break 'b148,
        149 => break 'b149,
        150 => break 'b150,
        151 => break 'b151,
        154 => break 'b154,
        156 => break 'b156,
        157 => break 'b157,
        158 => break 'b158,
        159 => break 'b159,
        160 => break 'b160,
        163 => break 'b163,
        166 => break 'b166,
        167 => break 'b167,
        168 => break 'b168,
        170 => break 'b170,
        171 => break 'b171,
        174 => break 'b174,
        177 => break 'b177,
        178 => break 'b178,
        179 => break 'b179,
        181 => break 'b181,
        182 => break 'b182,
        185 => break 'b185,
        188 => break 'b188,
        189 => break 'b189,
        190 => break 'b190,
        192 => break 'b192,
        193 => break 'b193,
        196 => break 'b196,
        198 => break 'b198,
        199 => break 'b199,
        200 => break 'b200,
        201 => break 'b201,
        202 => break 'b202,
        205 => break 'b205,
        207 => break 'b207,
        208 => break 'b208,
        209 => break 'b209,
        210 => break 'b210,
        211 => break 'b211,
        214 => break 'b214,
        216 => break 'b216,
        217 => break 'b217,
        218 => break 'b218,
        219 => break 'b219,
        220 => break 'b220,
        223 => break 'b223,
        225 => break 'b225,
        226 => break 'b226,
        227 => break 'b227,
        228 => break 'b228,
        229 => break 'b229,
        232 => break 'b232,
        235 => break 'b235,
        236 => break 'b236,
        237 => break 'b237,
        239 => break 'b239,
        240 => break 'b240,
        243 => break 'b243,
        246 => break 'b246,
        247 => break 'b247,
        248 => break 'b248,
        251 => break 'b251,
        254 => break 'b254,
        255 => break 'b255,
        256 => break 'b256,
        258 => break 'b258,
        259 => break 'b259,
        262 => break 'b262,
        264 => break 'b264,
        265 => break 'b265,
        268 => break 'b268,
        270 => break 'b270,
        271 => break 'b271,
        272 => break 'b272,
        273 => break 'b273,
        275 => break 'b275,
        278 => break 'b278,
        280 => break 'b280,
        281 => break 'b281,
        282 => break 'b282,
        283 => break 'b283,
        286 => break 'b286,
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
        301 => break 'b301,
        302 => break 'b302,
        305 => break 'b305,
        308 => break 'b308,
        309 => break 'b309,
        310 => break 'b310,
        312 => break 'b312,
        313 => break 'b313,
        316 => break 'b316,
        319 => break 'b319,
        320 => break 'b320,
        321 => break 'b321,
        323 => break 'b323,
        324 => break 'b324,
        327 => break 'b327,
        331 => break 'b331,
        332 => break 'b332,
        336 => break 'b336,
        340 => break 'b340,
        341 => break 'b341,
        342 => break 'b342,
        344 => break 'b344,
        345 => break 'b345,
        346 => break 'b346,
        347 => break 'b347,
        348 => break 'b348,
        349 => break 'b349,
        350 => break 'b350,
        351 => break 'b351,
        353 => break 'b353,
        354 => break 'b354,
        357 => break 'b357,
        359 => break 'b359,
        360 => break 'b360,
        363 => break 'b363,
        365 => break 'b365,
        366 => break 'b366,
        371 => break 'b371,
        375 => break 'b375,
        376 => break 'b376,
        377 => break 'b377,
        379 => break 'b379,
        382 => break 'b382,
        385 => break 'b385,
        387 => break 'b387,
        388 => break 'b388,
        391 => break 'b391,
        393 => break 'b393,
        394 => break 'b394,
        397 => break 'b397,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    return ctx.interpret_at(0);
    }
    return ctx.interpret_at(1);
    }
    return ctx.interpret_at(2);
    }
    match ctx.new_object(3, SymbolId(0)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(7), 3i64) { return CompiledExit::Destructors { ip: 5 }; }
    }
    if let Err(exit) = ctx.send_value(5, Reg(7)) { return exit; }
    if ctx.load_int(Reg(7), 4i64) { return CompiledExit::Destructors { ip: 7 }; }
    if let Err(exit) = ctx.send_value(7, Reg(7)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(7), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(9, Reg(0), Reg(7)) { return exit; }
    match ctx.new_object(10, SymbolId(1)) {
        Ok(11) => {}
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(11, Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(12, Reg(1), Reg(8)) { return exit; }
    match ctx.call_method_known(13, MethodSiteId(0), Reg(9), phera_aot_u0_f21::<G>) {
        Ok(14) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(14, Reg(1), NameId(7)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(15, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(16, Reg(9), phera_aot_u0_f21::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(17, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 19 }; }
    if let Err(exit) = ctx.load_const(19, Reg(9), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(20, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 22 }; }
    match ctx.call_method_known(22, MethodSiteId(1), Reg(9), phera_aot_u0_f21::<G>) {
        Ok(23) => {}
        Ok(26) => { break 'b26; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(23, Reg(1), NameId(7)) {
        Ok(24) => {}
        Ok(25) => { break 'b25; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(24, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(25, Reg(9), phera_aot_u0_f21::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(26, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 28 }; }
    if let Err(exit) = ctx.load_const(28, Reg(9), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(29, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 31 }; }
    if ctx.load_int(Reg(9), 100i64) { return CompiledExit::Destructors { ip: 32 }; }
    match ctx.call_method_known(32, MethodSiteId(2), Reg(9), phera_aot_u0_f22::<G>) {
        Ok(33) => {}
        Ok(37) => { break 'b37; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(33, Reg(1), NameId(8)) {
        Ok(34) => {}
        Ok(35) => { break 'b35; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(34, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(35, Reg(9)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(36, Reg(9), phera_aot_u0_f22::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(37, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 39 }; }
    if let Err(exit) = ctx.load_const(39, Reg(9), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(40, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 42 }; }
    if let Err(exit) = ctx.fetch_prop_at(42, (Reg(9), Reg(1)), PathId(0), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(43, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 45 }; }
    if let Err(exit) = ctx.load_const(45, Reg(9), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(46, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 48 }; }
    if ctx.load_int(Reg(10), 5i64) { return CompiledExit::Destructors { ip: 49 }; }
    match ctx.call_method_known(49, MethodSiteId(3), Reg(10), phera_aot_u0_f22::<G>) {
        Ok(50) => {}
        Ok(54) => { break 'b54; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(50, Reg(1), NameId(8)) {
        Ok(51) => {}
        Ok(52) => { break 'b52; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(51, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(52, Reg(10)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(53, Reg(10), phera_aot_u0_f22::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 55 }; }
    break 'b87;
    }
    if let Err(exit) = ctx.instance_of(56, Reg(10), Reg(9), SymbolId(2)) { return exit; }
    match ctx.is_truthy(57, Reg(10)) {
        Ok(true) => { break 'b59; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b86;
    }
    if let Err(exit) = ctx.assign_take(59, Reg(2), Reg(9)) { return exit; }
    if let Err(exit) = ctx.load_const(60, Reg(11), ConstId(2)) { return exit; }
    if let Err(exit) = ctx.echo(61, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 63 }; }
    match ctx.call_method_at(63, MethodSiteId(4), Reg(11)) {
        Ok(64) => {}
        Ok(66) => { break 'b66; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(64, Reg(2), NameId(10)) {
        Ok(65) => {}
        Ok(66) => { break 'b66; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(65, Reg(11)) { return exit; }
    }
    if let Err(exit) = ctx.echo(66, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 68 }; }
    if let Err(exit) = ctx.load_const(68, Reg(11), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.echo(69, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 71 }; }
    match ctx.call_method_at(71, MethodSiteId(5), Reg(11)) {
        Ok(72) => {}
        Ok(74) => { break 'b74; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(72, Reg(2), NameId(11)) {
        Ok(73) => {}
        Ok(74) => { break 'b74; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(73, Reg(11)) { return exit; }
    }
    if let Err(exit) = ctx.echo(74, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 76 }; }
    if let Err(exit) = ctx.load_const(76, Reg(11), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.echo(77, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 79 }; }
    if let Err(exit) = ctx.fetch_prop_at(79, (Reg(11), Reg(1)), PathId(1), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(80, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 82 }; }
    if let Err(exit) = ctx.load_const(82, Reg(11), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(83, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 85 }; }
    break 'b87;
    }
    return ctx.interpret_at(86);
    }
    match ctx.call_method_known(87, MethodSiteId(6), Reg(11), phera_aot_u0_f23::<G>) {
        Ok(88) => {}
        Ok(91) => { break 'b91; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(88, Reg(1), NameId(12)) {
        Ok(89) => {}
        Ok(90) => { break 'b90; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(89, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(90, Reg(11), phera_aot_u0_f23::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(91, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 93 }; }
    if let Err(exit) = ctx.load_const(93, Reg(11), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(94, Reg(11)) { return exit; }
    }
    if ctx.clear_reg(Reg(11)) { return CompiledExit::Destructors { ip: 96 }; }
    match ctx.call_method_known(96, MethodSiteId(7), Reg(11), phera_aot_u0_f24::<G>) {
        Ok(97) => {}
        Ok(100) => { break 'b100; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(97, Reg(1), NameId(13)) {
        Ok(98) => {}
        Ok(99) => { break 'b99; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(98, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(99, Reg(11), phera_aot_u0_f24::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(100, Reg(3), Reg(11)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(101, (Reg(12), Reg(3)), PathId(2), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(102, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 104 }; }
    if let Err(exit) = ctx.load_const(104, Reg(12), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(105, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 107 }; }
    if let Err(exit) = ctx.fetch_prop_at(107, (Reg(12), Reg(3)), PathId(3), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(108, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 110 }; }
    if let Err(exit) = ctx.load_const(110, Reg(12), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(111, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 113 }; }
    if let Err(exit) = ctx.fetch_prop_at(113, (Reg(12), Reg(3)), PathId(4), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(114, (Reg(13), Reg(12)), PathId(5), FetchMode::Read, false) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 116 }; }
    if let Err(exit) = ctx.echo(116, Reg(13)) { return exit; }
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 118 }; }
    if let Err(exit) = ctx.load_const(118, Reg(12), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(119, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 121 }; }
    if let Err(exit) = ctx.fetch_prop_at(121, (Reg(12), Reg(0)), PathId(6), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(122, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 124 }; }
    if let Err(exit) = ctx.load_const(124, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(125, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 127 }; }
    match ctx.call_method_known(127, MethodSiteId(8), Reg(12), phera_aot_u0_f25::<G>) {
        Ok(128) => {}
        Ok(131) => { break 'b131; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(128, Reg(1), NameId(17)) {
        Ok(129) => {}
        Ok(130) => { break 'b130; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(129, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(130, Reg(12), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(131, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 133 }; }
    if let Err(exit) = ctx.load_const(133, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(134, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 136 }; }
    match ctx.init_call(136, SymbolId(3)) {
        Ok(137) => {}
        Ok(138) => { break 'b138; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(137, Reg(12), ConstId(5)) { return exit; }
    }
    match ctx.call_method_known(138, MethodSiteId(9), Reg(12), phera_aot_u0_f27::<G>) {
        Ok(139) => {}
        Ok(143) => { break 'b143; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(139, Reg(1), NameId(18)) {
        Ok(140) => {}
        Ok(141) => { break 'b141; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(140, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(141, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(142, Reg(12), phera_aot_u0_f27::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(143, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared(144, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 146 }; }
    match ctx.call_method_known(146, MethodSiteId(10), Reg(12), phera_aot_u0_f28::<G>) {
        Ok(147) => {}
        Ok(150) => { break 'b150; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(147, Reg(1), NameId(19)) {
        Ok(148) => {}
        Ok(149) => { break 'b149; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(148, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(149, Reg(12), phera_aot_u0_f28::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(150, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 152 }; }
    if let Err(exit) = ctx.load_const(152, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(153, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 155 }; }
    match ctx.call_method_known(155, MethodSiteId(11), Reg(12), phera_aot_u0_f29::<G>) {
        Ok(156) => {}
        Ok(159) => { break 'b159; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(156, Reg(1), NameId(20)) {
        Ok(157) => {}
        Ok(158) => { break 'b158; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(157, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(158, Reg(12), phera_aot_u0_f29::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(159, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 161 }; }
    if let Err(exit) = ctx.load_const(161, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(162, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 164 }; }
    if ctx.load_int(Reg(12), 3i64) { return CompiledExit::Destructors { ip: 165 }; }
    if !G && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(12), &receiver, 2, phera_aot_u0_f30::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f30::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(165, Reg(12), value) { return exit; }
            break 'b170;
        }
    }
    match ctx.call_method_known(165, MethodSiteId(12), Reg(12), phera_aot_u0_f30::<G>) {
        Ok(166) => {}
        Ok(170) => { break 'b170; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(166, Reg(1), NameId(21)) {
        Ok(167) => {}
        Ok(168) => { break 'b168; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(167, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(168, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(169, Reg(12), phera_aot_u0_f30::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(170, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 172 }; }
    if let Err(exit) = ctx.load_const(172, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(173, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 175 }; }
    if ctx.load_int(Reg(12), 100i64) { return CompiledExit::Destructors { ip: 176 }; }
    match ctx.call_method_known(176, MethodSiteId(13), Reg(12), phera_aot_u0_f31::<G>) {
        Ok(177) => {}
        Ok(181) => { break 'b181; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(177, Reg(1), NameId(22)) {
        Ok(178) => {}
        Ok(179) => { break 'b179; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(178, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(179, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(180, Reg(12), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(181, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 183 }; }
    if let Err(exit) = ctx.load_const(183, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(184, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 186 }; }
    if ctx.load_int(Reg(12), 1i64) { return CompiledExit::Destructors { ip: 187 }; }
    match ctx.call_method_known(187, MethodSiteId(14), Reg(12), phera_aot_u0_f31::<G>) {
        Ok(188) => {}
        Ok(192) => { break 'b192; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(188, Reg(1), NameId(22)) {
        Ok(189) => {}
        Ok(190) => { break 'b190; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(189, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(190, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(191, Reg(12), phera_aot_u0_f31::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(192, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 194 }; }
    if let Err(exit) = ctx.load_const(194, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(195, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 197 }; }
    match ctx.call_method_known(197, MethodSiteId(15), Reg(12), phera_aot_u0_f32::<G>) {
        Ok(198) => {}
        Ok(201) => { break 'b201; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(198, Reg(1), NameId(23)) {
        Ok(199) => {}
        Ok(200) => { break 'b200; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(199, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(200, Reg(12), phera_aot_u0_f32::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(201, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 203 }; }
    if let Err(exit) = ctx.load_const(203, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(204, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 206 }; }
    match ctx.call_method_known(206, MethodSiteId(16), Reg(12), phera_aot_u0_f32::<G>) {
        Ok(207) => {}
        Ok(210) => { break 'b210; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(207, Reg(1), NameId(23)) {
        Ok(208) => {}
        Ok(209) => { break 'b209; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(208, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(209, Reg(12), phera_aot_u0_f32::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(210, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 212 }; }
    if let Err(exit) = ctx.load_const(212, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(213, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 215 }; }
    match ctx.call_method_known(215, MethodSiteId(17), Reg(12), phera_aot_u0_f33::<G>) {
        Ok(216) => {}
        Ok(219) => { break 'b219; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(216, Reg(1), NameId(24)) {
        Ok(217) => {}
        Ok(218) => { break 'b218; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(217, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(218, Reg(12), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(219, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 221 }; }
    if let Err(exit) = ctx.load_const(221, Reg(12), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(222, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 224 }; }
    match ctx.call_method_known(224, MethodSiteId(18), Reg(12), phera_aot_u0_f33::<G>) {
        Ok(225) => {}
        Ok(228) => { break 'b228; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(225, Reg(1), NameId(24)) {
        Ok(226) => {}
        Ok(227) => { break 'b227; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(226, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(227, Reg(12), phera_aot_u0_f33::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(228, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 230 }; }
    if let Err(exit) = ctx.load_const(230, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(231, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 233 }; }
    if ctx.load_int(Reg(12), 5i64) { return CompiledExit::Destructors { ip: 234 }; }
    if !G && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(1)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(19), &receiver, 2, phera_aot_u0_f34::<false>) else { direct::discard(receiver); break 'direct None };
            let Some(a0) = ctx.direct_copy(Reg(0)) else { direct::discard(receiver); break 'direct None };
            let Some(a1) = ctx.direct_copy(Reg(12)) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f34::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth, Some(&a0), Some(&a1));
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(234, Reg(12), value) { return exit; }
            break 'b239;
        }
    }
    match ctx.call_method_known(234, MethodSiteId(19), Reg(12), phera_aot_u0_f34::<G>) {
        Ok(235) => {}
        Ok(239) => { break 'b239; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(235, Reg(1), NameId(25)) {
        Ok(236) => {}
        Ok(237) => { break 'b237; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(236, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(237, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(238, Reg(12), phera_aot_u0_f34::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(239, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 241 }; }
    if let Err(exit) = ctx.load_const(241, Reg(12), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(242, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 244 }; }
    if let Err(exit) = ctx.load_const(244, Reg(23), ConstId(6)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(245, (Reg(24), Reg(0)), PathId(7), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.call_native_direct(246, SymbolId(4), (Reg(23), 2), Reg(12), CallResult::Used) { return exit; }
    }
    if let Err(exit) = ctx.echo(247, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 249 }; }
    if let Err(exit) = ctx.load_const(249, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(250, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 252 }; }
    if ctx.load_int(Reg(12), 9i64) { return CompiledExit::Destructors { ip: 253 }; }
    match ctx.call_method_known(253, MethodSiteId(20), Reg(12), phera_aot_u0_f35::<G>) {
        Ok(254) => {}
        Ok(258) => { break 'b258; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(254, Reg(1), NameId(27)) {
        Ok(255) => {}
        Ok(256) => { break 'b256; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(255, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(256, Reg(12)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(257, Reg(12), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(258, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 260 }; }
    if let Err(exit) = ctx.load_const(260, Reg(12), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(261, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 263 }; }
    if let Err(exit) = ctx.fetch_prop_at(263, (Reg(12), Reg(0)), PathId(8), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(264, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 266 }; }
    if let Err(exit) = ctx.load_const(266, Reg(12), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(267, Reg(12)) { return exit; }
    }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 269 }; }
    match ctx.call_method_known(269, MethodSiteId(21), Reg(13), phera_aot_u0_f36::<G>) {
        Ok(270) => {}
        Ok(273) => { break 'b273; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(270, Reg(1), NameId(28)) {
        Ok(271) => {}
        Ok(272) => { break 'b272; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(271, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(272, Reg(13), phera_aot_u0_f36::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(13)) { return CompiledExit::Destructors { ip: 274 }; }
    break 'b297;
    }
    if let Err(exit) = ctx.instance_of(275, Reg(13), Reg(12), SymbolId(2)) { return exit; }
    match ctx.is_truthy(276, Reg(13)) {
        Ok(true) => { break 'b278; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b296;
    }
    if let Err(exit) = ctx.assign_take(278, Reg(2), Reg(12)) { return exit; }
    match ctx.call_method_at(279, MethodSiteId(22), Reg(14)) {
        Ok(280) => {}
        Ok(282) => { break 'b282; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(280, Reg(2), NameId(10)) {
        Ok(281) => {}
        Ok(282) => { break 'b282; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(281, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(282, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 284 }; }
    if let Err(exit) = ctx.load_const(284, Reg(14), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(285, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 287 }; }
    match ctx.call_method_at(287, MethodSiteId(23), Reg(14)) {
        Ok(288) => {}
        Ok(290) => { break 'b290; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(288, Reg(2), NameId(29)) {
        Ok(289) => {}
        Ok(290) => { break 'b290; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(289, Reg(14)) { return exit; }
    }
    if let Err(exit) = ctx.echo(290, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 292 }; }
    if let Err(exit) = ctx.load_const(292, Reg(14), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(293, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 295 }; }
    break 'b297;
    }
    return ctx.interpret_at(296);
    }
    match ctx.call_method_known(297, MethodSiteId(24), Reg(14), phera_aot_u0_f38::<G>) {
        Ok(298) => {}
        Ok(301) => { break 'b301; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(298, Reg(1), NameId(30)) {
        Ok(299) => {}
        Ok(300) => { break 'b300; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(299, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(300, Reg(14), phera_aot_u0_f38::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(301, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 303 }; }
    if let Err(exit) = ctx.load_const(303, Reg(14), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(304, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 306 }; }
    if ctx.load_int(Reg(14), 5i64) { return CompiledExit::Destructors { ip: 307 }; }
    match ctx.call_method_known(307, MethodSiteId(25), Reg(14), phera_aot_u0_f38::<G>) {
        Ok(308) => {}
        Ok(312) => { break 'b312; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(308, Reg(1), NameId(30)) {
        Ok(309) => {}
        Ok(310) => { break 'b310; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(309, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(310, Reg(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(311, Reg(14), phera_aot_u0_f38::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(312, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 314 }; }
    if let Err(exit) = ctx.load_const(314, Reg(14), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(315, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 317 }; }
    if let Err(exit) = ctx.load_const(317, Reg(14), ConstId(7)) { return exit; }
    match ctx.call_method_known(318, MethodSiteId(26), Reg(14), phera_aot_u0_f38::<G>) {
        Ok(319) => {}
        Ok(323) => { break 'b323; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(319, Reg(1), NameId(30)) {
        Ok(320) => {}
        Ok(321) => { break 'b321; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(320, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(321, Reg(14)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(322, Reg(14), phera_aot_u0_f38::<G>) { return exit; }
    }
    if let Err(exit) = ctx.echo(323, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 325 }; }
    if let Err(exit) = ctx.load_const(325, Reg(14), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(326, Reg(14)) { return exit; }
    }
    if ctx.clear_reg(Reg(14)) { return CompiledExit::Destructors { ip: 328 }; }
    if ctx.load_int(Reg(14), 0i64) { return CompiledExit::Destructors { ip: 329 }; }
    if let Err(exit) = ctx.assign_reg(329, Reg(4), Reg(14)) { return exit; }
    match ctx.new_object(330, SymbolId(0)) {
        Ok(331) => {}
        Ok(332) => { break 'b332; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(15), 1i64) { return CompiledExit::Destructors { ip: 332 }; }
    }
    if let Err(exit) = ctx.send_value(332, Reg(15)) { return exit; }
    if ctx.load_int(Reg(15), 2i64) { return CompiledExit::Destructors { ip: 334 }; }
    if let Err(exit) = ctx.send_value(334, Reg(15)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(335, Reg(15), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(336, Reg(5), Reg(15)) { return exit; }
    if ctx.load_int(Reg(16), 0i64) { return CompiledExit::Destructors { ip: 338 }; }
    if let Err(exit) = ctx.assign_reg(338, Reg(6), Reg(16)) { return exit; }
    break 'b379;
    }
    match ctx.init_call(340, SymbolId(5)) {
        Ok(341) => {}
        Ok(342) => { break 'b342; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(341, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 343 }; }
    match ctx.call_method_known(343, MethodSiteId(27), Reg(17), phera_aot_u0_f21::<G>) {
        Ok(344) => {}
        Ok(347) => { break 'b347; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(344, Reg(1), NameId(7)) {
        Ok(345) => {}
        Ok(346) => { break 'b346; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(345, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(346, Reg(17), phera_aot_u0_f21::<G>) { return exit; }
    }
    match ctx.call_method_known(347, MethodSiteId(28), Reg(18), phera_aot_u0_f25::<G>) {
        Ok(348) => {}
        Ok(351) => { break 'b351; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(348, Reg(1), NameId(17)) {
        Ok(349) => {}
        Ok(350) => { break 'b350; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(349, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared_known(350, Reg(18), phera_aot_u0_f25::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(351, BinaryOp::Add, Reg(17), Reg(17), Reg(18)) { return exit; }
    match ctx.init_method_call(352, Reg(1), NameId(27)) {
        Ok(353) => {}
        Ok(354) => { break 'b354; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(353, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(354, BinaryOp::Modulo, Reg(18), Reg(6), 7i32) { return exit; }
    if let Err(exit) = ctx.send_value(355, Reg(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(356, Reg(18), phera_aot_u0_f35::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(357, BinaryOp::Add, Reg(17), Reg(17), Reg(18)) { return exit; }
    match ctx.init_method_call(358, Reg(1), NameId(30)) {
        Ok(359) => {}
        Ok(360) => { break 'b360; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(359, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(360, BinaryOp::Modulo, Reg(18), Reg(6), 3i32) { return exit; }
    if let Err(exit) = ctx.send_value(361, Reg(18)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(362, Reg(18), phera_aot_u0_f38::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(363, BinaryOp::Add, Reg(17), Reg(17), Reg(18)) { return exit; }
    match ctx.init_method_call(364, Reg(1), NameId(30)) {
        Ok(365) => {}
        Ok(366) => { break 'b366; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(365, Reg(5)) { return exit; }
    }
    if ctx.load_int(Reg(19), 4i64) { return CompiledExit::Destructors { ip: 367 }; }
    if let Err(exit) = ctx.binary_op(367, BinaryOp::Modulo, Reg(18), Reg(6), Reg(19)) { return exit; }
    if let Err(exit) = ctx.cast(368, CastKind::String, Reg(19), Reg(18)) { return exit; }
    if let Err(exit) = ctx.send_value(369, Reg(19)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(370, Reg(18), phera_aot_u0_f38::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(371, BinaryOp::Add, Reg(17), Reg(17), Reg(18)) { return exit; }
    if let Err(exit) = ctx.assign_op(372, BinaryOp::Add, (Reg(4), Reg(17)), false) { return exit; }
    if let Err(exit) = ctx.move_reg(373, Reg(18), Reg(4)) { return exit; }
    if let Err(exit) = ctx.clear_set(374, phera_bytecode::RegisterSet { first: Reg(17), others: 3 }) { return exit; }
    }
    match ctx.init_call(375, SymbolId(6)) {
        Ok(376) => {}
        Ok(377) => { break 'b377; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(376, Reg(17)) { return exit; }
    }
    if ctx.clear_reg(Reg(17)) { return CompiledExit::Destructors { ip: 378 }; }
    if let Err(exit) = ctx.inc_dec_local(378, IncDec::PostIncrement, Reg(20), Reg(6)) { return exit; }
    }
    match ctx.compare_int_branch(379, BinaryOp::Less, Reg(6), 300i32) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(340) { return exit; } state = 340; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if let Err(exit) = ctx.move_reg(380, Reg(21), Reg(4)) { return exit; }
    if let Err(exit) = ctx.echo(381, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 383 }; }
    if let Err(exit) = ctx.load_const(383, Reg(21), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(384, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 386 }; }
    if let Err(exit) = ctx.fetch_prop_at(386, (Reg(21), Reg(1)), PathId(9), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(387, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 389 }; }
    if let Err(exit) = ctx.load_const(389, Reg(21), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.echo(390, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 392 }; }
    if let Err(exit) = ctx.fetch_prop_at(392, (Reg(21), Reg(5)), PathId(10), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.echo(393, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 395 }; }
    if let Err(exit) = ctx.load_const(395, Reg(21), ConstId(0)) { return exit; }
    if let Err(exit) = ctx.echo(396, Reg(21)) { return exit; }
    }
    if ctx.clear_reg(Reg(21)) { return CompiledExit::Destructors { ip: 398 }; }
    if ctx.load_int(Reg(21), 1i64) { return CompiledExit::Destructors { ip: 399 }; }
    return ctx.return_at(399, Some(Reg(21)));
    }
}

// PHP: Point::__construct
pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F5.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f5::<G>(ctx, f, this.get(), called, depth, ctx.direct_copy(Reg(0)), ctx.direct_copy(Reg(1)));
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(8, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(0), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(0), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    }
    match ctx.receive_default(2, Reg(1), Target(4)) {
        Ok(3) => {}
        Ok(4) => { break 'b4; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_int(Reg(1), 0i64) { return CompiledExit::Destructors { ip: 4 }; }
    }
    if let Err(exit) = ctx.assign_path_from_local(4, PathId(0), Reg(0), Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(5, phera_bytecode::RegisterSet { first: Reg(2), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.assign_path_from_local(6, PathId(1), Reg(1), Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(7, phera_bytecode::RegisterSet { first: Reg(2), others: 1 }) { return exit; }
    }
    return ctx.return_at(8, None);
}

pub(crate) static RESTARTS_U0_F5: Restarts = Restarts::new();

// PHP: Point::__construct (direct form)
#[inline]
pub fn fast_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    if G || RESTARTS_U0_F5.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F5.give_up(); return None; }
    let value = fast_u0_f5_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F5.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f5_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<Value>, a1: Option<Value>) -> Option<Value> {
    let mut r0: Option<Value> = a0;
    if let Some(value) = r0.as_mut() { if !ctx.direct_param(f, 0, value) { return None; } }
    let mut r1: Option<Value> = a1;
    if let Some(value) = r1.as_mut() { if !ctx.direct_param(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    'b2: {
    if r0.is_some() { break 'b2; }
    { let value = Value::Int(0i64); direct::set(&mut r0, value); }
    }
    'b4: {
    if r1.is_some() { break 'b4; }
    { let value = Value::Int(0i64); direct::set(&mut r1, value); }
    }
    { let object = this?; let v0 = r0.as_ref()?; let v1 = r1.as_ref()?; let w0 = ctx.direct_prop_write(f, PathId(0), object, v0)?; let w1 = ctx.direct_prop_write(f, PathId(1), object, v1)?; direct::commit_prop(object, w0); direct::commit_prop(object, w1);
    direct::clear(&mut r2);
    direct::clear(&mut r3);
    }
    direct::clear(&mut r2);
    direct::clear(&mut r3);
    return Some(Value::Null);
    return None;
}

// PHP: Point::getX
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

// PHP: Point::getX (direct form)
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

// PHP: Point::getY
pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f7::<G>(ctx, f, this.get(), called, depth);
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

pub(crate) static RESTARTS_U0_F7: Restarts = Restarts::new();

// PHP: Point::getY (direct form)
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
    let mut r1: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Point::sum
pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let value = fast_u0_f8::<G>(ctx, f, this.get(), called, depth);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(4, value); }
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
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(1), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.fetch_prop_at(1, (Reg(3), Reg(0)), PathId(1), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(2, BinaryOp::Add, Reg(1), Reg(1), Reg(3)) { return exit; }
    return ctx.return_at(3, Some(Reg(1)));
    }
    return ctx.return_at(4, None);
}

pub(crate) static RESTARTS_U0_F8: Restarts = Restarts::new();

// PHP: Point::sum (direct form)
#[inline]
pub fn fast_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    if G || RESTARTS_U0_F8.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F8.give_up(); return None; }
    let value = fast_u0_f8_body::<G>(ctx, f, this, called, depth);
    RESTARTS_U0_F8.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f8_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32) -> Option<Value> {
    let mut r1: Option<Value> = None;
    let mut r3: Option<Value> = None;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r1, value); }
    { let value = ctx.direct_prop(f, PathId(1), this?)?; direct::set(&mut r3, value); }
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r3.as_ref()?)?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Walker::step
pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f21::<G>(ctx, resume); }
    'b32: {    'b30: {    'b26: {    'b25: {    'b24: {    'b20: {    'b19: {    'b18: {    'b17: {    'b16: {    'b15: {    'b14: {    'b12: {    'b9: {    'b6: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        9 => break 'b9,
        12 => break 'b12,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        24 => break 'b24,
        25 => break 'b25,
        26 => break 'b26,
        30 => break 'b30,
        32 => break 'b32,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(5), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(1, BinaryOp::Add, Reg(5), Reg(5), 1i32) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(2, (Reg(0), Reg(5)), PathId(1), true) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(3, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
    }
    match ctx.init_method_call(4, Reg(0), NameId(40)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(5, Reg(3), ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(6, Reg(4), ConstId(22)) { return exit; }
    if let Err(exit) = ctx.concat(7, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(8, (Reg(5), Reg(0)), PathId(2), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(9, Reg(3), Reg(3), Reg(5)) { return exit; }
    if let Err(exit) = ctx.send_value(10, Reg(3)) { return exit; }
    if let Err(exit) = ctx.call_prepared(11, Reg(3)) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 13 }; }
    if let Err(exit) = ctx.clear_set(13, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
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
            if let Err(exit) = ctx.direct_result(14, Reg(3), value) { return exit; }
            break 'b17;
        }
    }
    match ctx.call_method_known(14, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(15) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(15, Reg(0), NameId(41)) {
        Ok(16) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(16, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(17, Reg(4), value) { return exit; }
            break 'b20;
        }
    }
    match ctx.call_method_known(17, MethodSiteId(1), Reg(4), phera_aot_u0_f7::<G>) {
        Ok(18) => {}
        Ok(20) => { break 'b20; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(18, Reg(0), NameId(42)) {
        Ok(19) => {}
        Ok(20) => { break 'b20; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(19, Reg(4), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(20, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(21, Reg(1), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 23 }; }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(23, Reg(7), value) { return exit; }
            break 'b26;
        }
    }
    match ctx.call_method_known(23, MethodSiteId(2), Reg(7), phera_aot_u0_f8::<G>) {
        Ok(24) => {}
        Ok(26) => { break 'b26; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(24, Reg(0), NameId(4)) {
        Ok(25) => {}
        Ok(26) => { break 'b26; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(25, Reg(7), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(26, BinaryOp::Multiply, Reg(7), Reg(7), 2i32) { return exit; }
    if let Err(exit) = ctx.assign_reg(27, Reg(2), Reg(7)) { return exit; }
    if let Err(exit) = ctx.binary_op(28, BinaryOp::Add, Reg(9), Reg(1), Reg(2)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(29, (Reg(11), Reg(0)), PathId(3), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(30, BinaryOp::Add, Reg(9), Reg(9), Reg(11)) { return exit; }
    return ctx.return_at(31, Some(Reg(9)));
    }
    return ctx.return_at(32, None);
}

pub(crate) static RESTARTS_U0_F21: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F21: [u64; 1] = [0x1000];

// PHP: Walker::step (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut r9: Option<Value> = ctx.framed_take(Reg(9), &mut refs);
    let mut r11: Option<Value> = ctx.framed_take(Reg(11), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F21.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b12: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 12 => break 'b12, _ => return None, }
    at = 0;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r5, value); }
    at = 1;
    { let value = direct::binary(BinaryOp::Add, r5.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r5, value); }
    at = 2;
    { let object = this?; let v0 = r5.as_ref()?; ctx.direct_assign_prop(f, PathId(1), object, v0)?;
    }
    at = 3;
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    at = 4; return None;
    }
    at = 12;
    direct::clear(&mut r5);
    at = 13;
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    'b17: {
    at = 14;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b17;
    }
    'b20: {
    at = 17;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b20;
    }
    at = 20;
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    at = 21;
    { let value = direct::take(&mut r3)?; direct::set(&mut r1, value); }
    at = 22;
    direct::clear(&mut r4);
    'b26: {
    at = 23;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r7, value); }
    break 'b26;
    }
    at = 26;
    { let value = direct::binary(BinaryOp::Multiply, r7.as_ref()?, &Value::Int(2i64))?; direct::set(&mut r7, value); }
    at = 27;
    { let value = direct::copy(r7.as_ref()?); direct::set(&mut r2, value); }
    at = 28;
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r2.as_ref()?)?; direct::set(&mut r9, value); }
    at = 29;
    { let value = ctx.direct_prop(f, PathId(3), this?)?; direct::set(&mut r11, value); }
    at = 30;
    { let value = direct::binary(BinaryOp::Add, r9.as_ref()?, r11.as_ref()?)?; direct::set(&mut r9, value); }
    at = 31;
    { let mut value = direct::take(&mut r9)?; if !ctx.direct_return(f, &mut value) { r9 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F21.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    if let Some(value) = r9 { ctx.framed_put(Reg(9), value); }
    if let Some(value) = r11 { ctx.framed_put(Reg(11), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::risky
pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f22::<G>(ctx, resume); }
    'b30: {    'b28: {    'b27: {    'b26: {    'b25: {    'b24: {    'b23: {    'b22: {    'b16: {    'b15: {    'b13: {    'b10: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        13 => break 'b13,
        15 => break 'b15,
        16 => break 'b16,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        26 => break 'b26,
        27 => break 'b27,
        28 => break 'b28,
        30 => break 'b30,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if let Err(exit) = ctx.fetch_prop_at(0, (Reg(5), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(1, BinaryOp::Add, Reg(5), Reg(5), 10i32) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(2, (Reg(0), Reg(5)), PathId(1), true) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(3, phera_bytecode::RegisterSet { first: Reg(3), others: 1 }) { return exit; }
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
            if let Err(exit) = ctx.direct_result(4, Reg(3), value) { return exit; }
            break 'b7;
        }
    }
    match ctx.call_method_known(4, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(5) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(5, Reg(0), NameId(41)) {
        Ok(6) => {}
        Ok(7) => { break 'b7; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(6, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(7, Reg(4), value) { return exit; }
            break 'b10;
        }
    }
    match ctx.call_method_known(7, MethodSiteId(1), Reg(4), phera_aot_u0_f8::<G>) {
        Ok(8) => {}
        Ok(10) => { break 'b10; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(8, Reg(0), NameId(4)) {
        Ok(9) => {}
        Ok(10) => { break 'b10; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(9, Reg(4), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(10, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(11, Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.clear_set(12, phera_bytecode::RegisterSet { first: Reg(4), others: 1 }) { return exit; }
    }
    match ctx.compare_branch(13, BinaryOp::Greater, Reg(2), Reg(1)) {
        Ok(false) => { break 'b25; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    match ctx.new_object(14, SymbolId(2)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(15, Reg(7), ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(16, Reg(8), ConstId(23)) { return exit; }
    if let Err(exit) = ctx.concat(17, Reg(7), Reg(7), Reg(8)) { return exit; }
    if let Err(exit) = ctx.move_reg(18, Reg(8), Reg(2)) { return exit; }
    if let Err(exit) = ctx.concat(19, Reg(7), Reg(7), Reg(8)) { return exit; }
    if let Err(exit) = ctx.send_value(20, Reg(7)) { return exit; }
    if let Err(exit) = ctx.call_prepared(21, Reg(7)) { return exit; }
    }
    return ctx.interpret_at(22);
    }
    if let Err(exit) = ctx.clear_set(23, phera_bytecode::RegisterSet { first: Reg(7), others: 1 }) { return exit; }
    }
    break 'b25;
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(25, Reg(8), value) { return exit; }
            break 'b28;
        }
    }
    match ctx.call_method_known(25, MethodSiteId(2), Reg(8), phera_aot_u0_f7::<G>) {
        Ok(26) => {}
        Ok(28) => { break 'b28; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(26, Reg(0), NameId(42)) {
        Ok(27) => {}
        Ok(28) => { break 'b28; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(27, Reg(8), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(28, BinaryOp::Add, Reg(7), Reg(2), Reg(8)) { return exit; }
    return ctx.return_at(29, Some(Reg(7)));
    }
    return ctx.return_at(30, None);
}

pub(crate) static RESTARTS_U0_F22: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F22: [u64; 1] = [0x400000];

// PHP: Walker::risky (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F22.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b25: {
    'b22: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 22 => break 'b22, _ => return None, }
    at = 0;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r5, value); }
    at = 1;
    { let value = direct::binary(BinaryOp::Add, r5.as_ref()?, &Value::Int(10i64))?; direct::set(&mut r5, value); }
    at = 2;
    { let object = this?; let v0 = r5.as_ref()?; ctx.direct_assign_prop(f, PathId(1), object, v0)?;
    }
    at = 3;
    direct::clear(&mut r3);
    direct::clear(&mut r4);
    'b7: {
    at = 4;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b7;
    }
    'b10: {
    at = 7;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b10;
    }
    at = 10;
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    at = 11;
    { let value = direct::take(&mut r3)?; direct::set(&mut r2, value); }
    at = 12;
    direct::clear(&mut r4);
    direct::clear(&mut r5);
    at = 13;
    if !direct::holds(BinaryOp::Greater, r2.as_ref()?, r1.as_ref()?)? { break 'b25; }
    at = 14; return None;
    }
    at = 2147483670; return None;
    }
    'b28: {
    at = 25;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r8, value); }
    break 'b28;
    }
    at = 28;
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r8.as_ref()?)?; direct::set(&mut r7, value); }
    at = 29;
    { let mut value = direct::take(&mut r7)?; if !ctx.direct_return(f, &mut value) { r7 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F22.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::deep
pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f23::<G>(ctx, resume); }
    'b19: {    'b16: {    'b15: {    'b14: {    'b10: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        10 => break 'b10,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        19 => break 'b19,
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
            if let Err(exit) = ctx.direct_result(0, Reg(3), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(4), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(4), phera_aot_u0_f7::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(42)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(4), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.call_direct(9, FunctionId(11), (Reg(10), 0), false, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(10, Reg(2), Reg(5)) { return exit; }
    if let Err(exit) = ctx.load_const(11, Reg(7), ConstId(24)) { return exit; }
    if let Err(exit) = ctx.concat(12, Reg(6), Reg(2), Reg(7)) { return exit; }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(13, Reg(8), value) { return exit; }
            break 'b16;
        }
    }
    match ctx.call_method_known(13, MethodSiteId(2), Reg(8), phera_aot_u0_f8::<G>) {
        Ok(14) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(14, Reg(0), NameId(4)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(8), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(16, BinaryOp::Add, Reg(7), Reg(1), Reg(8)) { return exit; }
    if let Err(exit) = ctx.concat(17, Reg(6), Reg(6), Reg(7)) { return exit; }
    return ctx.return_at(18, Some(Reg(6)));
    }
    return ctx.return_at(19, None);
}

pub(crate) static RESTARTS_U0_F23: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F23: [u64; 1] = [0x400];

// PHP: Walker::deep (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F23.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b10: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 10 => break 'b10, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    at = 7;
    { let value = direct::take(&mut r3)?; direct::set(&mut r1, value); }
    at = 8;
    direct::clear(&mut r4);
    at = 2147483657; return None;
    }
    at = 10;
    { let value = direct::take(&mut r5)?; direct::set(&mut r2, value); }
    at = 11;
    { let value = ctx.direct_const(f, ConstId(24))?; direct::set(&mut r7, value); }
    at = 12;
    { let value = direct::binary(BinaryOp::Concat, r2.as_ref()?, r7.as_ref()?)?; direct::set(&mut r6, value); }
    'b16: {
    at = 13;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r8, value); }
    break 'b16;
    }
    at = 16;
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r8.as_ref()?)?; direct::set(&mut r7, value); }
    at = 17;
    { let value = direct::binary(BinaryOp::Concat, r6.as_ref()?, r7.as_ref()?)?; direct::set(&mut r6, value); }
    at = 18;
    { let mut value = direct::take(&mut r6)?; if !ctx.direct_return(f, &mut value) { r6 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F23.tally(true);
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
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::copyAndMove
pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f24::<G>(ctx, resume); }
    'b36: {    'b35: {    'b34: {    'b32: {    'b30: {    'b27: {    'b26: {    'b25: {    'b23: {    'b22: {    'b21: {    'b20: {    'b18: {    'b16: {    'b15: {    'b14: {    'b11: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        11 => break 'b11,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        18 => break 'b18,
        20 => break 'b20,
        21 => break 'b21,
        22 => break 'b22,
        23 => break 'b23,
        25 => break 'b25,
        26 => break 'b26,
        27 => break 'b27,
        30 => break 'b30,
        32 => break 'b32,
        34 => break 'b34,
        35 => break 'b35,
        36 => break 'b36,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(0), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(0, Reg(4), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(4), phera_aot_u0_f8::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(4)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(4), phera_aot_u0_f8::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(5), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(5), phera_aot_u0_f6::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(41)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(5), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(4)) { return exit; }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.move_reg(9, Reg(6), Reg(0)) { return exit; }
    if let Err(exit) = ctx.clone_object(10, Reg(7), Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(11, Reg(2), Reg(7)) { return exit; }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 13 }; }
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(13, Reg(8), value) { return exit; }
            break 'b16;
        }
    }
    match ctx.call_method_known(13, MethodSiteId(2), Reg(8), phera_aot_u0_f6::<G>) {
        Ok(14) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(14, Reg(2), NameId(41)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(8), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(16, BinaryOp::Add, Reg(8), Reg(8), Reg(1)) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(17, (Reg(2), Reg(8)), PathId(0), false) { return exit; }
    }
    if ctx.clear_reg(Reg(8)) { return CompiledExit::Destructors { ip: 19 }; }
    match ctx.new_object(19, SymbolId(0)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(2)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(20, Reg(8), value) { return exit; }
            break 'b23;
        }
    }
    match ctx.call_method_known(20, MethodSiteId(3), Reg(8), phera_aot_u0_f6::<G>) {
        Ok(21) => {}
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(21, Reg(2), NameId(41)) {
        Ok(22) => {}
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(22, Reg(8), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(23, Reg(8)) { return exit; }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(24, Reg(8), value) { return exit; }
            break 'b27;
        }
    }
    match ctx.call_method_known(24, MethodSiteId(4), Reg(8), phera_aot_u0_f7::<G>) {
        Ok(25) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(25, Reg(0), NameId(42)) {
        Ok(26) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(26, Reg(8), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(27, BinaryOp::Add, Reg(8), Reg(8), 1i32) { return exit; }
    if let Err(exit) = ctx.send_value(28, Reg(8)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(29, Reg(8), phera_aot_u0_f5::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(30, Reg(3), Reg(8)) { return exit; }
    if let Err(exit) = ctx.assign_path_from_local(31, PathId(1), Reg(2), Reg(10)) { return exit; }
    }
    if ctx.clear_reg(Reg(10)) { return CompiledExit::Destructors { ip: 33 }; }
    if let Err(exit) = ctx.assign_path_from_local(33, PathId(2), Reg(3), Reg(11)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(34, phera_bytecode::RegisterSet { first: Reg(10), others: 1 }) { return exit; }
    }
    return ctx.return_at(35, Some(Reg(3)));
    }
    return ctx.return_at(36, None);
}

pub(crate) static RESTARTS_U0_F24: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F24: [u64; 1] = [0x40000800];

// PHP: Walker::copyAndMove (framed body)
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
    let mut r3: Option<Value> = ctx.framed_take(Reg(3), &mut refs);
    let mut r4: Option<Value> = ctx.framed_take(Reg(4), &mut refs);
    let mut r5: Option<Value> = ctx.framed_take(Reg(5), &mut refs);
    let mut r6: Option<Value> = ctx.framed_take(Reg(6), &mut refs);
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut r10: Option<Value> = ctx.framed_take(Reg(10), &mut refs);
    let mut r11: Option<Value> = ctx.framed_take(Reg(11), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F24.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b30: {
    'b11: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 11 => break 'b11, 30 => break 'b30, _ => return None, }
    at = 0;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r5, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 7;
    { let value = direct::take(&mut r4)?; direct::set(&mut r1, value); }
    at = 8;
    direct::clear(&mut r5);
    at = 9;
    { let value = direct::copy(r0.as_ref()?); direct::set(&mut r6, value); }
    at = 2147483658; return None;
    }
    at = 11;
    { let value = direct::take(&mut r7)?; direct::set(&mut r2, value); }
    at = 12;
    direct::clear(&mut r6);
    'b16: {
    at = 13;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r2.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r8, value); }
    break 'b16;
    }
    at = 16;
    { let value = direct::binary(BinaryOp::Add, r8.as_ref()?, r1.as_ref()?)?; direct::set(&mut r8, value); }
    at = 17;
    { let object = r2.as_ref()?; let v0 = r8.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    at = 18;
    direct::clear(&mut r8);
    at = 19; return None;
    }
    at = 30;
    { let value = direct::take(&mut r8)?; direct::set(&mut r3, value); }
    at = 31;
    { let object = r3.as_ref()?; let v0 = r2.as_ref()?; ctx.direct_assign_prop(f, PathId(1), object, v0)?;
    }
    at = 32;
    direct::clear(&mut r10);
    at = 33;
    { let object = this?; let v0 = r3.as_ref()?; ctx.direct_assign_prop(f, PathId(2), object, v0)?;
    }
    at = 34;
    direct::clear(&mut r10);
    direct::clear(&mut r11);
    at = 35;
    { let mut value = direct::take(&mut r3)?; if !ctx.direct_return(f, &mut value) { r3 = Some(value); return None; } return Some(value); }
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
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r6 { ctx.framed_put(Reg(6), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    if let Some(value) = r10 { ctx.framed_put(Reg(10), value); }
    if let Some(value) = r11 { ctx.framed_put(Reg(11), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::viaClosure
pub fn phera_aot_u0_f25<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    'b25: {    'b23: {    'b22: {    'b21: {    'b19: {    'b17: {    'b16: {    'b15: {    'b14: {    'b11: {    'b10: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        17 => break 'b17,
        19 => break 'b19,
        21 => break 'b21,
        22 => break 'b22,
        23 => break 'b23,
        25 => break 'b25,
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
            if let Err(exit) = ctx.direct_result(0, Reg(3), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(4), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(4), phera_aot_u0_f8::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(4), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    return ctx.interpret_at(9);
    }
    return ctx.interpret_at(10);
    }
    if let Err(exit) = ctx.assign_take(11, Reg(2), Reg(5)) { return exit; }
    if let Err(exit) = ctx.move_reg(12, Reg(6), Reg(2)) { return exit; }
    match ctx.init_dynamic_call(13, Reg(6)) {
        Ok(14) => {}
        Ok(15) => { break 'b15; }
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(14, Reg(7), value) { return exit; }
            break 'b17;
        }
    }
    match ctx.call_method_known(14, MethodSiteId(2), Reg(7), phera_aot_u0_f7::<G>) {
        Ok(15) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(15, Reg(0), NameId(42)) {
        Ok(16) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(16, Reg(7), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(17, Reg(7)) { return exit; }
    if let Err(exit) = ctx.call_prepared(18, Reg(7)) { return exit; }
    }
    if ctx.clear_reg(Reg(6)) { return CompiledExit::Destructors { ip: 20 }; }
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(20, Reg(8), value) { return exit; }
            break 'b23;
        }
    }
    match ctx.call_method_known(20, MethodSiteId(3), Reg(8), phera_aot_u0_f6::<G>) {
        Ok(21) => {}
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(21, Reg(0), NameId(41)) {
        Ok(22) => {}
        Ok(23) => { break 'b23; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(22, Reg(8), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(23, BinaryOp::Add, Reg(7), Reg(7), Reg(8)) { return exit; }
    return ctx.return_at(24, Some(Reg(7)));
    }
    return ctx.return_at(25, None);
}

// PHP: Walker::dynamic
pub fn phera_aot_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f27::<G>(ctx, resume); }
    'b24: {    'b22: {    'b21: {    'b20: {    'b19: {    'b18: {    'b17: {    'b16: {    'b15: {    'b14: {    'b12: {    'b11: {    'b9: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        11 => break 'b11,
        12 => break 'b12,
        14 => break 'b14,
        15 => break 'b15,
        16 => break 'b16,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        22 => break 'b22,
        24 => break 'b24,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.new_object(0, SymbolId(9)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(1, Reg(3)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(2, Reg(2), Reg(3)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(3, Reg(4), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(0), Reg(4), phera_aot_u0_f6::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(41)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(4), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(6, Reg(5), value) { return exit; }
            break 'b9;
        }
    }
    match ctx.call_method_known(6, MethodSiteId(1), Reg(5), phera_aot_u0_f8::<G>) {
        Ok(7) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(7, Reg(0), NameId(4)) {
        Ok(8) => {}
        Ok(9) => { break 'b9; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(8, Reg(5), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(9, BinaryOp::Add, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_prop_at(10, (Reg(2), Reg(4)), PathId(0), false) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(11, phera_bytecode::RegisterSet { first: Reg(4), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(12, Reg(4), Reg(1)) { return exit; }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(13, Reg(5), value) { return exit; }
            break 'b16;
        }
    }
    match ctx.call_method_known(13, MethodSiteId(2), Reg(5), phera_aot_u0_f7::<G>) {
        Ok(14) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(14, Reg(0), NameId(42)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(5), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_path(16, PathId(1), Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(17, phera_bytecode::RegisterSet { first: Reg(4), others: 1 }) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(18, Reg(4), value) { return exit; }
            break 'b21;
        }
    }
    match ctx.call_method_known(18, MethodSiteId(3), Reg(4), phera_aot_u0_f8::<G>) {
        Ok(19) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(19, Reg(0), NameId(4)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(20, Reg(4), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_prop_at(21, (Reg(2), Reg(4)), PathId(2), false) { return exit; }
    }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 23 }; }
    return ctx.return_at(23, Some(Reg(2)));
    }
    return ctx.return_at(24, None);
}

pub(crate) static RESTARTS_U0_F27: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F27: [u64; 1] = [0x20004];

// PHP: Walker::dynamic (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f27<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F27.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b17: {
    'b2: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 2 => break 'b2, 17 => break 'b17, _ => return None, }
    at = 0; return None;
    }
    at = 2;
    { let value = direct::take(&mut r3)?; direct::set(&mut r2, value); }
    'b6: {
    at = 3;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b6;
    }
    'b9: {
    at = 6;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r5, value); }
    break 'b9;
    }
    at = 9;
    { let value = direct::binary(BinaryOp::Add, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 10;
    { let object = r2.as_ref()?; let v0 = r4.as_ref()?; ctx.direct_assign_prop(f, PathId(0), object, v0)?;
    }
    at = 11;
    direct::clear(&mut r4);
    direct::clear(&mut r5);
    at = 12;
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r4, value); }
    'b16: {
    at = 13;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r5, value); }
    break 'b16;
    }
    at = 2147483664; return None;
    }
    at = 17;
    direct::clear(&mut r4);
    direct::clear(&mut r5);
    'b21: {
    at = 18;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(3), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b21;
    }
    at = 21;
    { let object = r2.as_ref()?; let v0 = r4.as_ref()?; ctx.direct_assign_prop(f, PathId(2), object, v0)?;
    }
    at = 22;
    direct::clear(&mut r4);
    at = 23;
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { r2 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F27.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::argsOf
pub fn phera_aot_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f28::<G>(ctx, resume); }
    'b27: {    'b25: {    'b24: {    'b23: {    'b22: {    'b18: {    'b14: {    'b13: {    'b12: {    'b11: {    'b10: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        18 => break 'b18,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        27 => break 'b27,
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
            if let Err(exit) = ctx.direct_result(0, Reg(2), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(2), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(2), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(3), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(3), phera_aot_u0_f8::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(3), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(2)) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 9 }; }
    match ctx.init_call(9, SymbolId(10)) {
        Ok(10) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(10, Reg(1)) { return exit; }
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(11, Reg(4), value) { return exit; }
            break 'b14;
        }
    }
    match ctx.call_method_known(11, MethodSiteId(2), Reg(4), phera_aot_u0_f7::<G>) {
        Ok(12) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(12, Reg(0), NameId(42)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(13, Reg(4), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.send_value(14, Reg(4)) { return exit; }
    if ctx.load_int(Reg(4), 7i64) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.send_value(16, Reg(4)) { return exit; }
    if let Err(exit) = ctx.call_prepared(17, Reg(4)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(18, Reg(5), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(19, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.move_reg(20, Reg(7), Reg(1)) { return exit; }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(21, Reg(8), value) { return exit; }
            break 'b24;
        }
    }
    match ctx.call_method_known(21, MethodSiteId(3), Reg(8), phera_aot_u0_f7::<G>) {
        Ok(22) => {}
        Ok(24) => { break 'b24; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(22, Reg(0), NameId(42)) {
        Ok(23) => {}
        Ok(24) => { break 'b24; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(23, Reg(8), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.call_direct(24, FunctionId(13), (Reg(7), 2), false, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.concat(25, Reg(4), Reg(4), Reg(5)) { return exit; }
    return ctx.return_at(26, Some(Reg(4)));
    }
    return ctx.return_at(27, None);
}

pub(crate) static RESTARTS_U0_F28: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F28: [u64; 1] = [0x2040000];

// PHP: Walker::argsOf (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f28<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F28.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b25: {
    'b18: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 18 => break 'b18, 25 => break 'b25, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    at = 7;
    { let value = direct::take(&mut r2)?; direct::set(&mut r1, value); }
    at = 8;
    direct::clear(&mut r3);
    at = 9; return None;
    }
    at = 18;
    { let value = ctx.direct_const(f, ConstId(1))?; direct::set(&mut r5, value); }
    at = 19;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 20;
    { let value = direct::copy(r1.as_ref()?); direct::set(&mut r7, value); }
    'b24: {
    at = 21;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(3), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r8, value); }
    break 'b24;
    }
    at = 2147483672; return None;
    }
    at = 25;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 26;
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { r4 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F28.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::withDestructor
pub fn phera_aot_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f29::<G>(ctx, resume); }
    'b32: {    'b30: {    'b29: {    'b28: {    'b26: {    'b24: {    'b21: {    'b20: {    'b19: {    'b16: {    'b11: {    'b10: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        16 => break 'b16,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        24 => break 'b24,
        26 => break 'b26,
        28 => break 'b28,
        29 => break 'b29,
        30 => break 'b30,
        32 => break 'b32,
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
            if let Err(exit) = ctx.direct_result(0, Reg(4), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(4), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(4), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(5), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(5), phera_aot_u0_f8::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(5), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(4)) { return exit; }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 9 }; }
    match ctx.new_object(9, SymbolId(12)) {
        Ok(10) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(10, Reg(6), ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(11, Reg(7), ConstId(25)) { return exit; }
    if let Err(exit) = ctx.concat(12, Reg(6), Reg(6), Reg(7)) { return exit; }
    if let Err(exit) = ctx.concat(13, Reg(6), Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(14, Reg(6)) { return exit; }
    if let Err(exit) = ctx.call_prepared(15, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(16, Reg(2), Reg(6)) { return exit; }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 18 }; }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(18, Reg(8), value) { return exit; }
            break 'b21;
        }
    }
    match ctx.call_method_known(18, MethodSiteId(2), Reg(8), phera_aot_u0_f7::<G>) {
        Ok(19) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(19, Reg(0), NameId(42)) {
        Ok(20) => {}
        Ok(21) => { break 'b21; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(20, Reg(8), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(21, BinaryOp::Add, Reg(8), Reg(8), Reg(1)) { return exit; }
    if let Err(exit) = ctx.assign_take(22, Reg(3), Reg(8)) { return exit; }
    if let Err(exit) = ctx.unset_path(23, PathId(0)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(24, Reg(9), ConstId(26)) { return exit; }
    if let Err(exit) = ctx.echo(25, Reg(9)) { return exit; }
    }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 27 }; }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(27, Reg(10), value) { return exit; }
            break 'b30;
        }
    }
    match ctx.call_method_known(27, MethodSiteId(3), Reg(10), phera_aot_u0_f8::<G>) {
        Ok(28) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(28, Reg(0), NameId(4)) {
        Ok(29) => {}
        Ok(30) => { break 'b30; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(29, Reg(10), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(30, BinaryOp::Add, Reg(9), Reg(3), Reg(10)) { return exit; }
    return ctx.return_at(31, Some(Reg(9)));
    }
    return ctx.return_at(32, None);
}

pub(crate) static RESTARTS_U0_F29: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F29: [u64; 1] = [0x5010000];

// PHP: Walker::withDestructor (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f29<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut r9: Option<Value> = ctx.framed_take(Reg(9), &mut refs);
    let mut r10: Option<Value> = ctx.framed_take(Reg(10), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F29.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b26: {
    'b24: {
    'b16: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 16 => break 'b16, 24 => break 'b24, 26 => break 'b26, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r5, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 7;
    { let value = direct::take(&mut r4)?; direct::set(&mut r1, value); }
    at = 8;
    direct::clear(&mut r5);
    at = 9; return None;
    }
    at = 16;
    { let value = direct::take(&mut r6)?; direct::set(&mut r2, value); }
    at = 17;
    direct::clear(&mut r7);
    'b21: {
    at = 18;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r8, value); }
    break 'b21;
    }
    at = 21;
    { let value = direct::binary(BinaryOp::Add, r8.as_ref()?, r1.as_ref()?)?; direct::set(&mut r8, value); }
    at = 22;
    { let value = direct::take(&mut r8)?; direct::set(&mut r3, value); }
    at = 2147483671; return None;
    }
    at = 24;
    { let value = ctx.direct_const(f, ConstId(26))?; direct::set(&mut r9, value); }
    at = 2147483673; return None;
    }
    at = 26;
    direct::clear(&mut r9);
    'b30: {
    at = 27;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(3), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r10, value); }
    break 'b30;
    }
    at = 30;
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r10.as_ref()?)?; direct::set(&mut r9, value); }
    at = 31;
    { let mut value = direct::take(&mut r9)?; if !ctx.direct_return(f, &mut value) { r9 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F29.tally(true);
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
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    if let Some(value) = r9 { ctx.framed_put(Reg(9), value); }
    if let Some(value) = r10 { ctx.framed_put(Reg(10), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::loop
pub fn phera_aot_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F30.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f30::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(27, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    let mut state = resume;
    'dispatch: loop {
    'b27: {    'b25: {    'b24: {    'b23: {    'b21: {    'b20: {    'b19: {    'b14: {    'b13: {    'b8: {    'b7: {    'b6: {    'b5: {    'b0: {
    match state {
        0 => break 'b0,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        13 => break 'b13,
        14 => break 'b14,
        19 => break 'b19,
        20 => break 'b20,
        21 => break 'b21,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        27 => break 'b27,
        _ => return CompiledExit::Interpret { ip: state },
    }
    }
    if ctx.load_int(Reg(4), 0i64) { return CompiledExit::Destructors { ip: 1 }; }
    if let Err(exit) = ctx.assign_reg(1, Reg(2), Reg(4)) { return exit; }
    if ctx.load_int(Reg(5), 0i64) { return CompiledExit::Destructors { ip: 3 }; }
    if let Err(exit) = ctx.assign_reg(3, Reg(3), Reg(5)) { return exit; }
    break 'b21;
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
            if let Err(exit) = ctx.direct_result(5, Reg(7), value) { return exit; }
            break 'b8;
        }
    }
    match ctx.call_method_known(5, MethodSiteId(0), Reg(7), phera_aot_u0_f6::<G>) {
        Ok(6) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(6, Reg(0), NameId(41)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(7, Reg(7), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(8, BinaryOp::Add, Reg(6), Reg(2), Reg(7)) { return exit; }
    if let Err(exit) = ctx.binary_op(9, BinaryOp::Add, Reg(6), Reg(6), Reg(3)) { return exit; }
    if let Err(exit) = ctx.assign_take(10, Reg(2), Reg(6)) { return exit; }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 12 }; }
    match ctx.init_method_call(12, Reg(0), NameId(40)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(13, Reg(6), ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(14, Reg(7), ConstId(27)) { return exit; }
    if let Err(exit) = ctx.concat(15, Reg(6), Reg(6), Reg(7)) { return exit; }
    if let Err(exit) = ctx.concat(16, Reg(6), Reg(6), Reg(3)) { return exit; }
    if let Err(exit) = ctx.send_value(17, Reg(6)) { return exit; }
    if let Err(exit) = ctx.call_prepared(18, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(19, phera_bytecode::RegisterSet { first: Reg(6), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.inc_dec_local(20, IncDec::PostIncrement, Reg(6), Reg(3)) { return exit; }
    }
    match ctx.compare_branch(21, BinaryOp::Less, Reg(3), Reg(1)) {
        Ok(true) => { if let Some(exit) = ctx.check_yield(5) { return exit; } state = 5; continue 'dispatch; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(22, Reg(9), value) { return exit; }
            break 'b25;
        }
    }
    match ctx.call_method_known(22, MethodSiteId(1), Reg(9), phera_aot_u0_f8::<G>) {
        Ok(23) => {}
        Ok(25) => { break 'b25; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(23, Reg(0), NameId(4)) {
        Ok(24) => {}
        Ok(25) => { break 'b25; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(24, Reg(9), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(25, BinaryOp::Add, Reg(8), Reg(2), Reg(9)) { return exit; }
    return ctx.return_at(26, Some(Reg(8)));
    }
    return ctx.return_at(27, None);
    }
}

pub(crate) static RESTARTS_U0_F30: Restarts = Restarts::new();

// PHP: Walker::loop (direct form)
#[inline]
pub fn fast_u0_f30<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F30.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F30.give_up(); return None; }
    let value = fast_u0_f30_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F30.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f30_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    let mut r5: Option<Value> = None;
    let mut r8: Option<Value> = None;
    let mut r9: Option<Value> = None;
    { let value = Value::Int(0i64); direct::set(&mut r4, value); }
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r2, value); }
    { let value = Value::Int(0i64); direct::set(&mut r5, value); }
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r3, value); }
    'b21: {
    break 'b21;
    }
    if direct::holds(BinaryOp::Less, r3.as_ref()?, r1?)? { return None; }
    'b25: {
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r9, value); }
    break 'b25;
    }
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r9.as_ref()?)?; direct::set(&mut r8, value); }
    { let mut value = direct::take(&mut r8)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Walker::guarded
pub fn phera_aot_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f31::<G>(ctx, resume); }
    'b55: {    'b53: {    'b48: {    'b47: {    'b46: {    'b43: {    'b42: {    'b38: {    'b37: {    'b36: {    'b32: {    'b31: {    'b30: {    'b27: {    'b24: {    'b16: {    'b13: {    'b12: {    'b11: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        16 => break 'b16,
        24 => break 'b24,
        27 => break 'b27,
        30 => break 'b30,
        31 => break 'b31,
        32 => break 'b32,
        36 => break 'b36,
        37 => break 'b37,
        38 => break 'b38,
        42 => break 'b42,
        43 => break 'b43,
        46 => break 'b46,
        47 => break 'b47,
        48 => break 'b48,
        53 => break 'b53,
        55 => break 'b55,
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
            if let Err(exit) = ctx.direct_result(0, Reg(6), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(6), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(6), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(7), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(7), phera_aot_u0_f8::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(7), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(6), Reg(6), Reg(7)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(2), Reg(6)) { return exit; }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.fetch_this(9, Reg(9)) { return exit; }
    match ctx.call_method_known(10, MethodSiteId(2), Reg(10), phera_aot_u0_f22::<G>) {
        Ok(11) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(11, Reg(9), NameId(8)) {
        Ok(12) => {}
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(12, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_local(13, Reg(1)) { return exit; }
    if ctx.clear_reg(Reg(9)) { return CompiledExit::Destructors { ip: 15 }; }
    if let Err(exit) = ctx.call_prepared_known(15, Reg(10), phera_aot_u0_f22::<G>) { return exit; }
    }
    if let Err(exit) = ctx.assign_take(16, Reg(3), Reg(10)) { return exit; }
    if let Err(exit) = ctx.load_const(17, Reg(11), ConstId(10)) { return exit; }
    if let Err(exit) = ctx.load_const(18, Reg(12), ConstId(28)) { return exit; }
    if let Err(exit) = ctx.concat(19, Reg(11), Reg(11), Reg(12)) { return exit; }
    if let Err(exit) = ctx.concat(20, Reg(11), Reg(11), Reg(3)) { return exit; }
    if let Err(exit) = ctx.assign_take(21, Reg(4), Reg(11)) { return exit; }
    if ctx.clear_reg(Reg(12)) { return CompiledExit::Destructors { ip: 23 }; }
    break 'b43;
    }
    if let Err(exit) = ctx.instance_of(24, Reg(13), Reg(8), SymbolId(2)) { return exit; }
    match ctx.is_truthy(25, Reg(13)) {
        Ok(true) => { break 'b27; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    break 'b42;
    }
    if let Err(exit) = ctx.assign_take(27, Reg(5), Reg(8)) { return exit; }
    if let Err(exit) = ctx.load_const(28, Reg(14), ConstId(2)) { return exit; }
    match ctx.call_method_at(29, MethodSiteId(3), Reg(15)) {
        Ok(30) => {}
        Ok(32) => { break 'b32; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(30, Reg(5), NameId(10)) {
        Ok(31) => {}
        Ok(32) => { break 'b32; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(31, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.concat(32, Reg(14), Reg(14), Reg(15)) { return exit; }
    if let Err(exit) = ctx.load_const(33, Reg(15), ConstId(3)) { return exit; }
    if let Err(exit) = ctx.concat(34, Reg(14), Reg(14), Reg(15)) { return exit; }
    match ctx.call_method_at(35, MethodSiteId(4), Reg(15)) {
        Ok(36) => {}
        Ok(38) => { break 'b38; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(36, Reg(5), NameId(11)) {
        Ok(37) => {}
        Ok(38) => { break 'b38; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared(37, Reg(15)) { return exit; }
    }
    if let Err(exit) = ctx.concat(38, Reg(14), Reg(14), Reg(15)) { return exit; }
    if let Err(exit) = ctx.assign_take(39, Reg(4), Reg(14)) { return exit; }
    if ctx.clear_reg(Reg(15)) { return CompiledExit::Destructors { ip: 41 }; }
    break 'b43;
    }
    return ctx.interpret_at(42);
    }
    if let Err(exit) = ctx.load_const(43, Reg(15), ConstId(1)) { return exit; }
    if let Err(exit) = ctx.concat(44, Reg(14), Reg(4), Reg(15)) { return exit; }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(5), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(45, Reg(16), value) { return exit; }
            break 'b48;
        }
    }
    match ctx.call_method_known(45, MethodSiteId(5), Reg(16), phera_aot_u0_f7::<G>) {
        Ok(46) => {}
        Ok(48) => { break 'b48; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(46, Reg(0), NameId(42)) {
        Ok(47) => {}
        Ok(48) => { break 'b48; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(47, Reg(16), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(48, BinaryOp::Add, Reg(15), Reg(2), Reg(16)) { return exit; }
    if let Err(exit) = ctx.concat(49, Reg(14), Reg(14), Reg(15)) { return exit; }
    if let Err(exit) = ctx.load_const(50, Reg(15), ConstId(4)) { return exit; }
    if let Err(exit) = ctx.concat(51, Reg(14), Reg(14), Reg(15)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(52, (Reg(16), Reg(0)), PathId(0), FetchMode::Read, true) { return exit; }
    }
    if let Err(exit) = ctx.concat(53, Reg(14), Reg(14), Reg(16)) { return exit; }
    return ctx.return_at(54, Some(Reg(14)));
    }
    return ctx.return_at(55, None);
}

pub(crate) static RESTARTS_U0_F31: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F31: [u64; 1] = [0x4100010000];

// PHP: Walker::guarded (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f31<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
    if G { return CompiledExit::InterpretFrame { ip: resume }; }
    let depth = ctx.direct_depth();
    let f = ctx.direct_here();
    let called = ctx.direct_called();
    let lent = ctx.direct_lend_this();
    let this = lent.get();
    let mut refs = false;
    let mut r0: Option<Value> = ctx.framed_take(Reg(0), &mut refs);
    let mut r2: Option<Value> = ctx.framed_take(Reg(2), &mut refs);
    let mut r3: Option<Value> = ctx.framed_take(Reg(3), &mut refs);
    let mut r4: Option<Value> = ctx.framed_take(Reg(4), &mut refs);
    let mut r6: Option<Value> = ctx.framed_take(Reg(6), &mut refs);
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut r9: Option<Value> = ctx.framed_take(Reg(9), &mut refs);
    let mut r10: Option<Value> = ctx.framed_take(Reg(10), &mut refs);
    let mut r11: Option<Value> = ctx.framed_take(Reg(11), &mut refs);
    let mut r12: Option<Value> = ctx.framed_take(Reg(12), &mut refs);
    let mut r14: Option<Value> = ctx.framed_take(Reg(14), &mut refs);
    let mut r15: Option<Value> = ctx.framed_take(Reg(15), &mut refs);
    let mut r16: Option<Value> = ctx.framed_take(Reg(16), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F31.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b43: {
    'b38: {
    'b32: {
    'b16: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 16 => break 'b16, 32 => break 'b32, 38 => break 'b38, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r6, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r7, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r6.as_ref()?, r7.as_ref()?)?; direct::set(&mut r6, value); }
    at = 7;
    { let value = direct::take(&mut r6)?; direct::set(&mut r2, value); }
    at = 8;
    direct::clear(&mut r7);
    at = 9;
    { let value = direct::copy(this?); direct::set(&mut r9, value); }
    at = 2147483658; return None;
    }
    at = 16;
    { let value = direct::take(&mut r10)?; direct::set(&mut r3, value); }
    at = 17;
    { let value = ctx.direct_const(f, ConstId(10))?; direct::set(&mut r11, value); }
    at = 18;
    { let value = ctx.direct_const(f, ConstId(28))?; direct::set(&mut r12, value); }
    at = 19;
    { let value = direct::binary(BinaryOp::Concat, r11.as_ref()?, r12.as_ref()?)?; direct::set(&mut r11, value); }
    at = 20;
    { let value = direct::binary(BinaryOp::Concat, r11.as_ref()?, r3.as_ref()?)?; direct::set(&mut r11, value); }
    at = 21;
    { let value = direct::take(&mut r11)?; direct::set(&mut r4, value); }
    at = 22;
    direct::clear(&mut r12);
    at = 23;
    break 'b43;
    }
    at = 32;
    { let value = direct::binary(BinaryOp::Concat, r14.as_ref()?, r15.as_ref()?)?; direct::set(&mut r14, value); }
    at = 33;
    { let value = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r15, value); }
    at = 34;
    { let value = direct::binary(BinaryOp::Concat, r14.as_ref()?, r15.as_ref()?)?; direct::set(&mut r14, value); }
    at = 2147483683; return None;
    }
    at = 38;
    { let value = direct::binary(BinaryOp::Concat, r14.as_ref()?, r15.as_ref()?)?; direct::set(&mut r14, value); }
    at = 39;
    { let value = direct::take(&mut r14)?; direct::set(&mut r4, value); }
    at = 40;
    direct::clear(&mut r15);
    at = 41;
    break 'b43;
    }
    at = 43;
    { let value = ctx.direct_const(f, ConstId(1))?; direct::set(&mut r15, value); }
    at = 44;
    { let value = direct::binary(BinaryOp::Concat, r4.as_ref()?, r15.as_ref()?)?; direct::set(&mut r14, value); }
    'b48: {
    at = 45;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(5), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r16, value); }
    break 'b48;
    }
    at = 48;
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r16.as_ref()?)?; direct::set(&mut r15, value); }
    at = 49;
    { let value = direct::binary(BinaryOp::Concat, r14.as_ref()?, r15.as_ref()?)?; direct::set(&mut r14, value); }
    at = 50;
    { let value = ctx.direct_const(f, ConstId(4))?; direct::set(&mut r15, value); }
    at = 51;
    { let value = direct::binary(BinaryOp::Concat, r14.as_ref()?, r15.as_ref()?)?; direct::set(&mut r14, value); }
    at = 52;
    { let value = ctx.direct_prop(f, PathId(0), this?)?; direct::set(&mut r16, value); }
    at = 53;
    { let value = direct::binary(BinaryOp::Concat, r14.as_ref()?, r16.as_ref()?)?; direct::set(&mut r14, value); }
    at = 54;
    { let mut value = direct::take(&mut r14)?; if !ctx.direct_return(f, &mut value) { r14 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F31.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r6 { ctx.framed_put(Reg(6), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    if let Some(value) = r9 { ctx.framed_put(Reg(9), value); }
    if let Some(value) = r10 { ctx.framed_put(Reg(10), value); }
    if let Some(value) = r11 { ctx.framed_put(Reg(11), value); }
    if let Some(value) = r12 { ctx.framed_put(Reg(12), value); }
    if let Some(value) = r14 { ctx.framed_put(Reg(14), value); }
    if let Some(value) = r15 { ctx.framed_put(Reg(15), value); }
    if let Some(value) = r16 { ctx.framed_put(Reg(16), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::byReference
pub fn phera_aot_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f32::<G>(ctx, resume); }
    'b27: {    'b25: {    'b24: {    'b23: {    'b22: {    'b21: {    'b16: {    'b15: {    'b11: {    'b10: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        15 => break 'b15,
        16 => break 'b16,
        21 => break 'b21,
        22 => break 'b22,
        23 => break 'b23,
        24 => break 'b24,
        25 => break 'b25,
        27 => break 'b27,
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
            if let Err(exit) = ctx.direct_result(0, Reg(3), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(4), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(4), phera_aot_u0_f8::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(4), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.make_reference(9, Reg(7), PathId(0)) { return exit; }
    }
    return ctx.interpret_at(10);
    }
    if ctx.clear_reg(Reg(7)) { return CompiledExit::Destructors { ip: 12 }; }
    if let Err(exit) = ctx.binary_int(12, BinaryOp::Add, Reg(5), Reg(2), 100i32) { return exit; }
    if let Err(exit) = ctx.assign_reg(13, Reg(2), Reg(5)) { return exit; }
    match ctx.init_method_call(14, Reg(0), NameId(40)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(15, Reg(5), ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(16, Reg(6), ConstId(29)) { return exit; }
    if let Err(exit) = ctx.concat(17, Reg(5), Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.concat(18, Reg(5), Reg(5), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(19, Reg(5)) { return exit; }
    if let Err(exit) = ctx.call_prepared(20, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(21, phera_bytecode::RegisterSet { first: Reg(5), others: 1 }) { return exit; }
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(22, Reg(6), value) { return exit; }
            break 'b25;
        }
    }
    match ctx.call_method_known(22, MethodSiteId(2), Reg(6), phera_aot_u0_f7::<G>) {
        Ok(23) => {}
        Ok(25) => { break 'b25; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(23, Reg(0), NameId(42)) {
        Ok(24) => {}
        Ok(25) => { break 'b25; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(24, Reg(6), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(25, BinaryOp::Add, Reg(5), Reg(1), Reg(6)) { return exit; }
    return ctx.return_at(26, Some(Reg(5)));
    }
    return ctx.return_at(27, None);
}

pub(crate) static RESTARTS_U0_F32: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F32: [u64; 1] = [0x200c00];

// PHP: Walker::byReference (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f32<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let done: Option<Value> = if refs { RESTARTS_U0_F32.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b21: {
    'b11: {
    'b10: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 10 => break 'b10, 11 => break 'b11, 21 => break 'b21, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    at = 7;
    { let value = direct::take(&mut r3)?; direct::set(&mut r1, value); }
    at = 8;
    direct::clear(&mut r4);
    at = 2147483657; return None;
    }
    at = 2147483658; return None;
    }
    at = 11;
    direct::clear(&mut r7);
    at = 12;
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, &Value::Int(100i64))?; direct::set(&mut r5, value); }
    at = 13;
    { let value = direct::copy(r5.as_ref()?); direct::set(&mut r2, value); }
    at = 14; return None;
    }
    at = 21;
    direct::clear(&mut r5);
    direct::clear(&mut r6);
    'b25: {
    at = 22;
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(2), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r6, value); }
    break 'b25;
    }
    at = 25;
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r6.as_ref()?)?; direct::set(&mut r5, value); }
    at = 26;
    { let mut value = direct::take(&mut r5)?; if !ctx.direct_return(f, &mut value) { r5 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F32.tally(true);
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

// PHP: Walker::counter
pub fn phera_aot_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f33::<G>(ctx, resume); }
    'b24: {    'b22: {    'b21: {    'b16: {    'b15: {    'b11: {    'b10: {    'b9: {    'b8: {    'b7: {    'b6: {    'b3: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        3 => break 'b3,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        9 => break 'b9,
        10 => break 'b10,
        11 => break 'b11,
        15 => break 'b15,
        16 => break 'b16,
        21 => break 'b21,
        22 => break 'b22,
        24 => break 'b24,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.bind_static(0, Reg(1), StaticId(0), Target(3)) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if ctx.load_int(Reg(3), 0i64) { return CompiledExit::Destructors { ip: 2 }; }
    return ctx.interpret_at(2);
    }
    if let Err(exit) = ctx.binary_int(3, BinaryOp::Add, Reg(4), Reg(1), 1i32) { return exit; }
    if let Err(exit) = ctx.assign_reg(4, Reg(1), Reg(4)) { return exit; }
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
            if let Err(exit) = ctx.direct_result(5, Reg(4), value) { return exit; }
            break 'b8;
        }
    }
    match ctx.call_method_known(5, MethodSiteId(0), Reg(4), phera_aot_u0_f6::<G>) {
        Ok(6) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(6, Reg(0), NameId(41)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(7, Reg(4), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(8, Reg(5), value) { return exit; }
            break 'b11;
        }
    }
    match ctx.call_method_known(8, MethodSiteId(1), Reg(5), phera_aot_u0_f8::<G>) {
        Ok(9) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(9, Reg(0), NameId(4)) {
        Ok(10) => {}
        Ok(11) => { break 'b11; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(10, Reg(5), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(11, BinaryOp::Add, Reg(4), Reg(4), Reg(5)) { return exit; }
    if let Err(exit) = ctx.assign_take(12, Reg(2), Reg(4)) { return exit; }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 14 }; }
    match ctx.init_method_call(14, Reg(0), NameId(40)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(15, Reg(6), ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(16, Reg(7), ConstId(30)) { return exit; }
    if let Err(exit) = ctx.concat(17, Reg(6), Reg(6), Reg(7)) { return exit; }
    if let Err(exit) = ctx.concat(18, Reg(6), Reg(6), Reg(1)) { return exit; }
    if let Err(exit) = ctx.send_value(19, Reg(6)) { return exit; }
    if let Err(exit) = ctx.call_prepared(20, Reg(6)) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(21, phera_bytecode::RegisterSet { first: Reg(6), others: 1 }) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(22, BinaryOp::Add, Reg(6), Reg(2), Reg(1)) { return exit; }
    return ctx.return_at(23, Some(Reg(6)));
    }
    return ctx.return_at(24, None);
}

pub(crate) static RESTARTS_U0_F33: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F33: [u64; 1] = [0x200008];

// PHP: Walker::counter (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f33<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut r4: Option<Value> = ctx.framed_take(Reg(4), &mut refs);
    let mut r5: Option<Value> = ctx.framed_take(Reg(5), &mut refs);
    let mut r6: Option<Value> = ctx.framed_take(Reg(6), &mut refs);
    let mut r7: Option<Value> = ctx.framed_take(Reg(7), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F33.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b21: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 3 => break 'b3, 21 => break 'b21, _ => return None, }
    at = 0; return None;
    }
    at = 3;
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, &Value::Int(1i64))?; direct::set(&mut r4, value); }
    at = 4;
    { let value = direct::copy(r4.as_ref()?); direct::set(&mut r1, value); }
    'b8: {
    at = 5;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b8;
    }
    'b11: {
    at = 8;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r5, value); }
    break 'b11;
    }
    at = 11;
    { let value = direct::binary(BinaryOp::Add, r4.as_ref()?, r5.as_ref()?)?; direct::set(&mut r4, value); }
    at = 12;
    { let value = direct::take(&mut r4)?; direct::set(&mut r2, value); }
    at = 13;
    direct::clear(&mut r5);
    at = 14; return None;
    }
    at = 21;
    direct::clear(&mut r6);
    direct::clear(&mut r7);
    at = 22;
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r1.as_ref()?)?; direct::set(&mut r6, value); }
    at = 23;
    { let mut value = direct::take(&mut r6)?; if !ctx.direct_return(f, &mut value) { r6 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F33.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r1 { ctx.framed_put(Reg(1), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r6 { ctx.framed_put(Reg(6), value); }
    if let Some(value) = r7 { ctx.framed_put(Reg(7), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::countdown
pub fn phera_aot_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F34.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let l1 = ctx.direct_lend(Reg(1));
        let value = fast_u0_f34::<G>(ctx, f, this.get(), called, depth, l0.get(), l1.get());
        ctx.direct_unlend(Reg(0), l0);
        ctx.direct_unlend(Reg(1), l1);
        ctx.direct_unlend_this(this);
        if let Some(value) = value { return ctx.direct_entered(23, value); }
    }
    if !G { return CompiledExit::InterpretFrame { ip: resume }; }
    'b23: {    'b20: {    'b17: {    'b16: {    'b13: {    'b12: {    'b11: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        16 => break 'b16,
        17 => break 'b17,
        20 => break 'b20,
        23 => break 'b23,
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
            if let Err(exit) = ctx.direct_result(0, Reg(3), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(4), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(4), phera_aot_u0_f7::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(42)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(4), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(2), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    match ctx.compare_int_branch(9, BinaryOp::LessEqual, Reg(1), 0i32) {
        Ok(false) => { break 'b12; }
        Ok(true) => {}
        Err(exit) => return exit,
    }
    return ctx.return_at(10, Some(Reg(2)));
    }
    break 'b12;
    }
    if let Err(exit) = ctx.assign_path_from_local(12, PathId(0), Reg(1), Reg(5)) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 14 }; }
    if let Err(exit) = ctx.fetch_this(14, Reg(5)) { return exit; }
    match ctx.init_method_call(15, Reg(5), NameId(25)) {
        Ok(16) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(16, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.binary_int(17, BinaryOp::Subtract, Reg(6), Reg(1), 1i32) { return exit; }
    if let Err(exit) = ctx.send_value(18, Reg(6)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(19, Reg(6), phera_aot_u0_f34::<G>) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 21 }; }
    if let Err(exit) = ctx.binary_op(21, BinaryOp::Add, Reg(6), Reg(6), Reg(2)) { return exit; }
    return ctx.return_at(22, Some(Reg(6)));
    }
    return ctx.return_at(23, None);
}

pub(crate) static RESTARTS_U0_F34: Restarts = Restarts::new();

// PHP: Walker::countdown (direct form)
#[inline]
pub fn fast_u0_f34<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    if G || RESTARTS_U0_F34.off() { return None; }
    if !ctx.direct_room(depth) { RESTARTS_U0_F34.give_up(); return None; }
    let value = fast_u0_f34_body::<G>(ctx, f, this, called, depth, a0, a1);
    RESTARTS_U0_F34.tally(value.is_some());
    value
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn fast_u0_f34_body<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, f: DirectFn, this: Option<&Value>, called: DirectClass, depth: u32, a0: Option<&Value>, a1: Option<&Value>) -> Option<Value> {
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<&Value> = a1;
    if let Some(value) = r1 { if !ctx.direct_param_ref(f, 1, value) { return None; } }
    let mut r2: Option<Value> = None;
    let mut r3: Option<Value> = None;
    let mut r4: Option<Value> = None;
    'b3: {
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b3;
    }
    'b6: {
    if RESTARTS_U0_F7.off() { return None; }
    { let receiver = r0?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f7::<false>)?; let value = fast_u0_f7::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b6;
    }
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    { let value = direct::take(&mut r3)?; direct::set(&mut r2, value); }
    direct::clear(&mut r4);
    if !direct::holds(BinaryOp::LessEqual, r1?, &Value::Int(0i64))? { return None; }
    { let mut value = direct::take(&mut r2)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Walker::setterThenCall
pub fn phera_aot_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f35::<G>(ctx, resume); }
    'b33: {    'b31: {    'b30: {    'b29: {    'b27: {    'b26: {    'b25: {    'b22: {    'b19: {    'b16: {    'b15: {    'b13: {    'b12: {    'b11: {    'b10: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        10 => break 'b10,
        11 => break 'b11,
        12 => break 'b12,
        13 => break 'b13,
        15 => break 'b15,
        16 => break 'b16,
        19 => break 'b19,
        22 => break 'b22,
        25 => break 'b25,
        26 => break 'b26,
        27 => break 'b27,
        29 => break 'b29,
        30 => break 'b30,
        31 => break 'b31,
        33 => break 'b33,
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
            if let Err(exit) = ctx.direct_result(0, Reg(3), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(4), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(4), phera_aot_u0_f8::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(4), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(2), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 9 }; }
    match ctx.call_method_at(9, MethodSiteId(2), Reg(5)) {
        Ok(10) => {}
        Ok(13) => { break 'b13; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(10, Reg(0), NameId(60)) {
        Ok(11) => {}
        Ok(12) => { break 'b12; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(11, Reg(1)) { return exit; }
    }
    if let Err(exit) = ctx.call_prepared(12, Reg(5)) { return exit; }
    }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 14 }; }
    match ctx.init_method_call(14, Reg(0), NameId(40)) {
        Ok(15) => {}
        Ok(16) => { break 'b16; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.load_const(15, Reg(5), ConstId(10)) { return exit; }
    }
    if let Err(exit) = ctx.load_const(16, Reg(6), ConstId(31)) { return exit; }
    if let Err(exit) = ctx.concat(17, Reg(5), Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.fetch_prop_at(18, (Reg(6), Reg(0)), PathId(0), FetchMode::Read, false) { return exit; }
    }
    if let Err(exit) = ctx.concat(19, Reg(5), Reg(5), Reg(6)) { return exit; }
    if let Err(exit) = ctx.send_value(20, Reg(5)) { return exit; }
    if let Err(exit) = ctx.call_prepared(21, Reg(5)) { return exit; }
    }
    if let Err(exit) = ctx.clear_regs(22, &[Reg(6), Reg(5)]) { return exit; }
    if !G && !RESTARTS_U0_F6.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(3), &receiver, 0, phera_aot_u0_f6::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f6::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(24, Reg(6), value) { return exit; }
            break 'b27;
        }
    }
    match ctx.call_method_known(24, MethodSiteId(3), Reg(6), phera_aot_u0_f6::<G>) {
        Ok(25) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(25, Reg(0), NameId(41)) {
        Ok(26) => {}
        Ok(27) => { break 'b27; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(26, Reg(6), phera_aot_u0_f6::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(27, BinaryOp::Add, Reg(5), Reg(2), Reg(6)) { return exit; }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(4), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(28, Reg(6), value) { return exit; }
            break 'b31;
        }
    }
    match ctx.call_method_known(28, MethodSiteId(4), Reg(6), phera_aot_u0_f8::<G>) {
        Ok(29) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(29, Reg(0), NameId(4)) {
        Ok(30) => {}
        Ok(31) => { break 'b31; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(30, Reg(6), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(31, BinaryOp::Add, Reg(5), Reg(5), Reg(6)) { return exit; }
    return ctx.return_at(32, Some(Reg(5)));
    }
    return ctx.return_at(33, None);
}

pub(crate) static RESTARTS_U0_F35: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F35: [u64; 1] = [0x402000];

// PHP: Walker::setterThenCall (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f35<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
    if G { return CompiledExit::InterpretFrame { ip: resume }; }
    let depth = ctx.direct_depth();
    let f = ctx.direct_here();
    let called = ctx.direct_called();
    let lent = ctx.direct_lend_this();
    let this = lent.get();
    let mut refs = false;
    let mut r0: Option<Value> = ctx.framed_take(Reg(0), &mut refs);
    let mut r2: Option<Value> = ctx.framed_take(Reg(2), &mut refs);
    let mut r3: Option<Value> = ctx.framed_take(Reg(3), &mut refs);
    let mut r4: Option<Value> = ctx.framed_take(Reg(4), &mut refs);
    let mut r5: Option<Value> = ctx.framed_take(Reg(5), &mut refs);
    let mut r6: Option<Value> = ctx.framed_take(Reg(6), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F35.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b22: {
    'b13: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 13 => break 'b13, 22 => break 'b22, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    at = 7;
    { let value = direct::take(&mut r3)?; direct::set(&mut r2, value); }
    at = 8;
    direct::clear(&mut r4);
    at = 2147483657; return None;
    }
    at = 13;
    direct::clear(&mut r5);
    at = 14; return None;
    }
    at = 22;
    direct::clear(&mut r6);
    at = 23;
    direct::clear(&mut r5);
    'b27: {
    at = 24;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(3), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r6, value); }
    break 'b27;
    }
    at = 27;
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r6.as_ref()?)?; direct::set(&mut r5, value); }
    'b31: {
    at = 28;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(4), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r6, value); }
    break 'b31;
    }
    at = 31;
    { let value = direct::binary(BinaryOp::Add, r5.as_ref()?, r6.as_ref()?)?; direct::set(&mut r5, value); }
    at = 32;
    { let mut value = direct::take(&mut r5)?; if !ctx.direct_return(f, &mut value) { r5 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F35.tally(true);
        ctx.direct_unlend_this(lent);
        return ctx.framed_return(at, value);
    }
    if let Some(value) = r0 { ctx.framed_put(Reg(0), value); }
    if let Some(value) = r2 { ctx.framed_put(Reg(2), value); }
    if let Some(value) = r3 { ctx.framed_put(Reg(3), value); }
    if let Some(value) = r4 { ctx.framed_put(Reg(4), value); }
    if let Some(value) = r5 { ctx.framed_put(Reg(5), value); }
    if let Some(value) = r6 { ctx.framed_put(Reg(6), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::rethrows
pub fn phera_aot_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f36::<G>(ctx, resume); }
    'b19: {    'b17: {    'b14: {    'b13: {    'b12: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b1: {    'b0: {
    match resume {
        0 => break 'b0,
        1 => break 'b1,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        12 => break 'b12,
        13 => break 'b13,
        14 => break 'b14,
        17 => break 'b17,
        19 => break 'b19,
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
            if let Err(exit) = ctx.direct_result(0, Reg(2), value) { return exit; }
            break 'b3;
        }
    }
    match ctx.call_method_known(0, MethodSiteId(0), Reg(2), phera_aot_u0_f6::<G>) {
        Ok(1) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(1, Reg(0), NameId(41)) {
        Ok(2) => {}
        Ok(3) => { break 'b3; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(2, Reg(2), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(3, Reg(3), value) { return exit; }
            break 'b6;
        }
    }
    match ctx.call_method_known(3, MethodSiteId(1), Reg(3), phera_aot_u0_f8::<G>) {
        Ok(4) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(4, Reg(0), NameId(4)) {
        Ok(5) => {}
        Ok(6) => { break 'b6; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(5, Reg(3), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(6, BinaryOp::Add, Reg(2), Reg(2), Reg(3)) { return exit; }
    if let Err(exit) = ctx.assign_take(7, Reg(1), Reg(2)) { return exit; }
    if ctx.clear_reg(Reg(3)) { return CompiledExit::Destructors { ip: 9 }; }
    if let Err(exit) = ctx.fetch_this(9, Reg(5)) { return exit; }
    if ctx.load_int(Reg(6), 0i64) { return CompiledExit::Destructors { ip: 11 }; }
    match ctx.call_method_known(11, MethodSiteId(2), Reg(6), phera_aot_u0_f22::<G>) {
        Ok(12) => {}
        Ok(17) => { break 'b17; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(12, Reg(5), NameId(8)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.send_local(13, Reg(0)) { return exit; }
    }
    if let Err(exit) = ctx.send_value(14, Reg(6)) { return exit; }
    if ctx.clear_reg(Reg(5)) { return CompiledExit::Destructors { ip: 16 }; }
    if let Err(exit) = ctx.call_prepared_known(16, Reg(6), phera_aot_u0_f22::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(17, BinaryOp::Add, Reg(4), Reg(1), Reg(6)) { return exit; }
    return ctx.return_at(18, Some(Reg(4)));
    }
    return ctx.return_at(19, None);
}

pub(crate) static RESTARTS_U0_F36: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F36: [u64; 1] = [0x20000];

// PHP: Walker::rethrows (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f36<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F36.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b17: {
    'b3: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 17 => break 'b17, _ => return None, }
    at = 0;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r2, value); }
    break 'b3;
    }
    'b6: {
    at = 3;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b6;
    }
    at = 6;
    { let value = direct::binary(BinaryOp::Add, r2.as_ref()?, r3.as_ref()?)?; direct::set(&mut r2, value); }
    at = 7;
    { let value = direct::take(&mut r2)?; direct::set(&mut r1, value); }
    at = 8;
    direct::clear(&mut r3);
    at = 9;
    { let value = direct::copy(this?); direct::set(&mut r5, value); }
    at = 10;
    { let value = Value::Int(0i64); direct::set(&mut r6, value); }
    at = 2147483659; return None;
    }
    at = 17;
    { let value = direct::binary(BinaryOp::Add, r1.as_ref()?, r6.as_ref()?)?; direct::set(&mut r4, value); }
    at = 18;
    { let mut value = direct::take(&mut r4)?; if !ctx.direct_return(f, &mut value) { r4 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F36.tally(true);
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
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}

// PHP: Walker::twice
pub fn phera_aot_u0_f37<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G && resume == 0 && !RESTARTS_U0_F37.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let called = ctx.direct_called();
        let this = ctx.direct_lend_this();
        let l0 = ctx.direct_lend(Reg(0));
        let value = fast_u0_f37::<G>(ctx, f, this.get(), called, depth, l0.get());
        ctx.direct_unlend(Reg(0), l0);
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
    if let Err(exit) = ctx.binary_int(0, BinaryOp::Multiply, Reg(1), Reg(0), 2i32) { return exit; }
    return ctx.return_at(1, Some(Reg(1)));
    }
    return ctx.return_at(2, None);
}

pub(crate) static RESTARTS_U0_F37: Restarts = Restarts::new();

// PHP: Walker::twice (direct form)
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
    let mut r0: Option<&Value> = a0;
    if let Some(value) = r0 { if !ctx.direct_param_ref(f, 0, value) { return None; } }
    let mut r1: Option<Value> = None;
    { let value = direct::binary(BinaryOp::Multiply, r0?, &Value::Int(2i64))?; direct::set(&mut r1, value); }
    { let mut value = direct::take(&mut r1)?; if !ctx.direct_return(f, &mut value) { return None; } return Some(value); }
    return None;
}

// PHP: Walker::ternaryArg
pub fn phera_aot_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {
    if !G { return framed_u0_f38::<G>(ctx, resume); }
    'b27: {    'b24: {    'b23: {    'b20: {    'b19: {    'b18: {    'b17: {    'b14: {    'b13: {    'b8: {    'b7: {    'b6: {    'b5: {    'b4: {    'b3: {    'b2: {    'b0: {
    match resume {
        0 => break 'b0,
        2 => break 'b2,
        3 => break 'b3,
        4 => break 'b4,
        5 => break 'b5,
        6 => break 'b6,
        7 => break 'b7,
        8 => break 'b8,
        13 => break 'b13,
        14 => break 'b14,
        17 => break 'b17,
        18 => break 'b18,
        19 => break 'b19,
        20 => break 'b20,
        23 => break 'b23,
        24 => break 'b24,
        27 => break 'b27,
        _ => return CompiledExit::Interpret { ip: resume },
    }
    }
    match ctx.receive_default(0, Reg(1), Target(2)) {
        Ok(1) => {}
        Ok(2) => { break 'b2; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    if ctx.load_null(Reg(1)) { return CompiledExit::Destructors { ip: 2 }; }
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
            if let Err(exit) = ctx.direct_result(2, Reg(3), value) { return exit; }
            break 'b5;
        }
    }
    match ctx.call_method_known(2, MethodSiteId(0), Reg(3), phera_aot_u0_f6::<G>) {
        Ok(3) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(3, Reg(0), NameId(41)) {
        Ok(4) => {}
        Ok(5) => { break 'b5; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(4, Reg(3), phera_aot_u0_f6::<G>) { return exit; }
    }
    if !G && !RESTARTS_U0_F8.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(1), &receiver, 0, phera_aot_u0_f8::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f8::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(5, Reg(4), value) { return exit; }
            break 'b8;
        }
    }
    match ctx.call_method_known(5, MethodSiteId(1), Reg(4), phera_aot_u0_f8::<G>) {
        Ok(6) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(6, Reg(0), NameId(4)) {
        Ok(7) => {}
        Ok(8) => { break 'b8; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(7, Reg(4), phera_aot_u0_f8::<G>) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(8, BinaryOp::Add, Reg(3), Reg(3), Reg(4)) { return exit; }
    if let Err(exit) = ctx.assign_take(9, Reg(2), Reg(3)) { return exit; }
    if ctx.clear_reg(Reg(4)) { return CompiledExit::Destructors { ip: 11 }; }
    if let Err(exit) = ctx.fetch_this(11, Reg(5)) { return exit; }
    match ctx.init_method_call(12, Reg(5), NameId(61)) {
        Ok(13) => {}
        Ok(14) => { break 'b14; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_direct(13, FunctionId(14), (Reg(1), 1), true, Reg(7)) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(14, Reg(6), Reg(7)) { return exit; }
    match ctx.is_truthy(15, Reg(7)) {
        Ok(true) => { break 'b20; }
        Ok(false) => {}
        Err(exit) => return exit,
    }
    if !G && !RESTARTS_U0_F7.off() {
        let depth = ctx.direct_depth();
        let f = ctx.direct_here();
        let direct = 'direct: {
            let Some(receiver) = ctx.direct_copy(Reg(0)) else { break 'direct None };
            let Some(g) = ctx.direct_method(f, MethodSiteId(2), &receiver, 0, phera_aot_u0_f7::<false>) else { direct::discard(receiver); break 'direct None };
            let value = fast_u0_f7::<G>(ctx, g, Some(&receiver), DirectClass::NONE, depth);
            direct::discard(receiver); value
        };
        if let Some(value) = direct {
            if let Err(exit) = ctx.direct_result(16, Reg(8), value) { return exit; }
            break 'b19;
        }
    }
    match ctx.call_method_known(16, MethodSiteId(2), Reg(8), phera_aot_u0_f7::<G>) {
        Ok(17) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    match ctx.init_method_call(17, Reg(0), NameId(42)) {
        Ok(18) => {}
        Ok(19) => { break 'b19; }
        Ok(next) => return ctx.resume_exit(next),
        Err(exit) => return exit,
    }
    }
    if let Err(exit) = ctx.call_prepared_known(18, Reg(8), phera_aot_u0_f7::<G>) { return exit; }
    }
    if let Err(exit) = ctx.move_reg(19, Reg(6), Reg(8)) { return exit; }
    }
    if let Err(exit) = ctx.assign_reg(20, Reg(1), Reg(6)) { return exit; }
    if let Err(exit) = ctx.send_value(21, Reg(6)) { return exit; }
    if let Err(exit) = ctx.call_prepared_known(22, Reg(6), phera_aot_u0_f37::<G>) { return exit; }
    }
    if let Err(exit) = ctx.clear_set(23, phera_bytecode::RegisterSet { first: Reg(5), others: 6 }) { return exit; }
    }
    if let Err(exit) = ctx.binary_op(24, BinaryOp::Add, Reg(6), Reg(6), Reg(2)) { return exit; }
    if let Err(exit) = ctx.binary_op(25, BinaryOp::Add, Reg(6), Reg(6), Reg(1)) { return exit; }
    return ctx.return_at(26, Some(Reg(6)));
    }
    return ctx.return_at(27, None);
}

pub(crate) static RESTARTS_U0_F38: Restarts = Restarts::new();
pub(crate) static RESUMES_U0_F38: [u64; 1] = [0x800000];

// PHP: Walker::ternaryArg (framed body)
#[allow(unused_mut, unused_variables, unused_assignments, unused_labels, unreachable_code, clippy::all)]
#[inline(always)]
fn framed_u0_f38<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, resume: u32) -> CompiledExit {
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
    let mut r8: Option<Value> = ctx.framed_take(Reg(8), &mut refs);
    let mut at: u32 = resume;
    let done: Option<Value> = if refs { RESTARTS_U0_F38.tally(false); None } else { (|| -> Option<Value> {
    let mut entry = resume;
    'b23: {
    'b2: {
    match core::mem::replace(&mut entry, 0) { 0 => {} 23 => break 'b23, _ => return None, }
    at = 0;
    if r1.is_some() { break 'b2; }
    at = 1;
    { let value = Value::Null; direct::set(&mut r1, value); }
    }
    'b5: {
    at = 2;
    if RESTARTS_U0_F6.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(0), receiver, 0, phera_aot_u0_f6::<false>)?; let value = fast_u0_f6::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r3, value); }
    break 'b5;
    }
    'b8: {
    at = 5;
    if RESTARTS_U0_F8.off() { return None; }
    { let receiver = r0.as_ref()?; let g = ctx.direct_method(f, MethodSiteId(1), receiver, 0, phera_aot_u0_f8::<false>)?; let value = fast_u0_f8::<G>(ctx, g, Some(receiver), DirectClass::NONE, depth + 1)?; direct::set(&mut r4, value); }
    break 'b8;
    }
    at = 8;
    { let value = direct::binary(BinaryOp::Add, r3.as_ref()?, r4.as_ref()?)?; direct::set(&mut r3, value); }
    at = 9;
    { let value = direct::take(&mut r3)?; direct::set(&mut r2, value); }
    at = 10;
    direct::clear(&mut r4);
    at = 11;
    { let value = direct::copy(this?); direct::set(&mut r5, value); }
    at = 12; return None;
    }
    at = 23;
    direct::clear(&mut r5);
    direct::clear(&mut r7);
    direct::clear(&mut r8);
    at = 24;
    { let value = direct::binary(BinaryOp::Add, r6.as_ref()?, r2.as_ref()?)?; direct::set(&mut r6, value); }
    at = 25;
    { let value = direct::binary(BinaryOp::Add, r6.as_ref()?, r1.as_ref()?)?; direct::set(&mut r6, value); }
    at = 26;
    { let mut value = direct::take(&mut r6)?; if !ctx.direct_return(f, &mut value) { r6 = Some(value); return None; } return Some(value); }
    return None;
    })() };
    if let Some(value) = done {
        RESTARTS_U0_F38.tally(true);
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
    if let Some(value) = r8 { ctx.framed_put(Reg(8), value); }
    ctx.direct_unlend_this(lent);
    ctx.framed_exit(at)
}


use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (0, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f0::<false>, phera_aot_u0_f0::<true>)),
    (5, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>, &RESTARTS_U0_F5).leaf()),
    (6, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>, &RESTARTS_U0_F6).leaf()),
    (7, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>, &RESTARTS_U0_F7).leaf()),
    (8, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>, &RESTARTS_U0_F8).leaf()),
    (21, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>, &RESTARTS_U0_F21, &RESUMES_U0_F21)),
    (22, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>, &RESTARTS_U0_F22, &RESUMES_U0_F22)),
    (23, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>, &RESTARTS_U0_F23, &RESUMES_U0_F23)),
    (24, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>, &RESTARTS_U0_F24, &RESUMES_U0_F24)),
    (25, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f25::<false>, phera_aot_u0_f25::<true>)),
    (27, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f27::<false>, phera_aot_u0_f27::<true>, &RESTARTS_U0_F27, &RESUMES_U0_F27)),
    (28, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f28::<false>, phera_aot_u0_f28::<true>, &RESTARTS_U0_F28, &RESUMES_U0_F28)),
    (29, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f29::<false>, phera_aot_u0_f29::<true>, &RESTARTS_U0_F29, &RESUMES_U0_F29)),
    (30, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f30::<false>, phera_aot_u0_f30::<true>, &RESTARTS_U0_F30)),
    (31, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f31::<false>, phera_aot_u0_f31::<true>, &RESTARTS_U0_F31, &RESUMES_U0_F31)),
    (32, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f32::<false>, phera_aot_u0_f32::<true>, &RESTARTS_U0_F32, &RESUMES_U0_F32)),
    (33, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f33::<false>, phera_aot_u0_f33::<true>, &RESTARTS_U0_F33, &RESUMES_U0_F33)),
    (34, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f34::<false>, phera_aot_u0_f34::<true>, &RESTARTS_U0_F34)),
    (35, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f35::<false>, phera_aot_u0_f35::<true>, &RESTARTS_U0_F35, &RESUMES_U0_F35)),
    (36, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f36::<false>, phera_aot_u0_f36::<true>, &RESTARTS_U0_F36, &RESUMES_U0_F36)),
    (37, CompiledBodyPair::compact_with_guarded(phera_aot_u0_f37::<false>, phera_aot_u0_f37::<true>, &RESTARTS_U0_F37).leaf()),
    (38, CompiledBodyPair::framed_with_guarded(phera_aot_u0_f38::<false>, phera_aot_u0_f38::<true>, &RESTARTS_U0_F38, &RESUMES_U0_F38)),
];
