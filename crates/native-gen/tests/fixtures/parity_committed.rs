//! Generated native AOT unit `parity_committed.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, ConstId, FetchMode, FunctionId, IterId, MethodSiteId, PathId, Reg, SymbolId};
use phera_vm::native_aot::direct::{self, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

use phera_vm::native_aot::committed;

pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f1_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f1_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = direct::binary(BinaryOp::Add, r[0].as_ref()?, &Value::Int(1i64))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                    return Some(Some(Reg(1)));
                }
                2 => {
                    s.ip = 2;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f2<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f2_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f2_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<3>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let g = ctx.committed_function(f, FunctionId(0))?; let mut args = [Some(direct::copy(r[0].as_ref()?))]; let v = ctx.committed_call(s, g, (1, Reg(1)), &mut args, &mut [], Some(phera_aot_u0_f1_stack))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    let v = direct::binary(BinaryOp::Multiply, r[1].as_ref()?, &Value::Int(2i64))?; direct::set(&mut r[1], v);
                    s.ip = 2;
                    return Some(Some(Reg(1)));
                }
                3 => {
                    s.ip = 3;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f3<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f3_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f3_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<4>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = ctx.direct_prop(f, PathId(0), r[0].as_ref()?)?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    let v = Value::Int(1i64); direct::set(&mut r[2], v);
                    s.ip = 2;
                    let v = direct::binary(BinaryOp::Add, r[1].as_ref()?, r[2].as_ref()?)?; direct::set(&mut r[1], v);
                    s.ip = 3;
                    ctx.direct_assign_prop(f, PathId(1), r[0].as_ref()?, r[1].as_ref()?)?;
                    s.ip = 4;
                }
                4 => {
                    s.ip = 4;
                    let v = ctx.direct_constant(f, SymbolId(22))?; direct::set(&mut r[1], v);
                    s.ip = 5;
                    let v = direct::copy(r[1].as_ref()?); direct::set(&mut r[3], v);
                    s.ip = 6;
                    let v = ctx.committed_native(SymbolId(21), &mut r[3..4], Reg(1))?; for a in &mut r[3..4] { direct::clear(a); } direct::set(&mut r[1], v);
                    s.ip = 7;
                }
                7 => {
                    s.ip = 7;
                    return Some(Some(Reg(1)));
                }
                8 => {
                    s.ip = 8;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f4<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f4_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f4_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let g = ctx.committed_function(f, FunctionId(2))?; let mut args = [Some(direct::copy(r[0].as_ref()?))]; let v = ctx.committed_call(s, g, (1, Reg(1)), &mut args, &mut [], Some(phera_aot_u0_f3_stack))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    return Some(Some(Reg(1)));
                }
                2 => {
                    s.ip = 2;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f5<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f5_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f5_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let g = ctx.committed_function(f, FunctionId(3))?; let mut args = [Some(direct::copy(r[0].as_ref()?))]; let v = ctx.committed_call(s, g, (1, Reg(1)), &mut args, &mut [], Some(phera_aot_u0_f4_stack))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    return Some(Some(Reg(1)));
                }
                2 => {
                    s.ip = 2;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f6<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f6_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f6_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<3>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = ctx.direct_prop(f, PathId(0), r[0].as_ref()?)?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    let v = Value::Int(1i64); direct::set(&mut r[2], v);
                    s.ip = 2;
                    let v = direct::binary(BinaryOp::Add, r[1].as_ref()?, r[2].as_ref()?)?; direct::set(&mut r[1], v);
                    s.ip = 3;
                    ctx.direct_assign_prop(f, PathId(1), r[0].as_ref()?, r[1].as_ref()?)?;
                    s.ip = 4;
                }
                4 => {
                    s.ip = 4; return None;
                }
                5 => {
                    s.ip = 5; return None;
                }
                6 => {
                    s.ip = 6; return None;
                }
                7 => {
                    s.ip = 7; return None;
                }
                8 => {
                    direct::clear(&mut r[1]); direct::clear(&mut r[2]);
                    s.ip = 9;
                }
                9 => {
                    s.ip = 9;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f7<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f7_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f7_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let g = ctx.committed_function(f, FunctionId(5))?; let mut args = [Some(direct::copy(r[0].as_ref()?))]; let v = ctx.committed_call(s, g, (1, Reg(1)), &mut args, &mut [], Some(phera_aot_u0_f6_stack))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    return Some(Some(Reg(1)));
                }
                2 => {
                    s.ip = 2;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f8<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f8_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f8_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<7>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = direct::copy(r[0].as_ref()?); direct::set(&mut r[2], v);
                    s.ip = 1;
                    ctx.committed_backedge()?;
                    ctx.committed_iter_start(s, IterId(3), r[2].as_ref()?)?;
                    s.ip = 2;
                }
                2 => {
                    s.ip = 2;
                    if !ctx.committed_iter_next(IterId(3), None, Reg(1), r)? { s.ip = 26; continue; }
                    s.ip = 3;
                    let v = ctx.direct_const(f, ConstId(8))?; direct::set(&mut r[4], v);
                    s.ip = 4;
                    let v = direct::index(r[1].as_ref()?, r[4].as_ref()?, FetchMode::Read)?; direct::set(&mut r[6], v);
                    s.ip = 5;
                    let v = ctx.committed_native(SymbolId(26), &mut r[6..7], Reg(4))?; for a in &mut r[6..7] { direct::clear(a); } direct::set(&mut r[4], v);
                    s.ip = 6;
                }
                6 => {
                    s.ip = 6; return None;
                }
                7 => {
                    direct::clear(&mut r[4]);
                    s.ip = 8;
                    let v = ctx.direct_const(f, ConstId(9))?; direct::set(&mut r[4], v);
                    s.ip = 9; return None;
                }
                10 => {
                    direct::clear(&mut r[4]);
                    s.ip = 11;
                    let v = ctx.direct_const(f, ConstId(10))?; direct::set(&mut r[4], v);
                    s.ip = 12;
                    let v = direct::index(r[1].as_ref()?, r[4].as_ref()?, FetchMode::Read)?; direct::set(&mut r[5], v);
                    s.ip = 13; return None;
                }
                14 => {
                    direct::clear(&mut r[4]); direct::clear(&mut r[5]);
                    s.ip = 15;
                }
                15 => {
                    s.ip = 15;
                    let v = ctx.direct_const(f, ConstId(3))?; direct::set(&mut r[4], v);
                    s.ip = 16; return None;
                }
                17 => {
                    direct::clear(&mut r[4]);
                    s.ip = 18;
                    let v = ctx.direct_const(f, ConstId(11))?; direct::set(&mut r[4], v);
                    s.ip = 19;
                    let v = direct::index(r[1].as_ref()?, r[4].as_ref()?, FetchMode::Read)?; direct::set(&mut r[5], v);
                    s.ip = 20; return None;
                }
                21 => {
                    direct::clear(&mut r[4]); direct::clear(&mut r[5]);
                    s.ip = 22;
                }
                22 => {
                    s.ip = 22;
                    let v = ctx.direct_const(f, ConstId(0))?; direct::set(&mut r[4], v);
                    s.ip = 23; return None;
                }
                24 => {
                    direct::clear(&mut r[4]);
                    s.ip = 25;
                    ctx.committed_backedge()?;
                    s.ip = 2;
                }
                26 => {
                    s.ip = 26;
                    ctx.committed_iter_end(IterId(3))?;
                    direct::clear(&mut r[2]);
                    s.ip = 28;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f10<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f10_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f10_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<4>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = ctx.direct_prop(f, PathId(0), s.this.as_ref()?)?; direct::set(&mut r[3], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    let v = direct::binary(BinaryOp::Add, r[3].as_ref()?, r[0].as_ref()?)?; direct::set(&mut r[3], v);
                    s.ip = 2;
                    ctx.direct_assign_prop(f, PathId(1), s.this.as_ref()?, r[3].as_ref()?)?;
                    s.ip = 3;
                }
                3 => {
                    direct::clear(&mut r[1]); direct::clear(&mut r[2]); direct::clear(&mut r[3]);
                    s.ip = 4;
                }
                4 => {
                    s.ip = 4;
                    let g = ctx.committed_function(f, FunctionId(1))?; let mut args = [Some(direct::copy(r[0].as_ref()?))]; let v = ctx.committed_call(s, g, (5, Reg(1)), &mut args, &mut [], Some(phera_aot_u0_f2_stack))?; direct::set(&mut r[1], v);
                    s.ip = 5;
                }
                5 => {
                    s.ip = 5;
                    let v = ctx.direct_prop(f, PathId(2), s.this.as_ref()?)?; direct::set(&mut r[3], v);
                    s.ip = 6;
                }
                6 => {
                    s.ip = 6;
                    let v = direct::binary(BinaryOp::Add, r[1].as_ref()?, r[3].as_ref()?)?; direct::set(&mut r[1], v);
                    s.ip = 7;
                    return Some(Some(Reg(1)));
                }
                8 => {
                    s.ip = 8;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f11<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f11_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f11_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = ctx.direct_class_name(f, SymbolId(28), (s.this.as_ref(), s.called))?; direct::set(&mut r[0], v);
                    s.ip = 1;
                    let v = ctx.direct_const(f, ConstId(12))?; direct::set(&mut r[1], v);
                    s.ip = 2;
                    let v = direct::binary(BinaryOp::Concat, r[0].as_ref()?, r[1].as_ref()?)?; direct::set(&mut r[0], v);
                    s.ip = 3; return None;
                }
                4 => {
                    s.ip = 4;
                    let v = direct::binary(BinaryOp::Concat, r[0].as_ref()?, r[1].as_ref()?)?; direct::set(&mut r[0], v);
                    s.ip = 5;
                    return Some(Some(Reg(0)));
                }
                6 => {
                    s.ip = 6;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f12<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f12_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f12_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = direct::binary(BinaryOp::Multiply, r[0].as_ref()?, &Value::Int(3i64))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                    return Some(Some(Reg(1)));
                }
                2 => {
                    s.ip = 2;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f13<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f13_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f13_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<3>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let obj = direct::copy(r[0].as_ref()?); let mut args = [Some(direct::copy(r[1].as_ref()?))]; let v = ctx.committed_method(s, MethodSiteId(0), obj, (4, Reg(2)), &mut args, &mut [])?; direct::set(&mut r[2], v); s.ip = 4;
                }
                1 => {
                    s.ip = 1; return None;
                }
                2 => {
                    s.ip = 2; return None;
                }
                3 => {
                    s.ip = 3; return None;
                }
                4 => {
                    s.ip = 4;
                    let v = direct::binary(BinaryOp::Add, r[2].as_ref()?, &Value::Int(1i64))?; direct::set(&mut r[2], v);
                    s.ip = 5;
                    return Some(Some(Reg(2)));
                }
                6 => {
                    s.ip = 6;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f14<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f14_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f14_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = ctx.direct_prop(f, PathId(0), r[0].as_ref()?)?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    let v = direct::binary(BinaryOp::Add, r[1].as_ref()?, &Value::Int(1i64))?; direct::set(&mut r[1], v);
                    s.ip = 2;
                    ctx.direct_assign_prop(f, PathId(1), r[0].as_ref()?, r[1].as_ref()?)?;
                    s.ip = 3;
                }
                3 => {
                    s.ip = 3;
                    let v = ctx.direct_const(f, ConstId(13))?; direct::set(&mut r[1], v);
                    s.ip = 4;
                    return Some(Some(Reg(1)));
                }
                5 => {
                    s.ip = 5;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f15<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f15_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f15_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let g = ctx.committed_function(f, FunctionId(13))?; let mut args = [Some(direct::copy(r[0].as_ref()?))]; let v = ctx.committed_call(s, g, (1, Reg(1)), &mut args, &mut [], Some(phera_aot_u0_f14_stack))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    return Some(Some(Reg(1)));
                }
                2 => {
                    s.ip = 2;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f16<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f16_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f16_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let g = ctx.committed_function(f, FunctionId(0))?; let mut args = [Some(direct::copy(r[0].as_ref()?))]; let v = ctx.committed_call(s, g, (1, Reg(1)), &mut args, &mut [], Some(phera_aot_u0_f1_stack))?; direct::set(&mut r[1], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    return Some(Some(Reg(1)));
                }
                2 => {
                    s.ip = 2;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f18<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f18_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f18_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<6>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = direct::copy(r[0].as_ref()?); direct::set(&mut r[3], v);
                    s.ip = 1;
                    ctx.committed_backedge()?;
                    ctx.committed_iter_start(s, IterId(4), r[3].as_ref()?)?;
                    s.ip = 2;
                }
                2 => {
                    s.ip = 2;
                    if !ctx.committed_iter_next(IterId(4), Some(Reg(2)), Reg(1), r)? { s.ip = 7; continue; }
                    s.ip = 3;
                    let v = direct::binary(BinaryOp::Add, r[2].as_ref()?, r[1].as_ref()?)?; direct::set(&mut r[5], v);
                    s.ip = 4;
                    let v = direct::copy(r[5].as_ref()?); direct::array_push(&mut r[0], &v)?;
                    direct::clear(&mut r[5]);
                    s.ip = 6;
                    ctx.committed_backedge()?;
                    s.ip = 2;
                }
                7 => {
                    s.ip = 7;
                    ctx.committed_iter_end(IterId(4))?;
                    direct::clear(&mut r[3]);
                    s.ip = 9;
                    return Some(Some(Reg(0)));
                }
                10 => {
                    s.ip = 10;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f19<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f19_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f19_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<5>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    if !direct::holds(BinaryOp::Identical, r[0].as_ref()?, &Value::Int(0i64))? { s.ip = 3; continue; }
                    let v = Value::Int(1i64); direct::set(&mut r[1], v);
                    s.ip = 2;
                    return Some(Some(Reg(1)));
                }
                3 => {
                    s.ip = 3;
                    let v = direct::binary(BinaryOp::Subtract, r[0].as_ref()?, &Value::Int(1i64))?; direct::set(&mut r[4], v);
                    s.ip = 4;
                    let g = ctx.committed_function(f, FunctionId(18))?; let mut args = [Some(direct::copy(r[4].as_ref()?))]; let v = ctx.committed_call(s, g, (5, Reg(2)), &mut args, &mut r[4..5], Some(phera_aot_u0_f19_stack))?; direct::set(&mut r[2], v);
                    s.ip = 5;
                }
                5 => {
                    s.ip = 5;
                    let v = direct::binary(BinaryOp::Add, r[2].as_ref()?, &Value::Int(1i64))?; direct::set(&mut r[2], v);
                    s.ip = 6;
                    return Some(Some(Reg(2)));
                }
                7 => {
                    s.ip = 7;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f20<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f20_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f20_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    ctx.direct_assign_prop(f, PathId(0), s.this.as_ref()?, r[0].as_ref()?)?;
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f21<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f21_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f21_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<2>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = ctx.direct_const(f, ConstId(14))?; direct::set(&mut r[0], v);
                    s.ip = 1; return None;
                }
                2 => {
                    direct::clear(&mut r[0]);
                    s.ip = 3;
                    let v = ctx.direct_prop(f, PathId(0), s.this.as_ref()?)?; direct::set(&mut r[1], v);
                    s.ip = 4;
                }
                4 => {
                    s.ip = 4; return None;
                }
                5 => {
                    direct::clear(&mut r[0]); direct::clear(&mut r[1]);
                    s.ip = 6;
                }
                6 => {
                    s.ip = 6;
                    let v = ctx.direct_const(f, ConstId(0))?; direct::set(&mut r[0], v);
                    s.ip = 7; return None;
                }
                8 => {
                    direct::clear(&mut r[0]);
                    s.ip = 9;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f22<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f22_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f22_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<4>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0; return None;
                }
                1 => {
                    let v = Value::Int(1i64); direct::set(&mut r[2], v);
                    s.ip = 2;
                }
                2 => {
                    s.ip = 2; return None;
                }
                4 => {
                    s.ip = 4;
                    let v = r[2].take()?; direct::set(&mut r[0], v);
                    s.ip = 5;
                    let v = direct::copy(r[0].as_ref()?); direct::set(&mut r[2], v);
                    s.ip = 6; return None;
                }
                7 => {
                    s.ip = 7;
                    let v = r[3].take()?; direct::set(&mut r[1], v);
                    direct::clear(&mut r[2]);
                    let v = Value::Int(2i64); direct::set(&mut r[3], v);
                    s.ip = 10;
                    ctx.direct_assign_prop(f, PathId(0), r[1].as_ref()?, r[3].as_ref()?)?;
                    s.ip = 11;
                }
                11 => {
                    s.ip = 11; return None;
                }
                12 => {
                    s.ip = 12;
                    let v = ctx.direct_const(f, ConstId(15))?; direct::set(&mut r[3], v);
                    s.ip = 13; return None;
                }
                14 => {
                    direct::clear(&mut r[3]);
                    s.ip = 15;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f23<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f23_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f23_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<6>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = ctx.direct_prop(f, PathId(0), r[0].as_ref()?)?; direct::set(&mut r[2], v);
                    s.ip = 1;
                }
                1 => {
                    s.ip = 1;
                    let v = direct::binary(BinaryOp::Add, r[2].as_ref()?, &Value::Int(1i64))?; direct::set(&mut r[2], v);
                    s.ip = 2;
                    ctx.direct_assign_prop(f, PathId(1), r[0].as_ref()?, r[2].as_ref()?)?;
                    s.ip = 3;
                }
                3 => {
                    s.ip = 3;
                    let v = direct::copy(r[1].as_ref()?); direct::set(&mut r[4], v);
                    s.ip = 4;
                    let v = ctx.direct_const(f, ConstId(16))?; direct::set(&mut r[5], v);
                    s.ip = 5;
                    let v = ctx.committed_native(SymbolId(31), &mut r[4..6], Reg(2))?; for a in &mut r[4..6] { direct::clear(a); } direct::set(&mut r[2], v);
                    s.ip = 6;
                }
                6 => {
                    s.ip = 6;
                    return Some(Some(Reg(2)));
                }
                7 => {
                    s.ip = 7;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

pub fn phera_aot_u0_f24<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f24_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f24_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<5>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    let v = direct::copy(r[0].as_ref()?); direct::set(&mut r[3], v);
                    s.ip = 1;
                    let v = direct::copy(r[1].as_ref()?); direct::set(&mut r[4], v);
                    s.ip = 2;
                    let g = ctx.committed_function(f, FunctionId(22))?; let mut args = [Some(direct::copy(r[3].as_ref()?)), Some(direct::copy(r[4].as_ref()?))]; let v = ctx.committed_call(s, g, (3, Reg(2)), &mut args, &mut r[3..5], Some(phera_aot_u0_f23_stack))?; direct::set(&mut r[2], v);
                    s.ip = 3;
                }
                3 => {
                    s.ip = 3;
                    return Some(Some(Reg(2)));
                }
                4 => {
                    s.ip = 4;
                    return Some(None);
                }
                _ => return None,
            }
        }
    })
}

use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (1, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>).with_committed(phera_aot_u0_f1_stack)),
    (2, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f2::<false>, phera_aot_u0_f2::<true>).with_committed(phera_aot_u0_f2_stack)),
    (3, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f3::<false>, phera_aot_u0_f3::<true>).with_committed(phera_aot_u0_f3_stack)),
    (4, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f4::<false>, phera_aot_u0_f4::<true>).with_committed(phera_aot_u0_f4_stack)),
    (5, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f5::<false>, phera_aot_u0_f5::<true>).with_committed(phera_aot_u0_f5_stack)),
    (6, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f6::<false>, phera_aot_u0_f6::<true>).with_committed(phera_aot_u0_f6_stack)),
    (7, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f7::<false>, phera_aot_u0_f7::<true>).with_committed(phera_aot_u0_f7_stack)),
    (8, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f8::<false>, phera_aot_u0_f8::<true>).with_committed(phera_aot_u0_f8_stack)),
    (10, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f10::<false>, phera_aot_u0_f10::<true>).with_committed(phera_aot_u0_f10_stack)),
    (11, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f11::<false>, phera_aot_u0_f11::<true>).with_committed(phera_aot_u0_f11_stack)),
    (12, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f12::<false>, phera_aot_u0_f12::<true>).with_committed(phera_aot_u0_f12_stack)),
    (13, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f13::<false>, phera_aot_u0_f13::<true>).with_committed(phera_aot_u0_f13_stack)),
    (14, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f14::<false>, phera_aot_u0_f14::<true>).with_committed(phera_aot_u0_f14_stack)),
    (15, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f15::<false>, phera_aot_u0_f15::<true>).with_committed(phera_aot_u0_f15_stack)),
    (16, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f16::<false>, phera_aot_u0_f16::<true>).with_committed(phera_aot_u0_f16_stack)),
    (18, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f18::<false>, phera_aot_u0_f18::<true>).with_committed(phera_aot_u0_f18_stack)),
    (19, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f19::<false>, phera_aot_u0_f19::<true>).with_committed(phera_aot_u0_f19_stack)),
    (20, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f20::<false>, phera_aot_u0_f20::<true>).with_committed(phera_aot_u0_f20_stack)),
    (21, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f21::<false>, phera_aot_u0_f21::<true>).with_committed(phera_aot_u0_f21_stack)),
    (22, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f22::<false>, phera_aot_u0_f22::<true>).with_committed(phera_aot_u0_f22_stack)),
    (23, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f23::<false>, phera_aot_u0_f23::<true>).with_committed(phera_aot_u0_f23_stack)),
    (24, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f24::<false>, phera_aot_u0_f24::<true>).with_committed(phera_aot_u0_f24_stack)),
];
