//! Position-independent text. Each region and its Tail callees form one
//! relocation group. Cranelift resolves every reference before serialization.
//! No imports, host pointers or runtime relocations are permitted.

use super::{Emission, Emitter};
use crate::{Plan, Window, lower, native::leaf};
use cranelift_codegen::ir::{
    AbiParam, ExtFuncData, ExternalName, FuncRef, Function, UserExternalName, types::I64,
};
use cranelift_codegen::isa::{OwnedTargetIsa, TargetIsa};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_codegen::{Context, RelocTarget, TextSectionBuilder, verify_function};

pub(super) struct Cranelift(OwnedTargetIsa);

impl Cranelift {
    pub(super) fn new() -> Result<Self, String> {
        let mut flags = settings::builder();
        for (key, value) in [("opt_level", "speed"), ("preserve_frame_pointers", "true")] {
            flags.set(key, value).map_err(|e| e.to_string())?;
        }
        // A package must also run on hosts without this CPU's optional features.
        cranelift_native::builder_with_options(false)
            .map_err(str::to_owned)?
            .finish(settings::Flags::new(flags))
            .map(Self)
            .map_err(|e| e.to_string())
    }
}

fn local(f: &mut Function, index: u32, sig: cranelift_codegen::ir::Signature) -> FuncRef {
    let signature = f.import_signature(sig);
    let name = f.declare_imported_user_function(UserExternalName::new(0, index));
    f.import_function(ExtFuncData {
        name: ExternalName::User(name),
        signature,
        colocated: true,
        patchable: false,
    })
}

fn append(
    isa: &dyn TargetIsa,
    text: &mut dyn TextSectionBuilder,
    mut cx: Context,
) -> Result<(), String> {
    verify_function(&cx.func, isa).map_err(|e| format!("Cranelift verifier: {e}"))?;
    cx.compile(isa, &mut Default::default())
        .map_err(|e| format!("Cranelift codegen: {e:?}"))?;
    let code = cx.compiled_code().ok_or("missing Cranelift code")?;
    if code.buffer.min_alignment > 16 {
        return Err("unsupported native text alignment".into());
    }
    let base = text.append(true, code.code_buffer(), 16, &mut Default::default());
    for r in code.buffer.relocs() {
        let RelocTarget::ExternalName(ExternalName::User(id)) = r.target else {
            return Err("unexpected external relocation".into());
        };
        let target = cx.func.params.user_named_funcs()[id].index;
        if !text.resolve_reloc(
            base + u64::from(r.offset),
            r.kind,
            r.addend,
            target as usize,
        ) {
            return Err(format!("unsupported local relocation {:?}", r.kind));
        }
    }
    Ok(())
}

impl Emitter for Cranelift {
    fn emit(&self, plan: &Plan<'_>, hints: &Window) -> Result<Emission, String> {
        let isa = &*self.0;
        let mut rejected = plan.start;
        let mut entry = Context::new();
        entry.func.signature.call_conv = isa.default_call_conv();
        entry.func.signature.params.extend([AbiParam::new(I64); 3]);
        entry.func.signature.returns.push(AbiParam::new(I64));
        let mut count = 1;
        let mut calls: Vec<_> = plan
            .layout
            .calls
            .iter()
            .map(|(_, target)| {
                count += u32::from(target.depth);
                local(&mut entry.func, count - 1, leaf::signature())
            })
            .collect();
        if plan.needs_method_leaf() {
            calls.push(local(
                &mut entry.func,
                count,
                leaf::method_signature(plan.layout.projection.is_some()),
            ));
            count += 1;
        }
        if lower::emit(
            &mut entry.func,
            isa.frontend_config(),
            plan,
            hints,
            None,
            &calls,
            &mut rejected,
        )
        .is_none()
        {
            return Ok(Emission::Unsupported(rejected));
        }
        let mut text = isa.text_section_builder(count as usize);
        append(isa, &mut *text, entry)?;
        let mut index = 1;
        for &(_, target) in &plan.layout.calls {
            for depth in 0..target.depth {
                let mut cx = Context::new();
                cx.func.signature = leaf::signature();
                let next = (depth != 0).then(|| local(&mut cx.func, index - 1, leaf::signature()));
                leaf::emit(&mut cx.func, isa.frontend_config(), target, next)
                    .ok_or("invalid scalar leaf")?;
                append(isa, &mut *text, cx)?;
                index += 1;
            }
        }
        if plan.needs_method_leaf() {
            let mut cx = Context::new();
            cx.func.signature = leaf::method_signature(plan.layout.projection.is_some());
            leaf::method_body(&mut cx.func, isa.frontend_config());
            append(isa, &mut *text, cx)?;
        }
        Ok(Emission::Text(text.finish(&mut Default::default())))
    }
}

#[cfg(test)]
mod tests {
    use super::{Cranelift, Emission, Emitter};
    use crate::{Leaf, Plan, native::Text};
    use phera_bytecode::{BinaryOp, CallResult, FunctionId, Instruction as I, Reg, Target};
    use phera_value::Value;

    #[test]
    fn relocated_tail_chain_guards_and_unmaps() {
        let code = vec![
            I::CallDirect {
                function: FunctionId(1),
                args: Reg(0),
                count: 1,
                dst: Reg(1),
                result: CallResult::Used,
                by_copy: false,
            },
            I::Jump { target: Target(0) },
            I::ReturnNull,
        ]
        .into();
        let plan = Plan::resolve(&code, 0, &|_| {
            Some(Leaf {
                op: BinaryOp::Multiply,
                rhs: 2,
                depth: 3,
            })
        })
        .unwrap();
        let load = |n| {
            plan.layout
                .load(&[Some(Value::Int(n)), None], &[], &|_| None)
                .unwrap()
        };
        let Emission::Text(bytes) = Cranelift::new().unwrap().emit(&plan, &load(9)).unwrap() else {
            panic!("Tail calls must lower");
        };
        // The other unit tests may be compiling on their own workers.
        // Re-run this one alone for exact process counter and mapping checks.
        if std::env::var_os("PHERA_TEST_RX_CHILD").is_none() {
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("relocated_tail_chain_guards_and_unmaps")
                .env("PHERA_TEST_RX_CHILD", "1")
                .status()
                .unwrap();
            assert!(child.success());
            return;
        }
        let rx_count = || {
            std::fs::read_to_string("/proc/self/maps")
                .unwrap()
                .lines()
                .filter(|line| line.split_whitespace().nth(1) == Some("r-xp"))
                .count()
        };
        let before = rx_count();
        for _ in 0..16 {
            let text = Text::publish(&bytes).unwrap();
            assert_eq!(crate::live_code(), (1, bytes.len()));
            assert_eq!(rx_count(), before + 1);
            let mut w = load(9);
            assert_eq!(text.invoke(0, &mut w, 4, &[]), 0);
            assert!(matches!(
                (w.value(0), w.value(1)),
                (None, Some(Value::Int(18)))
            ));
            for (n, budget) in [(i64::MAX, 9), (3, 3)] {
                let mut w = load(n);
                assert_eq!(text.invoke(0, &mut w, budget, &[]), budget << 32);
                assert!(matches!((w.value(0),w.value(1)),(Some(Value::Int(arg)),None) if arg==n));
            }
            drop(text);
            assert_eq!(crate::live_code(), (0, 0));
            assert_eq!(rx_count(), before);
        }
    }
}
