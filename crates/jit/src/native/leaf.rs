//! Internal ABI only. The C entry calls a Tail function normally. A PHP
//! forwarding body can then return_call its successor with no Rust frame.
//! The entire chain is pure, with no possible callbacks or diagnostics.
//! Overflow returns a flag so the VM can perform the original PHP call.
#![forbid(unsafe_code)]

use cranelift_codegen::ir::{AbiParam, FuncRef, Function, InstBuilder, Signature, types::I64};
use cranelift_codegen::isa::{CallConv, TargetFrontendConfig};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::JITModule;
use cranelift_module::{FuncId, Module};
use phera_bytecode::BinaryOp;

use crate::Leaf;

pub(super) fn define(module: &mut JITModule, leaf: Leaf, bytes: &mut usize) -> Option<FuncId> {
    let sig = signature();
    let mut target = None;
    for _ in 0..leaf.depth {
        let id = module.declare_anonymous_function(&sig).ok()?;
        let mut ctx = module.make_context();
        ctx.func.signature = sig.clone();
        let next = target.map(|id| module.declare_func_in_func(id, &mut ctx.func));
        emit(&mut ctx.func, module.target_config(), leaf, next)?;
        module.define_function(id, &mut ctx).ok()?;
        *bytes += ctx.compiled_code()?.code_buffer().len();
        target = Some(id);
    }
    target
}

pub(crate) fn signature() -> Signature {
    let mut sig = Signature::new(CallConv::Tail);
    sig.params.push(AbiParam::new(I64));
    sig.returns.extend([AbiParam::new(I64); 2]);
    sig
}

pub(crate) fn emit(
    func: &mut Function,
    config: TargetFrontendConfig,
    leaf: Leaf,
    next: Option<FuncRef>,
) -> Option<()> {
    let mut builder = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(func, &mut builder);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let arg = b.block_params(entry)[0];
    if let Some(callee) = next {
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
    b.finalize(config);
    Some(())
}

/// A method may be overridden between requests. The second parameter is
/// the checked operation from the current receiver, never a code address.
pub(crate) fn method_signature(projected: bool) -> Signature {
    let mut sig = signature();
    sig.params.push(AbiParam::new(I64));
    if projected {
        sig.params.extend([AbiParam::new(I64); 2]);
    }
    sig
}

pub(crate) fn method_body(func: &mut Function, config: TargetFrontendConfig) {
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(func, &mut context);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    if let &[bits, tag, operation, encoded] = b.block_params(entry) {
        use cranelift_codegen::ir::condcodes::IntCC;
        // A projected leaf returns the source pair unchanged, the bool of
        // an isset test, or a checked integer. UNDEF signals overflow and
        // leaves both original PHP calls intact.
        let calc = b.create_block();
        let other = b.create_block();
        let arithmetic = b
            .ins()
            .icmp_imm_s(IntCC::Equal, operation, crate::projection::ARITHMETIC);
        b.ins().brif(arithmetic, calc, &[], other, &[]);
        b.switch_to_block(calc);
        let (value, overflow) = crate::lower::method_arithmetic(&mut b, bits, encoded);
        let fail = b.ins().iconst(I64, crate::UNDEF as i64);
        let result_tag = b.ins().select(overflow, fail, tag);
        b.ins().return_(&[value, result_tag]);
        b.switch_to_block(other);
        let test = b
            .ins()
            .icmp_imm_s(IntCC::Equal, operation, crate::projection::ISSET);
        let set = b.ins().icmp_imm_s(IntCC::NotEqual, tag, crate::NULL as i64);
        let boolean = b.ins().uextend(I64, set);
        let bool_tag = b.ins().iconst(I64, crate::BOOL as i64);
        let result_tag = b.ins().select(test, bool_tag, tag);
        let value = b.ins().select(test, boolean, bits);
        b.ins().return_(&[value, result_tag]);
    } else {
        let lhs = b.block_params(entry)[0];
        let encoded = b.block_params(entry)[1];
        let (value, overflow) = crate::lower::method_arithmetic(&mut b, lhs, encoded);
        let flag = b.ins().uextend(I64, overflow);
        b.ins().return_(&[value, flag]);
    }
    b.seal_all_blocks();
    b.finalize(config);
}
