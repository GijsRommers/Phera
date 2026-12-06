//! Lowers eligible [`phera_bytecode::Function`] bodies into deterministic,
//! compact, `#![forbid(unsafe_code)]`, Clippy-clean safe Rust source code.

use std::fmt::Write as _;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, CompiledUnit, FetchMode, Function,
    IncDec, Instruction, UnaryOp,
};

use crate::cfg::partition_blocks;

/// Bitset of `phera_bytecode` symbols referenced while lowering a unit so the
/// generated module imports only what it actually uses (zero unused-import
/// warnings).
#[derive(Default, Clone, Copy)]
struct UnitImports(u32);

impl UnitImports {
    const REG: u32 = 1 << 0;
    const CONST_ID: u32 = 1 << 1;
    const BINARY_OP: u32 = 1 << 2;
    const UNARY_OP: u32 = 1 << 3;
    const CAST_KIND: u32 = 1 << 4;
    const INC_DEC: u32 = 1 << 5;
    const FETCH_MODE: u32 = 1 << 6;
    const PATH_ID: u32 = 1 << 7;
    const FUNCTION_ID: u32 = 1 << 8;
    const METHOD_SITE_ID: u32 = 1 << 9;
    const BUILTIN_UNARY: u32 = 1 << 10;
    const TYPE_MASK: u32 = 1 << 11;
    const INSTRUCTION: u32 = 1 << 12;
    const SYMBOL_ID: u32 = 1 << 13;
    const NAME_ID: u32 = 1 << 14;
    const TYPE_ID: u32 = 1 << 15;
    const TARGET: u32 = 1 << 16;
    const ITER_ID: u32 = 1 << 17;
    const CALL_RESULT: u32 = 1 << 18;
    const CLASS_BINDING: u32 = 1 << 19;

    fn add(&mut self, bit: u32) {
        self.0 |= bit;
    }

    fn format_use_line(self) -> Option<String> {
        let items: &[(u32, &str)] = &[
            (Self::BINARY_OP, "BinaryOp"),
            (Self::BUILTIN_UNARY, "BuiltinUnary"),
            (Self::CALL_RESULT, "CallResult"),
            (Self::CAST_KIND, "CastKind"),
            (Self::CLASS_BINDING, "ClassBinding"),
            (Self::CONST_ID, "ConstId"),
            (Self::FETCH_MODE, "FetchMode"),
            (Self::FUNCTION_ID, "FunctionId"),
            (Self::INC_DEC, "IncDec"),
            (Self::INSTRUCTION, "Instruction"),
            (Self::ITER_ID, "IterId"),
            (Self::METHOD_SITE_ID, "MethodSiteId"),
            (Self::NAME_ID, "NameId"),
            (Self::PATH_ID, "PathId"),
            (Self::REG, "Reg"),
            (Self::SYMBOL_ID, "SymbolId"),
            (Self::TARGET, "Target"),
            (Self::TYPE_ID, "TypeId"),
            (Self::TYPE_MASK, "TypeMask"),
            (Self::UNARY_OP, "UnaryOp"),
        ];
        let mut names = Vec::new();
        for &(bit, name) in items {
            if (self.0 & bit) != 0 {
                names.push(name);
            }
        }
        if names.is_empty() {
            return None;
        }
        if names.len() == 1 {
            Some(format!("use phera_bytecode::{};", names[0]))
        } else {
            Some(format!("use phera_bytecode::{{{}}};", names.join(", ")))
        }
    }
}

/// Statistics collected while lowering one unit.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LoweredUnitStats {
    pub lowered_instructions: usize,
    pub fallback_instructions: usize,
}

/// One lowered function ready to register in `NativeAotRegistry`.
#[derive(Debug, Clone)]
pub struct LoweredFunction {
    pub ordinal: u32,
    pub rust_name: String,
    pub php_name: String,
}

/// Complete lowered Rust module source for one PHP [`CompiledUnit`].
#[derive(Debug, Clone)]
pub struct LoweredUnit {
    pub unit_index: usize,
    pub module_name: String,
    pub source_hash: [u8; 16],
    pub file: String,
    pub functions: Vec<LoweredFunction>,
    pub rust_source: String,
    pub stats: LoweredUnitStats,
}

/// Lowers the selected `(ordinal, &Function)` entries of `unit` into one Rust
/// module (`u{unit_index}.rs`).
pub fn lower_unit(
    unit_index: usize,
    source_hash: [u8; 16],
    unit: &CompiledUnit,
    selected: &[(u32, &Function)],
) -> LoweredUnit {
    let module_name = format!("u{unit_index}");
    let mut imports = UnitImports::default();
    let mut bodies = String::new();
    let mut functions = Vec::with_capacity(selected.len());
    let mut stats = LoweredUnitStats::default();

    for &(ordinal, func) in selected {
        let rust_name = format!("phera_aot_u{unit_index}_f{ordinal}");
        let fn_stats = lower_function(&mut bodies, &mut imports, &rust_name, func);
        stats.lowered_instructions += fn_stats.lowered_instructions;
        stats.fallback_instructions += fn_stats.fallback_instructions;
        functions.push(LoweredFunction {
            ordinal,
            rust_name,
            php_name: func.name.clone(),
        });
    }

    let mut rust_source = String::with_capacity(bodies.len() + 256);
    let _ = writeln!(
        rust_source,
        "//! Generated native AOT unit `{}`.",
        unit.file
    );
    let _ = writeln!(rust_source, "//! Do not edit by hand.\n");
    if let Some(use_bc) = imports.format_use_line() {
        let _ = writeln!(rust_source, "{use_bc}");
    }
    let _ = writeln!(
        rust_source,
        "use phera_vm::native_aot::{{CompiledExit, NativeAotCtx}};\n"
    );
    rust_source.push_str(&bodies);

    LoweredUnit {
        unit_index,
        module_name,
        source_hash,
        file: unit.file.clone(),
        functions,
        rust_source,
        stats,
    }
}

fn lower_function(
    out: &mut String,
    imports: &mut UnitImports,
    rust_name: &str,
    function: &Function,
) -> LoweredUnitStats {
    let blocks = partition_blocks(function);
    let mut stats = LoweredUnitStats::default();
    let mut arms = String::new();
    let mut uses_loop = false;

    // First pass: check if the function will ever assign `state` (multiple
    // blocks with fallthrough, any jump/branch, or any variable-next op).
    // We emit into `arms` assuming a loop when `blocks.len() > 1`, or detect
    // straight-line single-block leaf functions cleanly.
    let single_block_leaf =
        blocks.len() == 1 && !block_needs_loop(function, blocks[0].start, blocks[0].end);
    if !single_block_leaf {
        uses_loop = true;
    }

    let insts = &function.instructions;
    for block in &blocks {
        let indent = if uses_loop {
            "            "
        } else {
            "        "
        };
        let arm_indent = if uses_loop { "        " } else { "    " };
        let _ = writeln!(arms, "{arm_indent}{} => {{", block.start);

        let mut terminated = false;
        for ip in block.start..block.end {
            let inst = insts[ip as usize];
            let next_ip = ip + 1;
            let outcome = emit_instruction(
                &mut arms, imports, indent, ip, next_ip, inst, uses_loop, &mut stats,
            );
            if outcome == EmitKind::Terminator {
                terminated = true;
                break;
            }
        }

        if !terminated {
            if (block.end as usize) < insts.len() {
                // Fall through to the next basic block.
                debug_assert!(uses_loop);
                let _ = writeln!(arms, "{indent}state = {};", block.end);
            } else if uses_loop {
                let _ = writeln!(
                    arms,
                    "{indent}return CompiledExit::Interpret {{ ip: {} }};",
                    block.end
                );
            } else {
                let _ = writeln!(
                    arms,
                    "{indent}CompiledExit::Interpret {{ ip: {} }}",
                    block.end
                );
            }
        }

        let _ = writeln!(arms, "{arm_indent}}}");
    }

    let _ = writeln!(out, "// PHP: {}", sanitize_comment(&function.name));
    let _ = writeln!(
        out,
        "pub fn {rust_name}(ctx: &mut NativeAotCtx<'_, '_>, _base: usize, resume: u32) -> CompiledExit {{"
    );
    if uses_loop && arms.contains("state = ") {
        let _ = writeln!(out, "    let mut state = resume;");
        let _ = writeln!(out, "    loop {{");
        let _ = writeln!(out, "        match state {{");
        out.push_str(&arms);
        let _ = writeln!(
            out,
            "            _ => return CompiledExit::Interpret {{ ip: state }},"
        );
        let _ = writeln!(out, "        }}");
        let _ = writeln!(out, "    }}");
    } else {
        let _ = writeln!(out, "    match resume {{");
        out.push_str(&arms);
        let _ = writeln!(
            out,
            "        _ => CompiledExit::Interpret {{ ip: resume }},"
        );
        let _ = writeln!(out, "    }}");
    }
    let _ = writeln!(out, "}}\n");

    stats
}

fn block_needs_loop(function: &Function, start: u32, end: u32) -> bool {
    for ip in start..end {
        match function.instructions[ip as usize] {
            Instruction::Jump { .. }
            | Instruction::JumpIf { .. }
            | Instruction::JumpIfNot { .. }
            | Instruction::JumpIfNull { .. }
            | Instruction::JumpIfNotNull { .. }
            | Instruction::BinaryBranch { .. }
            | Instruction::BinaryBranchIf { .. }
            | Instruction::BinaryIntBranch { .. }
            | Instruction::BinaryIntBranchIf { .. }
            | Instruction::IncLocalJump { .. }
            | Instruction::CallMethod { .. }
            | Instruction::New { .. }
            | Instruction::InitMethodCall { .. }
            | Instruction::InitCall { .. }
            | Instruction::InitStaticCall { .. }
            | Instruction::InitDynamicCall { .. }
            | Instruction::StaticCall { .. }
            | Instruction::ReceiveDefault { .. }
            | Instruction::GuardBuiltin { .. }
            | Instruction::InstanceOfBranch { .. }
            | Instruction::InstanceOfBranchIf { .. }
            | Instruction::IterNext { .. }
            | Instruction::IterNextKeyed { .. } => return true,
            _ => {}
        }
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EmitKind {
    Continue,
    Terminator,
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn emit_instruction(
    out: &mut String,
    imports: &mut UnitImports,
    indent: &str,
    ip: u32,
    next_ip: u32,
    inst: Instruction,
    uses_loop: bool,
    stats: &mut LoweredUnitStats,
) -> EmitKind {
    match inst {
        Instruction::Nop => {
            stats.lowered_instructions += 1;
            EmitKind::Continue
        }

        // ---- Loads & register movement -------------------------------------
        Instruction::LoadInt { dst, value } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if ctx.load_int(Reg({}), {}i64) {{ return CompiledExit::Destructors {{ ip: {next_ip} }}; }}",
                dst.0,
                i64::from(value),
            );
            EmitKind::Continue
        }
        Instruction::LoadBool { dst, value } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if ctx.load_bool(Reg({}), {value}) {{ return CompiledExit::Destructors {{ ip: {next_ip} }}; }}",
                dst.0,
            );
            EmitKind::Continue
        }
        Instruction::LoadNull { dst } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if ctx.load_null(Reg({})) {{ return CompiledExit::Destructors {{ ip: {next_ip} }}; }}",
                dst.0,
            );
            EmitKind::Continue
        }
        Instruction::LoadConst { dst, constant } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            imports.add(UnitImports::CONST_ID);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.load_const(Reg({}), ConstId({})).into_exit({ip}) {{ return exit; }}",
                dst.0, constant.0,
            );
            EmitKind::Continue
        }
        Instruction::AssignConst { local, constant } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            imports.add(UnitImports::CONST_ID);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.assign_const(Reg({}), ConstId({})).into_exit({ip}) {{ return exit; }}",
                local.0, constant.0,
            );
            EmitKind::Continue
        }
        Instruction::Move { dst, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.move_reg(Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                dst.0, src.0,
            );
            EmitKind::Continue
        }
        Instruction::Assign { local, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.assign_reg(Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                local.0, src.0,
            );
            EmitKind::Continue
        }
        Instruction::AssignTake { local, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.assign_take(Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                local.0, src.0,
            );
            EmitKind::Continue
        }
        Instruction::Clear { reg } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if ctx.clear_reg(Reg({})) {{ return CompiledExit::Destructors {{ ip: {next_ip} }}; }}",
                reg.0,
            );
            EmitKind::Continue
        }
        Instruction::UnsetLocal { local } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.unset_local(Reg({})).into_exit({ip}) {{ return exit; }}",
                local.0,
            );
            EmitKind::Continue
        }

        // ---- Scalar & value operators --------------------------------------
        Instruction::Binary { op, dst, lhs, rhs } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.binary_op({}, Reg({}), Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_binary_op(op),
                dst.0,
                lhs.0,
                rhs.0,
            );
            EmitKind::Continue
        }
        Instruction::BinaryInt { op, dst, lhs, rhs } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.binary_int({}, Reg({}), Reg({}), {rhs}i32).into_exit({ip}) {{ return exit; }}",
                fmt_binary_op(op),
                dst.0,
                lhs.0,
            );
            EmitKind::Continue
        }
        Instruction::AssignOp { op, local, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.assign_op({}, Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_binary_op(op),
                local.0,
                src.0,
            );
            EmitKind::Continue
        }
        Instruction::AssignOpTake { op, local, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.assign_op_take({}, Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_binary_op(op),
                local.0,
                src.0,
            );
            EmitKind::Continue
        }
        Instruction::Unary { op, dst, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::UNARY_OP);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.unary_op({}, Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_unary_op(op),
                dst.0,
                src.0,
            );
            EmitKind::Continue
        }
        Instruction::Cast { to, dst, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::CAST_KIND);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.cast({}, Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_cast_kind(to),
                dst.0,
                src.0,
            );
            EmitKind::Continue
        }
        Instruction::IncDecLocal { mode, dst, local } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INC_DEC);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.inc_dec_local({}, Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_inc_dec(mode),
                dst.0,
                local.0,
            );
            EmitKind::Continue
        }

        // ---- Control flow & fused branches ---------------------------------
        Instruction::Jump { target } => {
            stats.lowered_instructions += 1;
            emit_jump_tail(out, indent, ip, target.0);
            EmitKind::Terminator
        }
        Instruction::IncLocalJump {
            local,
            delta,
            target,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if !ctx.inc_local(Reg({}), {delta}i8) {{ return CompiledExit::Interpret {{ ip: {ip} }}; }}",
                local.0,
            );
            emit_jump_tail(out, indent, ip, target.0);
            EmitKind::Terminator
        }
        Instruction::JumpIf { condition, target } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!("ctx.is_truthy(Reg({}))", condition.0),
                true,
                target.0,
            );
            EmitKind::Continue
        }
        Instruction::JumpIfNot { condition, target } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!("ctx.is_truthy(Reg({}))", condition.0),
                false,
                target.0,
            );
            EmitKind::Continue
        }
        Instruction::JumpIfNull { value, target } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!("ctx.is_null(Reg({}))", value.0),
                true,
                target.0,
            );
            EmitKind::Continue
        }
        Instruction::JumpIfNotNull { value, target } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!("ctx.is_null(Reg({}))", value.0),
                false,
                target.0,
            );
            EmitKind::Continue
        }
        Instruction::BinaryBranch {
            op,
            lhs,
            rhs,
            target,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!(
                    "ctx.compare_branch({}, Reg({}), Reg({}))",
                    fmt_binary_op(op),
                    lhs.0,
                    rhs.0,
                ),
                false,
                target.0,
            );
            EmitKind::Continue
        }
        Instruction::BinaryBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!(
                    "ctx.compare_branch({}, Reg({}), Reg({}))",
                    fmt_binary_op(op),
                    lhs.0,
                    rhs.0,
                ),
                true,
                target.0,
            );
            EmitKind::Continue
        }
        Instruction::BinaryIntBranch {
            op,
            lhs,
            rhs,
            target,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!(
                    "ctx.compare_int_branch({}, Reg({}), {rhs}i32)",
                    fmt_binary_op(op),
                    lhs.0,
                ),
                false,
                target.0,
            );
            EmitKind::Continue
        }
        Instruction::BinaryIntBranchIf {
            op,
            lhs,
            rhs,
            target,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            emit_cond_branch(
                out,
                indent,
                ip,
                &format!(
                    "ctx.compare_int_branch({}, Reg({}), {rhs}i32)",
                    fmt_binary_op(op),
                    lhs.0,
                ),
                true,
                target.0,
            );
            EmitKind::Continue
        }

        // ---- Returns -------------------------------------------------------
        Instruction::Return { src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            if uses_loop {
                let _ = writeln!(
                    out,
                    "{indent}return ctx.return_at({ip}, Some(Reg({})));",
                    src.0
                );
            } else {
                let _ = writeln!(out, "{indent}ctx.return_at({ip}, Some(Reg({})))", src.0);
            }
            EmitKind::Terminator
        }
        Instruction::ReturnNull => {
            stats.lowered_instructions += 1;
            if uses_loop {
                let _ = writeln!(out, "{indent}return ctx.return_at({ip}, None);");
            } else {
                let _ = writeln!(out, "{indent}ctx.return_at({ip}, None)");
            }
            EmitKind::Terminator
        }

        // ---- Arrays & unary built-ins --------------------------------------
        Instruction::NewArray { dst, capacity } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.new_array(Reg({}), {capacity}).into_exit({ip}) {{ return exit; }}",
                dst.0,
            );
            EmitKind::Continue
        }
        Instruction::ArrayPush { array, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.array_push(Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                array.0, src.0,
            );
            EmitKind::Continue
        }
        Instruction::ArraySet { array, key, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.array_set(Reg({}), Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                array.0, key.0, src.0,
            );
            EmitKind::Continue
        }
        Instruction::AppendLocal { local, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.append_local(Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                local.0, src.0,
            );
            EmitKind::Continue
        }
        Instruction::ArrayKeyExists { dst, key, array } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.array_key_exists(Reg({}), Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                dst.0, key.0, array.0,
            );
            EmitKind::Continue
        }
        Instruction::BuiltinUnary { op, dst, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BUILTIN_UNARY);
            imports.add(UnitImports::REG);
            if matches!(op, BuiltinUnary::TypeCheck(_)) {
                imports.add(UnitImports::TYPE_MASK);
            }
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.builtin_unary({}, Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_builtin_unary(op),
                dst.0,
                src.0,
            );
            EmitKind::Continue
        }
        Instruction::NamespacedBuiltin { op, dst, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::BUILTIN_UNARY);
            imports.add(UnitImports::REG);
            if matches!(op, BuiltinUnary::TypeCheck(_)) {
                imports.add(UnitImports::TYPE_MASK);
            }
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.namespaced_builtin({}, Reg({}), Reg({})).into_exit({ip}) {{ return exit; }}",
                fmt_builtin_unary(op),
                dst.0,
                src.0,
            );
            EmitKind::Continue
        }
        Instruction::FetchIndex {
            dst,
            base,
            index,
            path,
            mode,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            imports.add(UnitImports::PATH_ID);
            imports.add(UnitImports::FETCH_MODE);
            let _ = writeln!(
                out,
                "{indent}if let Err(exit) = ctx.fetch_index_at({ip}, Reg({}), Reg({}), Reg({}), PathId({}), {}) {{ return exit; }}",
                dst.0,
                base.0,
                index.0,
                path.0,
                fmt_fetch_mode(mode),
            );
            EmitKind::Continue
        }

        // ---- Properties via cached PropSites -------------------------------
        Instruction::FetchProp {
            dst,
            object,
            path,
            mode,
            is_this,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            imports.add(UnitImports::PATH_ID);
            imports.add(UnitImports::FETCH_MODE);
            let _ = writeln!(
                out,
                "{indent}if let Err(exit) = ctx.fetch_prop_at({ip}, Reg({}), Reg({}), PathId({}), {}, {is_this}) {{ return exit; }}",
                dst.0,
                object.0,
                path.0,
                fmt_fetch_mode(mode),
            );
            EmitKind::Continue
        }
        Instruction::AssignProp {
            object,
            src,
            path,
            is_this,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::REG);
            imports.add(UnitImports::PATH_ID);
            let _ = writeln!(
                out,
                "{indent}if let Err(exit) = ctx.assign_prop_at({ip}, Reg({}), Reg({}), PathId({}), {is_this}) {{ return exit; }}",
                object.0, src.0, path.0,
            );
            EmitKind::Continue
        }
        Instruction::IncDecProp {
            dst,
            object,
            path,
            mode,
            is_this,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INC_DEC);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::PATH_ID);
            let _ = writeln!(
                out,
                "{indent}if let Err(exit) = ctx.inc_dec_prop_at({ip}, {}, Reg({}), Reg({}), PathId({}), {is_this}) {{ return exit; }}",
                fmt_inc_dec(mode),
                dst.0,
                object.0,
                path.0,
            );
            EmitKind::Continue
        }

        // ---- Direct & method calls -----------------------------------------
        Instruction::CallDirect {
            function,
            args,
            count,
            dst,
            by_copy,
            ..
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::FUNCTION_ID);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}if let Some(exit) = ctx.call_direct({ip}, FunctionId({}), Reg({}), {count}, {by_copy}, Reg({})) {{ return exit; }}",
                function.0, args.0, dst.0,
            );
            EmitKind::Continue
        }
        Instruction::CallMethod { site, dst, .. } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::METHOD_SITE_ID);
            imports.add(UnitImports::REG);
            let _ = writeln!(
                out,
                "{indent}match ctx.call_method_at({ip}, MethodSiteId({}), Reg({})) {{",
                site.0, dst.0,
            );
            let _ = writeln!(out, "{indent}    Ok(next) => state = next,");
            let _ = writeln!(out, "{indent}    Err(exit) => return exit,");
            let _ = writeln!(out, "{indent}}}");
            EmitKind::Terminator
        }

        // ---- VM-delegated fast instructions via `ctx.vm_step` --------------
        // Branching / skipping VM steps (may return `next != ip + 1`).
        Instruction::New { class } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::SYMBOL_ID);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!("Instruction::New {{ class: SymbolId({}) }}", class.0),
                false,
            );
            EmitKind::Continue
        }
        Instruction::InitMethodCall { receiver, method } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::NAME_ID);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::InitMethodCall {{ receiver: Reg({}), method: NameId({}) }}",
                    receiver.0, method.0,
                ),
                false,
            );
            EmitKind::Continue
        }
        Instruction::ReceiveDefault { param, passed } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::TARGET);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::ReceiveDefault {{ param: Reg({}), passed: Target({}) }}",
                    param.0, passed.0,
                ),
                passed.0 <= ip,
            );
            EmitKind::Continue
        }
        Instruction::GuardBuiltin { function, call } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::SYMBOL_ID);
            imports.add(UnitImports::TARGET);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::GuardBuiltin {{ function: SymbolId({}), call: Target({}) }}",
                    function.0, call.0,
                ),
                call.0 <= ip,
            );
            EmitKind::Continue
        }
        Instruction::InstanceOfBranch { src, class, target } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::SYMBOL_ID);
            imports.add(UnitImports::TARGET);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::InstanceOfBranch {{ src: Reg({}), class: SymbolId({}), target: Target({}) }}",
                    src.0, class.0, target.0,
                ),
                target.0 <= ip,
            );
            EmitKind::Continue
        }
        Instruction::InstanceOfBranchIf { src, class, target } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::SYMBOL_ID);
            imports.add(UnitImports::TARGET);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::InstanceOfBranchIf {{ src: Reg({}), class: SymbolId({}), target: Target({}) }}",
                    src.0, class.0, target.0,
                ),
                target.0 <= ip,
            );
            EmitKind::Continue
        }
        Instruction::IterNext { iter, value, end } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::ITER_ID);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::TARGET);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::IterNext {{ iter: IterId({}), value: Reg({}), end: Target({}) }}",
                    iter.0, value.0, end.0,
                ),
                end.0 <= ip,
            );
            EmitKind::Continue
        }
        Instruction::IterNextKeyed {
            iter,
            key,
            value,
            end,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::ITER_ID);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::TARGET);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::IterNextKeyed {{ iter: IterId({}), key: Reg({}), value: Reg({}), end: Target({}) }}",
                    iter.0, key.0, value.0, end.0,
                ),
                end.0 <= ip,
            );
            EmitKind::Continue
        }

        // Straight-line VM steps (always advance to `ip + 1` on `Ok`).
        Instruction::FetchThis { dst } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!("Instruction::FetchThis {{ dst: Reg({}) }}", dst.0),
            );
            EmitKind::Continue
        }
        Instruction::ThisOrNull { dst } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!("Instruction::ThisOrNull {{ dst: Reg({}) }}", dst.0),
            );
            EmitKind::Continue
        }
        Instruction::Fetch { dst, path, mode } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::PATH_ID);
            imports.add(UnitImports::FETCH_MODE);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::Fetch {{ dst: Reg({}), path: PathId({}), mode: {} }}",
                    dst.0,
                    path.0,
                    fmt_fetch_mode(mode),
                ),
            );
            EmitKind::Continue
        }
        Instruction::AssignPath { path, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::PATH_ID);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::AssignPath {{ path: PathId({}), src: Reg({}) }}",
                    path.0, src.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::AssignPathFromLocal { path, src, dst } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::PATH_ID);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::AssignPathFromLocal {{ path: PathId({}), src: Reg({}), dst: Reg({}) }}",
                    path.0, src.0, dst.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::AssignOpPath { op, dst, path, src } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::BINARY_OP);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::PATH_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::AssignOpPath {{ op: {}, dst: Reg({}), path: PathId({}), src: Reg({}) }}",
                    fmt_binary_op(op),
                    dst.0,
                    path.0,
                    src.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::IncDecPath { mode, dst, path } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::INC_DEC);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::PATH_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::IncDecPath {{ mode: {}, dst: Reg({}), path: PathId({}) }}",
                    fmt_inc_dec(mode),
                    dst.0,
                    path.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::UnsetPath { path } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::PATH_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!("Instruction::UnsetPath {{ path: PathId({}) }}", path.0),
            );
            EmitKind::Continue
        }
        Instruction::InitCall { function } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::SYMBOL_ID);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::InitCall {{ function: SymbolId({}) }}",
                    function.0
                ),
                false,
            );
            EmitKind::Continue
        }
        Instruction::InitStaticCall {
            class,
            method,
            binding,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::SYMBOL_ID);
            imports.add(UnitImports::CLASS_BINDING);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::InitStaticCall {{ class: SymbolId({}), method: SymbolId({}), binding: {} }}",
                    class.0,
                    method.0,
                    fmt_class_binding(binding),
                ),
                false,
            );
            EmitKind::Continue
        }
        Instruction::InitDynamicCall { callee } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::InitDynamicCall {{ callee: Reg({}) }}",
                    callee.0,
                ),
                false,
            );
            EmitKind::Continue
        }
        Instruction::StaticCall {
            class,
            method,
            binding,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::CLASS_BINDING);
            emit_vm_step_branching(
                out,
                indent,
                ip,
                next_ip,
                &format!(
                    "Instruction::StaticCall {{ class: Reg({}), method: Reg({}), binding: {} }}",
                    class.0,
                    method.0,
                    fmt_class_binding(binding),
                ),
                false,
            );
            EmitKind::Continue
        }
        Instruction::SendValue { src, of_call } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::SendValue {{ src: Reg({}), of_call: {of_call} }}",
                    src.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::SendTake { src, of_call } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::SendTake {{ src: Reg({}), of_call: {of_call} }}",
                    src.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::SendLocal { local } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!("Instruction::SendLocal {{ local: Reg({}) }}", local.0),
            );
            EmitKind::Continue
        }
        Instruction::SendConst { constant } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::CONST_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::SendConst {{ constant: ConstId({}) }}",
                    constant.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::SendPath { path } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::PATH_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!("Instruction::SendPath {{ path: PathId({}) }}", path.0),
            );
            EmitKind::Continue
        }
        Instruction::Call { dst, result } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::CALL_RESULT);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::Call {{ dst: Reg({}), result: {} }}",
                    dst.0,
                    fmt_call_result(result),
                ),
            );
            EmitKind::Continue
        }
        Instruction::CallNativeDirect {
            function,
            args,
            count,
            dst,
            result,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::SYMBOL_ID);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::CALL_RESULT);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::CallNativeDirect {{ function: SymbolId({}), args: Reg({}), count: {count}, dst: Reg({}), result: {} }}",
                    function.0,
                    args.0,
                    dst.0,
                    fmt_call_result(result),
                ),
            );
            EmitKind::Continue
        }
        Instruction::CheckType { local, ty } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::TYPE_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::CheckType {{ local: Reg({}), ty: TypeId({}) }}",
                    local.0, ty.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::FetchClassName { dst, class } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::SYMBOL_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::FetchClassName {{ dst: Reg({}), class: SymbolId({}) }}",
                    dst.0, class.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::FetchClassConstant { dst, class, name } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::NAME_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::FetchClassConstant {{ dst: Reg({}), class: Reg({}), name: NameId({}) }}",
                    dst.0, class.0, name.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::FetchNamedClassConstant { dst, class, name } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::SYMBOL_ID);
            imports.add(UnitImports::NAME_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::FetchNamedClassConstant {{ dst: Reg({}), class: SymbolId({}), name: NameId({}) }}",
                    dst.0, class.0, name.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::FetchConstant { dst, constant } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::SYMBOL_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::FetchConstant {{ dst: Reg({}), constant: SymbolId({}) }}",
                    dst.0, constant.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::InstanceOf { dst, src, class } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::SYMBOL_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::InstanceOf {{ dst: Reg({}), src: Reg({}), class: SymbolId({}) }}",
                    dst.0, src.0, class.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::InLiteralArray {
            dst,
            needle,
            haystack,
            strict,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::CONST_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::InLiteralArray {{ dst: Reg({}), needle: Reg({}), haystack: ConstId({}), strict: {strict} }}",
                    dst.0, needle.0, haystack.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::Clone {
            dst,
            src,
            with: None,
        } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::REG);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::Clone {{ dst: Reg({}), src: Reg({}), with: None }}",
                    dst.0, src.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::IterStart { iter, src, end } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::ITER_ID);
            imports.add(UnitImports::REG);
            imports.add(UnitImports::TARGET);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!(
                    "Instruction::IterStart {{ iter: IterId({}), src: Reg({}), end: Target({}) }}",
                    iter.0, src.0, end.0,
                ),
            );
            EmitKind::Continue
        }
        Instruction::IterEnd { iter } => {
            stats.lowered_instructions += 1;
            imports.add(UnitImports::INSTRUCTION);
            imports.add(UnitImports::ITER_ID);
            emit_vm_step_plain(
                out,
                indent,
                ip,
                &format!("Instruction::IterEnd {{ iter: IterId({}) }}", iter.0),
            );
            EmitKind::Continue
        }

        // ---- Exact fallback for every remaining instruction ----------------
        _ => {
            stats.fallback_instructions += 1;
            let _ = writeln!(out, "{indent}ctx.publish_ip({ip});");
            if uses_loop {
                let _ = writeln!(
                    out,
                    "{indent}return CompiledExit::Interpret {{ ip: {ip} }};"
                );
            } else {
                let _ = writeln!(out, "{indent}CompiledExit::Interpret {{ ip: {ip} }}");
            }
            EmitKind::Terminator
        }
    }
}

fn emit_jump_tail(out: &mut String, indent: &str, ip: u32, target: u32) {
    if target <= ip {
        let _ = writeln!(
            out,
            "{indent}if let Some(exit) = ctx.check_yield({target}) {{ return exit; }}"
        );
    }
    let _ = writeln!(out, "{indent}state = {target};");
}

fn emit_cond_branch(
    out: &mut String,
    indent: &str,
    ip: u32,
    expr: &str,
    jump_when: bool,
    target: u32,
) {
    let yield_stmt = if target <= ip {
        format!("if let Some(exit) = ctx.check_yield({target}) {{ return exit; }} ")
    } else {
        String::new()
    };
    let taken = format!("{{ {yield_stmt}state = {target}; continue; }}");
    let _ = writeln!(out, "{indent}match {expr} {{");
    if jump_when {
        let _ = writeln!(out, "{indent}    Some(true) => {taken}");
        let _ = writeln!(out, "{indent}    Some(false) => {{}}");
    } else {
        let _ = writeln!(out, "{indent}    Some(true) => {{}}");
        let _ = writeln!(out, "{indent}    Some(false) => {taken}");
    }
    let _ = writeln!(
        out,
        "{indent}    None => return CompiledExit::Interpret {{ ip: {ip} }},"
    );
    let _ = writeln!(out, "{indent}}}");
}

fn emit_vm_step_plain(out: &mut String, indent: &str, ip: u32, inst_expr: &str) {
    let _ = writeln!(
        out,
        "{indent}if let Err(exit) = ctx.vm_step({ip}, {inst_expr}) {{ return exit; }}"
    );
}

fn emit_vm_step_branching(
    out: &mut String,
    indent: &str,
    ip: u32,
    next_ip: u32,
    inst_expr: &str,
    may_jump_backward: bool,
) {
    let _ = writeln!(out, "{indent}match ctx.vm_step({ip}, {inst_expr}) {{");
    let _ = writeln!(out, "{indent}    Ok(next) => {{");
    let _ = writeln!(out, "{indent}        if next != {next_ip} {{");
    if may_jump_backward {
        let _ = writeln!(
            out,
            "{indent}            if next <= {ip} && let Some(exit) = ctx.check_yield(next) {{ return exit; }}"
        );
    }
    let _ = writeln!(out, "{indent}            state = next;");
    let _ = writeln!(out, "{indent}            continue;");
    let _ = writeln!(out, "{indent}        }}");
    let _ = writeln!(out, "{indent}    }}");
    let _ = writeln!(out, "{indent}    Err(exit) => return exit,");
    let _ = writeln!(out, "{indent}}}");
}

fn sanitize_comment(name: &str) -> String {
    name.replace(['\n', '\r'], " ")
}

fn fmt_binary_op(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "BinaryOp::Add",
        BinaryOp::Subtract => "BinaryOp::Subtract",
        BinaryOp::Multiply => "BinaryOp::Multiply",
        BinaryOp::Divide => "BinaryOp::Divide",
        BinaryOp::Modulo => "BinaryOp::Modulo",
        BinaryOp::Power => "BinaryOp::Power",
        BinaryOp::Concat => "BinaryOp::Concat",
        BinaryOp::BitwiseAnd => "BinaryOp::BitwiseAnd",
        BinaryOp::BitwiseOr => "BinaryOp::BitwiseOr",
        BinaryOp::BitwiseXor => "BinaryOp::BitwiseXor",
        BinaryOp::ShiftLeft => "BinaryOp::ShiftLeft",
        BinaryOp::ShiftRight => "BinaryOp::ShiftRight",
        BinaryOp::LogicalXor => "BinaryOp::LogicalXor",
        BinaryOp::Equal => "BinaryOp::Equal",
        BinaryOp::NotEqual => "BinaryOp::NotEqual",
        BinaryOp::Identical => "BinaryOp::Identical",
        BinaryOp::NotIdentical => "BinaryOp::NotIdentical",
        BinaryOp::Less => "BinaryOp::Less",
        BinaryOp::LessEqual => "BinaryOp::LessEqual",
        BinaryOp::Greater => "BinaryOp::Greater",
        BinaryOp::GreaterEqual => "BinaryOp::GreaterEqual",
        BinaryOp::Spaceship => "BinaryOp::Spaceship",
        BinaryOp::Coalesce => "BinaryOp::Coalesce",
    }
}

fn fmt_unary_op(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Plus => "UnaryOp::Plus",
        UnaryOp::Negate => "UnaryOp::Negate",
        UnaryOp::Not => "UnaryOp::Not",
        UnaryOp::BitwiseNot => "UnaryOp::BitwiseNot",
    }
}

fn fmt_cast_kind(kind: CastKind) -> &'static str {
    match kind {
        CastKind::Bool => "CastKind::Bool",
        CastKind::Int => "CastKind::Int",
        CastKind::Float => "CastKind::Float",
        CastKind::String => "CastKind::String",
        CastKind::Array => "CastKind::Array",
        CastKind::Object => "CastKind::Object",
        CastKind::Void => "CastKind::Void",
    }
}

fn fmt_inc_dec(mode: IncDec) -> &'static str {
    match mode {
        IncDec::PreIncrement => "IncDec::PreIncrement",
        IncDec::PreDecrement => "IncDec::PreDecrement",
        IncDec::PostIncrement => "IncDec::PostIncrement",
        IncDec::PostDecrement => "IncDec::PostDecrement",
    }
}

fn fmt_fetch_mode(mode: FetchMode) -> &'static str {
    match mode {
        FetchMode::Read => "FetchMode::Read",
        FetchMode::Quiet => "FetchMode::Quiet",
        FetchMode::Isset => "FetchMode::Isset",
        FetchMode::Empty => "FetchMode::Empty",
        FetchMode::Destructure => "FetchMode::Destructure",
    }
}

fn fmt_call_result(result: CallResult) -> &'static str {
    match result {
        CallResult::Used => "CallResult::Used",
        CallResult::Discarded => "CallResult::Discarded",
    }
}

fn fmt_class_binding(binding: ClassBinding) -> &'static str {
    match binding {
        ClassBinding::Forward => "ClassBinding::Forward",
        ClassBinding::Explicit => "ClassBinding::Explicit",
    }
}

fn fmt_builtin_unary(op: BuiltinUnary) -> String {
    match op {
        BuiltinUnary::Strlen => "BuiltinUnary::Strlen".to_owned(),
        BuiltinUnary::Count => "BuiltinUnary::Count".to_owned(),
        BuiltinUnary::Sizeof => "BuiltinUnary::Sizeof".to_owned(),
        BuiltinUnary::TypeCheck(mask) => format!("BuiltinUnary::TypeCheck(TypeMask({}))", mask.0),
        BuiltinUnary::IsResource => "BuiltinUnary::IsResource".to_owned(),
        BuiltinUnary::GetType => "BuiltinUnary::GetType".to_owned(),
        BuiltinUnary::GetClass => "BuiltinUnary::GetClass".to_owned(),
        BuiltinUnary::Defined => "BuiltinUnary::Defined".to_owned(),
        BuiltinUnary::ObjectId => "BuiltinUnary::ObjectId".to_owned(),
        BuiltinUnary::StrToLower => "BuiltinUnary::StrToLower".to_owned(),
    }
}
