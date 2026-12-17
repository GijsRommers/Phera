//! Generated native AOT unit `parity_depth.php`.
//! Do not edit by hand.

use phera_bytecode::{BinaryOp, FunctionId, Reg};
use phera_vm::native_aot::direct::{self, Value};
use phera_vm::native_aot::{CompiledExit, NativeAotCtx};

use phera_vm::native_aot::committed;

pub fn phera_aot_u0_f1<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {
    ctx.committed_entry(resume, phera_aot_u0_f1_stack)
}

#[allow(unused_variables, clippy::never_loop)]
pub fn phera_aot_u0_f1_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {
    ctx.with_locals::<6>(s, args, |ctx, s, r| {
        let f = s.function;
        loop {
            match s.ip {
                0 => {
                    s.ip = 0;
                    if !direct::holds(BinaryOp::Identical, r[0].as_ref()?, &Value::Int(0i64))? { s.ip = 4; continue; }
                    let v = Value::Int(1i64); direct::set(&mut r[1], v);
                    s.ip = 2;
                    return Some(Some(Reg(1)));
                }
                3 => {
                    s.ip = 4;
                }
                4 => {
                    let v = Value::Int(1i64); direct::set(&mut r[2], v);
                    s.ip = 5;
                    let v = direct::binary(BinaryOp::Subtract, r[0].as_ref()?, &Value::Int(1i64))?; direct::set(&mut r[5], v);
                    s.ip = 6;
                    let g = ctx.committed_function(f, FunctionId(0))?; let mut args = [Some(direct::copy(r[5].as_ref()?))]; let v = ctx.committed_call(s, g, (7, Reg(3)), &mut args, &mut r[5..6], Some(phera_aot_u0_f1_stack))?; direct::set(&mut r[3], v);
                    s.ip = 7;
                }
                7 => {
                    s.ip = 7;
                    let v = direct::binary(BinaryOp::Add, r[2].as_ref()?, r[3].as_ref()?)?; direct::set(&mut r[2], v);
                    s.ip = 8;
                    return Some(Some(Reg(2)));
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

use phera_vm::native_aot::CompiledBodyPair;

/// Every compiled body of this unit by ordinal.
pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[
    (1, CompiledBodyPair::lowered_with_guarded(phera_aot_u0_f1::<false>, phera_aot_u0_f1::<true>).with_committed(phera_aot_u0_f1_stack)),
];
