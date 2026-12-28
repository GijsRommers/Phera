//! Internal ABI only. The C entry calls a Tail function normally. A PHP
//! forwarding body can then return_call its successor with no Rust frame.
//! The entire chain is pure, with no possible callbacks or diagnostics.
//! Overflow returns a flag so the VM can perform the original PHP call.
#![forbid(unsafe_code)]

use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, types::I64};
use cranelift_codegen::isa::CallConv;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::JITModule;
use cranelift_module::{FuncId, Module};
use phera_bytecode::BinaryOp;

use crate::Leaf;

pub(super) fn define(module: &mut JITModule, leaf: Leaf, bytes: &mut usize) -> Option<FuncId> {
    let mut sig = Signature::new(CallConv::Tail);
    sig.params.push(AbiParam::new(I64));
    sig.returns.extend([AbiParam::new(I64); 2]);
    let mut target = None;
    for _ in 0..leaf.depth {
        let id = module.declare_anonymous_function(&sig).ok()?;
        let mut ctx = module.make_context();
        ctx.func.signature = sig.clone();
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut builder);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let arg = b.block_params(entry)[0];
        if let Some(next) = target {
            let callee = module.declare_func_in_func(next, b.func);
            b.ins().return_call(callee, &[arg]);
        } else {
            let rhs = b.ins().iconst(I64, i64::from(leaf.rhs));
            let (value, overflow) = match leaf.op {
                BinaryOp::Add => b.ins().sadd_overflow(arg, rhs),
                BinaryOp::Subtract => b.ins().ssub_overflow(arg, rhs),
                BinaryOp::Multiply => b.ins().smul_overflow(arg, rhs),
                _ => return None,
            };
            let flag = b.ins().uextend(I64, overflow);
            b.ins().return_(&[value, flag]);
        }
        b.seal_all_blocks();
        b.finalize(module.target_config());
        module.define_function(id, &mut ctx).ok()?;
        *bytes += ctx.compiled_code()?.code_buffer().len();
        target = Some(id);
    }
    target
}
