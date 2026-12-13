//! Committed bodies keep a fixed-size local array in each Rust activation.
//! A failed guard leaves the operands intact and names the *current* op.
//! Calls publish the continuation separately before entering the callee.
use std::fmt::Write;

use crate::{
    cfg::{branch_target, partition_blocks},
    lower::fmt_builtin_unary,
};
use phera_bytecode::{ArgumentLayout, FetchMode, Function, Instruction as I, PathBase, Reg, Step};

pub fn eligible(ordinal: u32, f: &Function) -> bool {
    ordinal != 0
        && !f.dynamic_scope
        && !f.observes_arguments
        && f.captures == 0
        && !f.name.starts_with('{')
        && f.argument_layout == ArgumentLayout::Fixed
        && f.parameters.iter().all(|p| !p.by_reference && !p.variadic)
        && f.registers <= 64
        && f.instructions.len() <= 512
}

pub fn lower(out: &mut String, name: &str, f: &Function, unit: usize, compiled: &[u32]) -> usize {
    let _ = writeln!(
        out,
        r#"
pub fn {name}<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _: usize, resume: u32) -> CompiledExit {{
    ctx.committed_entry(resume, {name}_stack)
}}

#[allow(unused_variables, clippy::never_loop)]
pub fn {name}_stack(ctx: &mut NativeAotCtx<'_, '_, false>, s: &mut committed::AotShadowFrame, args: &mut [Option<Value>]) -> committed::Outcome {{
    ctx.with_locals::<{}>(s, args, |ctx, s, r| {{
        let f = s.function;
        loop {{
            match s.ip {{"#,
        f.registers
    );
    let mut count = 0;
    for block in partition_blocks(f) {
        let _ = writeln!(out, "                {} => {{", block.start);
        let mut terminated = false;
        for ip in block.start..block.end {
            let inst = f.instructions[ip as usize];
            let Some(op) = operation(f, ip, inst, unit, compiled) else {
                let _ = writeln!(out, "                    s.ip = {ip}; return None;");
                terminated = true;
                break;
            };
            count += 1;
            let backedge = branch_target(f, inst).is_some_and(|target| target <= ip as usize);
            if backedge
                || !matches!(
                    inst,
                    I::Nop
                        | I::LoadBool { .. }
                        | I::LoadInt { .. }
                        | I::LoadNull { .. }
                        | I::Clear { .. }
                        | I::ClearSet { .. }
                        | I::UnsetLocal { .. }
                        | I::Jump { .. }
                        | I::ReceiveDefault { .. }
                        | I::ThisOrNull { .. }
                        | I::NewArray { .. }
                )
            {
                let _ = writeln!(out, "                    s.ip = {ip};");
            }
            if backedge {
                let _ = writeln!(out, "                    ctx.committed_backedge()?;");
            }
            let _ = writeln!(out, "                    {}", op.trim_end());
            if matches!(
                inst,
                I::Return { .. }
                    | I::ReturnNull
                    | I::Jump { .. }
                    | I::IncLocalJump { .. }
                    | I::CallMethod { .. }
                    | I::InitCall { .. }
                    | I::InitStaticCall { .. }
            ) {
                terminated = true;
                break;
            }
        }
        if !terminated {
            let _ = writeln!(out, "                    s.ip = {};", block.end);
        }
        out.push_str("                }\n");
    }
    out.push_str("                _ => return None,\n            }\n        }\n    })\n}\n");
    count
}

fn read(reg: Reg) -> String {
    format!("r[{}].as_ref()?", reg.0)
}

fn set(reg: Reg, expression: String) -> String {
    format!("let v = {expression}; direct::set(&mut r[{}], v);", reg.0)
}

fn operation(f: &Function, ip: u32, inst: I, unit: usize, compiled: &[u32]) -> Option<String> {
    Some(match inst {
        I::Nop => String::new(),
        I::LoadNull { dst } => set(dst, "Value::Null".into()),
        I::LoadBool { dst, value } => set(dst, format!("Value::Bool({value})")),
        I::LoadInt { dst, value } => set(dst, format!("Value::Int({value}i64)")),
        I::LoadConst { dst, constant }
        | I::AssignConst {
            local: dst,
            constant,
        } => set(
            dst,
            format!("ctx.direct_const(f, ConstId({}))?", constant.0),
        ),
        I::Move { dst, src } | I::Assign { local: dst, src } => {
            set(dst, format!("direct::copy({})", read(src)))
        }
        I::AssignTake { local, src } => set(local, format!("r[{}].take()?", src.0)),
        I::Clear { reg } | I::UnsetLocal { local: reg } => {
            format!("direct::clear(&mut r[{}]);", reg.0)
        }
        I::ClearSet { registers } => registers
            .iter()
            .map(|reg| format!("direct::clear(&mut r[{}]); ", reg.0))
            .collect(),
        I::Binary { op, dst, lhs, rhs } => set(
            dst,
            format!(
                "direct::binary(BinaryOp::{op:?}, {}, {})?",
                read(lhs),
                read(rhs)
            ),
        ),
        I::BinaryInt { op, dst, lhs, rhs } => set(
            dst,
            format!(
                "direct::binary(BinaryOp::{op:?}, {}, &Value::Int({rhs}i64))?",
                read(lhs)
            ),
        ),
        I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
            let mut line = set(
                local,
                format!(
                    "direct::binary(BinaryOp::{op:?}, {}, {})?",
                    read(local),
                    read(src)
                ),
            );
            if matches!(inst, I::AssignOpTake { .. }) {
                let _ = write!(line, " direct::clear(&mut r[{}]);", src.0);
            }
            line
        }
        I::Unary { op, dst, src } => set(
            dst,
            format!("direct::unary(UnaryOp::{op:?}, {})?", read(src)),
        ),
        I::Cast { to, dst, src } => set(
            dst,
            format!("direct::cast(CastKind::{to:?}, {})?", read(src)),
        ),
        I::IncDecLocal { mode, dst, local } => set(
            dst,
            format!("direct::inc_dec(IncDec::{mode:?}, &mut r[{}])?", local.0),
        ),
        I::IncLocalJump {
            local,
            delta,
            target,
        } => format!(
            "direct::step(&mut r[{}], {delta})?; s.ip = {};",
            local.0, target.0
        ),
        I::Jump { target } => format!("s.ip = {};", target.0),
        I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => {
            let invert = if matches!(inst, I::JumpIfNot { .. }) {
                "!"
            } else {
                ""
            };
            format!(
                "if {invert}direct::truthy({}) {{ s.ip = {}; continue; }}",
                read(condition),
                target.0
            )
        }
        I::JumpIfNull { value, target } | I::JumpIfNotNull { value, target } => {
            let invert = if matches!(inst, I::JumpIfNotNull { .. }) {
                "!"
            } else {
                ""
            };
            format!(
                "if {invert}direct::is_null({}) {{ s.ip = {}; continue; }}",
                read(value),
                target.0
            )
        }
        I::BinaryBranch {
            op,
            lhs,
            rhs,
            target,
        }
        | I::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => {
            let invert = if matches!(inst, I::BinaryBranch { .. }) {
                "!"
            } else {
                ""
            };
            format!(
                "if {invert}direct::holds(BinaryOp::{op:?}, {}, {})? {{ s.ip = {}; continue; }}",
                read(lhs),
                read(rhs),
                target.0
            )
        }
        I::BinaryIntBranch {
            op,
            lhs,
            rhs,
            target,
        }
        | I::BinaryIntBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => {
            let invert = if matches!(inst, I::BinaryIntBranch { .. }) {
                "!"
            } else {
                ""
            };
            format!(
                "if {invert}direct::holds(BinaryOp::{op:?}, {}, &Value::Int({rhs}i64))? {{ s.ip = {}; continue; }}",
                read(lhs),
                target.0
            )
        }
        I::ReceiveDefault { param, passed } => format!(
            "if r[{}].is_some() {{ s.ip = {}; continue; }}",
            param.0, passed.0
        ),
        I::CheckType { local, ty } => format!(
            "if !ctx.direct_check_type(f, TypeId({}), r[{}].as_mut()?) {{ return None; }}",
            ty.0, local.0
        ),
        I::InstanceOfBranch { src, class, target }
        | I::InstanceOfBranchIf { src, class, target } => {
            let invert = if matches!(inst, I::InstanceOfBranch { .. }) {
                "!"
            } else {
                ""
            };
            format!(
                "if {invert}ctx.direct_instance_of(f, SymbolId({}), (s.this.as_ref(), s.called), {})? {{ s.ip = {}; continue; }}",
                class.0,
                read(src),
                target.0
            )
        }
        I::Return { src } => format!("return Some(Some(Reg({})));", src.0),
        I::ReturnNull => "return Some(None);".into(),
        I::FetchThis { dst } => set(dst, "direct::copy(s.this.as_ref()?)".into()),
        I::ThisOrNull { dst } => set(
            dst,
            "s.this.as_ref().map_or(Value::Null, direct::copy)".into(),
        ),
        I::Fetch { dst, path, mode } if mode != FetchMode::Destructure => {
            let p = f.paths.get(path.index())?;
            let quiet = mode != FetchMode::Read;
            let value = match (p.base, p.steps.as_slice()) {
                (PathBase::Register(reg), []) if quiet => {
                    format!("r[{}].as_ref().map_or(Value::Null, direct::copy)", reg.0)
                }
                (PathBase::Register(reg), []) => format!("direct::copy({})", read(reg)),
                (PathBase::This { .. }, []) => "direct::copy(s.this.as_ref()?)".to_owned(),
                (PathBase::NamedStaticProperty { .. }, steps) => {
                    let keys = steps
                        .iter()
                        .map(|step| match step {
                            Step::Index(reg) => Some(read(*reg)),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()?;
                    format!(
                        "ctx.direct_static_prop(f, PathId({}), (s.this.as_ref(), s.called), &[{}], {quiet})?",
                        path.0,
                        keys.join(", ")
                    )
                }
                (base, [Step::Property(_), rest @ ..]) => {
                    let obj = object(base)?;
                    if rest.is_empty() {
                        format!("ctx.direct_prop(f, PathId({}), {obj})?", path.0)
                    } else {
                        let keys = rest
                            .iter()
                            .map(|step| match step {
                                Step::Index(reg) => Some(read(*reg)),
                                _ => None,
                            })
                            .collect::<Option<Vec<_>>>()?;
                        format!(
                            "ctx.direct_elements(f, PathId({}), {obj}, &[{}], {quiet})?",
                            path.0,
                            keys.join(", ")
                        )
                    }
                }
                (PathBase::Register(reg), [Step::Index(key)]) => format!(
                    "direct::index({}, {}, FetchMode::{mode:?})?",
                    read(reg),
                    read(*key)
                ),
                _ => return None,
            };
            set(dst, value)
        }
        I::AssignPathFromLocal { path, src, .. } | I::AssignPath { path, src } => {
            let p = f.paths.get(path.index())?;
            let mut line = match (p.base, p.steps.as_slice()) {
                (base, [Step::Property(_)]) => format!(
                    "let v = direct::copy({}); ctx.direct_assign_prop(f, PathId({}), {}, &v)?;",
                    read(src),
                    path.0,
                    object(base)?
                ),
                (PathBase::Register(reg), [Step::Index(key)]) => format!(
                    "let v = direct::copy({}); let k = direct::copy({}); direct::assign_index(&mut r[{}], &k, &v)?;",
                    read(src),
                    read(*key),
                    reg.0
                ),
                _ => return None,
            };
            if let I::AssignPathFromLocal { dst, .. } = inst {
                let _ = write!(line, " direct::set(&mut r[{}], v);", dst.0);
            }
            line
        }
        I::FetchProp {
            dst,
            object,
            path,
            is_this,
            ..
        } => {
            let this = if is_this {
                "s.this.as_ref()?".into()
            } else {
                read(object)
            };
            set(
                dst,
                format!("ctx.direct_prop(f, PathId({}), {this})?", path.0),
            )
        }
        I::AssignProp {
            object,
            path,
            src,
            is_this,
        } => {
            let this = if is_this {
                "s.this.as_ref()?".into()
            } else {
                read(object)
            };
            format!(
                "ctx.direct_assign_prop(f, PathId({}), {this}, {})?;",
                path.0,
                read(src)
            )
        }
        I::InstanceOf { dst, src, class } => set(
            dst,
            format!(
                "Value::Bool(ctx.direct_instance_of(f, SymbolId({}), (s.this.as_ref(), s.called), {})?)",
                class.0,
                read(src)
            ),
        ),
        I::FetchClassName { dst, class } => set(
            dst,
            format!(
                "ctx.direct_class_name(f, SymbolId({}), (s.this.as_ref(), s.called))?",
                class.0
            ),
        ),
        I::FetchNamedClassConstant { dst, class, name } => set(
            dst,
            format!(
                "ctx.direct_class_constant(f, (SymbolId({}), NameId({})), (s.this.as_ref(), s.called))?",
                class.0, name.0
            ),
        ),
        I::FetchConstant { dst, constant } => set(
            dst,
            format!("ctx.direct_constant(f, SymbolId({}))?", constant.0),
        ),
        I::IterStart { iter, src, .. } => format!(
            "ctx.committed_iter_start(s, IterId({}), {})?;",
            iter.0,
            read(src)
        ),
        I::IterNext { iter, value, end } => format!(
            "if !ctx.committed_iter_next(IterId({}), None, Reg({}), r)? {{ s.ip = {}; continue; }}",
            iter.0, value.0, end.0
        ),
        I::IterNextKeyed {
            iter,
            key,
            value,
            end,
        } => format!(
            "if !ctx.committed_iter_next(IterId({}), Some(Reg({})), Reg({}), r)? {{ s.ip = {}; continue; }}",
            iter.0, key.0, value.0, end.0
        ),
        I::IterEnd { iter } => format!("ctx.committed_iter_end(IterId({}))?;", iter.0),
        I::NewArray { dst, capacity } => set(dst, format!("direct::new_array({capacity})")),
        I::ArraySet { array, key, src } => format!(
            "let k = direct::copy({}); let v = direct::copy({}); direct::array_set(&mut r[{}], &k, &v)?;",
            read(key),
            read(src),
            array.0
        ),
        I::ArrayPush { array, src } | I::AppendLocal { local: array, src } => format!(
            "let v = direct::copy({}); direct::array_push(&mut r[{}], &v)?;",
            read(src),
            array.0
        ),
        I::ArrayKeyExists { dst, key, array } => set(
            dst,
            format!(
                "Value::Bool(direct::key_exists({}, {})?)",
                read(key),
                read(array)
            ),
        ),
        I::FetchIndex {
            dst,
            base,
            index,
            mode,
            ..
        } => set(
            dst,
            format!(
                "direct::index({}, {}, FetchMode::{mode:?})?",
                read(base),
                read(index)
            ),
        ),
        I::GuardBuiltin { .. } => format!("if !ctx.direct_builtin(f, {ip}) {{ return None; }}"),
        I::BuiltinUnary { op, dst, src } | I::NamespacedBuiltin { op, dst, src } => set(
            dst,
            format!("direct::builtin({}, {})?", fmt_builtin_unary(op), read(src)),
        ),
        I::CallNativeDirect {
            function,
            args,
            count,
            dst,
            ..
        } => {
            let start = if count == 0 { 0 } else { args.index() };
            let range = format!("{}..{}", start, start + usize::from(count));
            format!(
                "let v = ctx.committed_native(SymbolId({}), &mut r[{range}], Reg({}))?; for a in &mut r[{range}] {{ direct::clear(a); }} direct::set(&mut r[{}], v);",
                function.0, dst.0, dst.0
            )
        }
        I::CallDirect {
            function,
            args,
            count,
            dst,
            by_copy,
            ..
        } if count <= 8 => {
            let values = (0..count)
                .map(|i| format!("Some(direct::copy({}))", read(Reg(args.0 + i))))
                .collect::<Vec<_>>()
                .join(", ");
            let ordinal = function.0 + 1;
            let expected = if compiled.binary_search(&ordinal).is_ok() {
                format!("Some({}_stack)", crate::lower::rust_name(unit, ordinal))
            } else {
                "None".to_owned()
            };
            let consume = if by_copy || count == 0 {
                "&mut []".into()
            } else {
                format!(
                    "&mut r[{}..{}]",
                    args.index(),
                    args.index() + usize::from(count)
                )
            };
            format!(
                "let g = ctx.committed_function(f, FunctionId({}))?; let mut args = [{values}]; {}",
                function.0,
                set(
                    dst,
                    format!(
                        "ctx.committed_call(s, g, ({}, Reg({})), &mut args, {consume}, {expected})?",
                        ip + 1,
                        dst.0
                    )
                )
            )
        }
        I::InitCall { function } => prepared(
            f,
            ip,
            &format!("committed_named(s, SymbolId({})", function.0),
        )?,
        I::InitStaticCall { class, method, .. } => prepared(
            f,
            ip,
            &format!(
                "committed_static(s, (SymbolId({}), SymbolId({}))",
                class.0, method.0
            ),
        )?,
        I::CallMethod { site, dst, .. } => {
            let m = f.method_sites.get(site.index())?;
            if m.arguments > 8 {
                return None;
            }
            let values = f
                .site_arguments
                .get(m.argument_range())?
                .iter()
                .map(|a| format!("Some(direct::copy({}))", read(a.register())))
                .collect::<Vec<_>>()
                .join(", ");
            let consume = if m.receiver_taken {
                format!("&mut r[{}..{}]", m.receiver.0, m.receiver.index() + 1)
            } else {
                "&mut []".into()
            };
            format!(
                "let obj = direct::copy({}); let mut args = [{values}]; {} s.ip = {};",
                read(m.receiver),
                set(
                    dst,
                    format!(
                        "ctx.committed_method(s, MethodSiteId({}), obj, ({}, Reg({})), &mut args, {consume})?",
                        site.0, m.after.0, dst.0
                    )
                ),
                m.after.0
            )
        }
        _ => return None,
    })
}

/// Collapse only non-consuming sends with no observable work. A cache miss
/// leaves Init and every argument intact for the ordinary binder.
fn prepared(f: &Function, ip: u32, call: &str) -> Option<String> {
    let mut args = Vec::new();
    for at in ip + 1..=ip + 9 {
        match *f.instructions.get(at as usize)? {
            I::SendLocal { local: src } | I::SendValue { src, .. } => {
                args.push(format!("Some(direct::copy({}))", read(src)))
            }
            I::SendConst { constant } => args.push(format!(
                "Some(ctx.direct_const(f, ConstId({}))?)",
                constant.0
            )),
            I::Call { dst, .. } => {
                let after = at + 1;
                let op = set(
                    dst,
                    format!("ctx.{call}, ({after}, Reg({})), &mut args)?", dst.0),
                );
                return Some(format!(
                    "let mut args = [{}]; {op} s.ip = {after};",
                    args.join(", ")
                ));
            }
            _ => return None,
        }
    }
    None
}

fn object(base: PathBase) -> Option<String> {
    match base {
        PathBase::Register(reg) => Some(read(reg)),
        PathBase::This { .. } => Some("s.this.as_ref()?".into()),
        _ => None,
    }
}
