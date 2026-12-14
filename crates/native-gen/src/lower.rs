//! Lowers eligible [`phera_bytecode::Function`] bodies into deterministic,
//! compact, `#![forbid(unsafe_code)]`, Clippy-clean safe Rust source code.
//!
//! # Shape of a generated function
//!
//! ```text
//! pub fn phera_aot_u0_f3<const G: bool>(ctx, _base, resume) -> CompiledExit {
//!     'b9: { 'b4: { 'b0: {
//!         match resume { 0 => break 'b0, 4 => break 'b4, 9 => break 'b9, _ => .. }
//!     }
//!     // block 0, falls through into block 4
//!     }
//!     // block 4; a forward jump to block 9 is `break 'b9`
//!     }
//!     // block 9
//! }
//! ```
//!
//! Every block start is a place compiled code can be entered or resumed at.
//! The labeled blocks nest so that one `match` on `resume` reaches any of
//! them, a block falls through into the next one with no dispatch at all,
//! and a forward jump is a `break` to the label right before its target.
//! Only a backward jump (a loop) goes round an outer `'dispatch: loop` through the
//! `match` again; that is the one place `state` changes.
//!
//! Every instruction is one call of an out-of-line `NativeAotCtx` helper and
//! one test of its answer, so a PHP function's machine code stays a row of
//! short calls rather than a copy of the interpreter's handlers.
//!
//! `G` is the guard of `Machine::run`. Generated crates instantiate the
//! body for the loop without destructors (`G == false`, every destructor
//! check folds away); the guarded form is only built on request
//! (`--emit-guarded`), and otherwise the guarded loop interprets.
//!
//! A function with a direct form gets a compact unguarded body: it tries
//! the direct form and hands the frame to the interpreter otherwise
//! (`CompiledExit::InterpretFrame`); only the guarded form keeps the
//! canonical code.

use std::fmt::Write as _;

use phera_bytecode::{
    BinaryOp, BuiltinUnary, CallResult, CastKind, ClassBinding, CompiledUnit, FetchMode,
    FinallyEntry, Function, IncDec, Instruction, Reg, UnaryOp,
};

use crate::cfg::partition_blocks;
use crate::direct_lower::{self, DirectSet};
use crate::index::{BodyRef, CallTargets, ProjectIndex};
use crate::switches;

/// The `phera_bytecode` names a generated module may use, with the text that
/// shows a use: the module imports exactly the names its code mentions.
const BYTECODE_NAMES: &[(&str, &str)] = &[
    ("BinaryOp", "BinaryOp::"),
    ("BuiltinUnary", "BuiltinUnary::"),
    ("CallResult", "CallResult::"),
    ("CastKind", "CastKind::"),
    ("ClassBinding", "ClassBinding::"),
    ("ConstId", "ConstId("),
    ("FetchMode", "FetchMode::"),
    ("FinallyEntry", "FinallyEntry::"),
    ("FunctionId", "FunctionId("),
    ("IncDec", "IncDec::"),
    ("IterId", "IterId("),
    ("MethodSiteId", "MethodSiteId("),
    ("NameId", "NameId("),
    ("PathId", "PathId("),
    ("Reg", "Reg("),
    ("StaticId", "StaticId("),
    ("SymbolId", "SymbolId("),
    ("Target", "Target("),
    ("TypeId", "TypeId("),
    ("TypeMask", "TypeMask("),
    ("UnaryOp", "UnaryOp::"),
];

/// Statistics collected while lowering one unit.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LoweredUnitStats {
    pub lowered_instructions: usize,
    pub fallback_instructions: usize,
    /// Calls that call the body they are expected to reach directly
    /// (another file's function, a method of `$this`'s class, ...).
    pub known_calls: usize,
    /// `switch` statements dispatched with one `match`.
    pub switches: usize,
    /// Functions that also got a direct form (Rust locals, Rust calls).
    pub direct_functions: usize,
    /// Calls from canonical bodies that try a callee's direct form first.
    pub direct_calls: usize,
}

/// One lowered function ready to register in `NativeAotRegistry`.
#[derive(Debug, Clone)]
pub struct LoweredFunction {
    pub ordinal: u32,
    pub rust_name: String,
    pub php_name: String,
    /// The restart tally of the function's direct form (a static of its
    /// unit's module), when it has one: its unguarded body is then compact
    /// and registers with `CompiledBodyPair::compact`.
    pub restarts: Option<String>,
    /// Whether the direct form is a leaf (no PHP call, no loop): its body
    /// registers with `.leaf()`, and the interpreter runs the function.
    pub leaf: bool,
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

/// The Rust name of the generated body of the function at `ordinal` (`0` =
/// `{main}`, `1..=N` = `unit.functions[ordinal - 1]`) of unit `unit_index`.
pub(crate) fn rust_name(unit_index: usize, ordinal: u32) -> String {
    format!("phera_aot_u{unit_index}_f{ordinal}")
}

/// Lowers the selected `(ordinal, &Function)` entries of `unit` into one Rust
/// module (`u{unit_index}.rs`).
pub fn lower_unit(
    unit_index: usize,
    source_hash: [u8; 16],
    unit: &CompiledUnit,
    selected: &[(u32, &Function)],
    index: &ProjectIndex,
    direct: &DirectSet,
    locals: bool,
) -> LoweredUnit {
    let module_name = format!("u{unit_index}");
    let mut bodies = String::new();
    let mut functions = Vec::with_capacity(selected.len());
    let mut stats = LoweredUnitStats::default();

    // Ordinals with a generated body: a direct call to one of them calls its
    // Rust function itself, which the optimizer may inline.
    let compiled: Vec<u32> = selected.iter().map(|&(ordinal, _)| ordinal).collect();

    for &(ordinal, func) in selected {
        let rust_name = rust_name(unit_index, ordinal);
        let class = index.class_of(BodyRef {
            unit: unit_index,
            ordinal,
        });
        let targets = CallTargets::find(index, unit, func, class);
        let fn_stats = lower_function(
            &mut bodies,
            FunctionContext {
                unit_index,
                unit,
                compiled: &compiled,
                targets: &targets,
                direct,
                locals,
            },
            (ordinal, &rust_name),
            func,
        );
        let own = BodyRef {
            unit: unit_index,
            ordinal,
        };
        let leaf = direct
            .get(own)
            .is_some_and(direct_lower::DirectShape::is_leaf);
        let restarts = direct.get(own).map(|_| {
            direct_lower::lower_direct(&mut bodies, (unit_index, unit), (ordinal, func), direct);
            stats.direct_functions += 1;
            direct_lower::restarts_path(own, unit_index)
        });
        stats.lowered_instructions += fn_stats.lowered_instructions;
        stats.fallback_instructions += fn_stats.fallback_instructions;
        stats.known_calls += fn_stats.known_calls;
        stats.switches += fn_stats.switches;
        stats.direct_calls += fn_stats.direct_calls;
        functions.push(LoweredFunction {
            ordinal,
            rust_name,
            php_name: func.name.clone(),
            restarts,
            leaf,
        });
    }

    let mut rust_source = String::with_capacity(bodies.len() + 256);
    let _ = writeln!(
        rust_source,
        "//! Generated native AOT unit `{}`.",
        sanitize_comment(&unit.file)
    );
    let _ = writeln!(rust_source, "//! Do not edit by hand.\n");
    let used: Vec<&str> = BYTECODE_NAMES
        .iter()
        .filter(|(_, marker)| bodies.contains(marker))
        .map(|&(name, _)| name)
        .collect();
    match used.as_slice() {
        [] => {}
        [one] => {
            let _ = writeln!(rust_source, "use phera_bytecode::{one};");
        }
        many => {
            let _ = writeln!(rust_source, "use phera_bytecode::{{{}}};", many.join(", "));
        }
    }
    let direct_names: Vec<&str> = [
        ("self", "direct::"),
        ("DirectClass", "DirectClass"),
        ("DirectFn", "DirectFn"),
        ("DirectThis", "DirectThis::"),
        ("Iter", "Iter::new()"),
        ("Restarts", "Restarts::new()"),
        ("Value", "Option<Value>"),
    ]
    .iter()
    .filter(|(_, marker)| bodies.contains(marker))
    .map(|&(name, _)| name)
    .collect();
    if !direct_names.is_empty() {
        let _ = writeln!(
            rust_source,
            "use phera_vm::native_aot::direct::{{{}}};",
            direct_names.join(", ")
        );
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

/// What lowering one function needs to know about its file and the build.
#[derive(Clone, Copy)]
struct FunctionContext<'a> {
    unit_index: usize,
    unit: &'a CompiledUnit,
    /// Ordinals of the unit with a generated body, ascending.
    compiled: &'a [u32],
    /// The body each call of the function is expected to reach.
    targets: &'a CallTargets,
    /// The functions of the build with a direct form.
    direct: &'a DirectSet,
    locals: bool,
}

fn lower_function(
    out: &mut String,
    context: FunctionContext<'_>,
    (ordinal, rust_name): (u32, &str),
    function: &Function,
) -> LoweredUnitStats {
    let mut blocks = partition_blocks(function);
    if context.locals {
        // Keep the original AssignTake entry for the shadowed call and
        // warning replay. The successful direct arm jumps past the store.
        let mut extra = Vec::new();
        for block in &mut blocks {
            if block.end > block.start + 1
                && matches!(
                    function.instructions[block.start as usize],
                    Instruction::AssignTake { .. }
                )
            {
                extra.push(crate::cfg::BasicBlock {
                    start: block.start + 1,
                    end: block.end,
                });
                block.end = block.start + 1;
            }
        }
        blocks.extend(extra);
        blocks.sort_unstable_by_key(|b| b.start);
    }
    let insts = &function.instructions;

    // Which instructions start a block, one bit each.
    let mut starts = vec![0u64; insts.len().div_ceil(64) + 1];
    for block in &blocks {
        let ip = block.start as usize;
        starts[ip / 64] |= 1 << (ip % 64);
    }

    let mut emitter = Emitter {
        out: String::new(),
        function,
        context,
        starts,
        block_start: 0,
        uses_loop: false,
        stats: LoweredUnitStats::default(),
    };

    for block in &blocks {
        emitter.block_start = block.start;
        let _ = writeln!(emitter.out, "    }}");
        let mut terminated = false;
        let mut ip = block.start;
        while ip < block.end {
            // A run of `Clear`s (the temporaries a statement leaves) is one
            // call.
            let clears = emitter.clear_run(ip, block.end);
            if clears > 1 {
                emitter.clear_registers(ip, clears);
                ip += clears;
                continue;
            }
            if context.locals
                && let Some(next) = emitter.local_call(ip, block.end)
            {
                emitter.stats.lowered_instructions += (next - ip) as usize;
                ip = next;
                continue;
            }
            if context.locals
                && let Some(next) = emitter.scalar_run(ip, block.end)
            {
                emitter.stats.lowered_instructions += (next - ip) as usize;
                ip = next;
                continue;
            }
            emitter.switch_dispatch(ip);
            if emitter.instruction(ip, insts[ip as usize]) == Flow::Leaves {
                terminated = true;
                break;
            }
            ip += 1;
        }
        // A block that ends without leaving falls through into the next one;
        // the last block falls off the end of the code.
        if !terminated && block.end as usize >= insts.len() {
            let _ = writeln!(
                emitter.out,
                "    return CompiledExit::Interpret {{ ip: {} }};",
                block.end
            );
        }
    }

    let state = if emitter.uses_loop { "state" } else { "resume" };
    let _ = writeln!(out, "// PHP: {}", sanitize_comment(&function.name));
    let _ = writeln!(
        out,
        "pub fn {rust_name}<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit {{"
    );
    if context.locals
        && insts
            .iter()
            .any(|op| matches!(op, Instruction::GuardBuiltin { .. }))
    {
        out.push_str("    let bound_groups = ctx.bound_builtin_groups();\n");
    }
    let own = BodyRef {
        unit: context.unit_index,
        ordinal,
    };
    if let Some(shape) = context.direct.get(own) {
        // Entered with a frame: the direct form computes the result first,
        // and the canonical code runs from the start when it restarts.
        // A form that turned itself off costs one load here, before any
        // argument is copied.
        let _ = writeln!(
            out,
            "    if !G && resume == 0 && !{}.off() {{",
            direct_lower::restarts_path(own, context.unit_index)
        );
        let _ = writeln!(out, "        let depth = ctx.direct_depth();");
        let _ = writeln!(out, "        let f = ctx.direct_here();");
        let _ = writeln!(out, "        let called = ctx.direct_called();");
        // `$this` and the parameters the form only reads are lent out of
        // the frame's registers for the call (two moves, no copy), and put
        // back before the frame goes on.
        let _ = writeln!(out, "        let this = ctx.direct_lend_this();");
        for index in (0..shape.params).filter(|&index| shape.borrows(index)) {
            let _ = writeln!(out, "        let l{index} = ctx.direct_lend(Reg({index}));");
        }
        let args: Vec<(String, String)> = (0..shape.params)
            .map(|index| {
                (
                    format!("ctx.direct_copy(Reg({index}))"),
                    format!("l{index}.get()"),
                )
            })
            .collect();
        let call = direct_lower::call_expr(
            own,
            shape,
            context.unit_index,
            ("f", "this.get()", "called"),
            &args,
        );
        let _ = writeln!(out, "        let value = {call};");
        for index in (0..shape.params).filter(|&index| shape.borrows(index)) {
            let _ = writeln!(out, "        ctx.direct_unlend(Reg({index}), l{index});");
        }
        let _ = writeln!(out, "        ctx.direct_unlend_this(this);");
        let _ = writeln!(
            out,
            "        if let Some(value) = value {{ return ctx.direct_entered({}, value); }}",
            insts.len().saturating_sub(1)
        );
        let _ = writeln!(out, "    }}");
        // A compact body: the interpreter runs what the direct form leaves
        // (a restart, a form that is off, a frame resumed after a call), so
        // the canonical code is not built a second time beside the direct
        // form. Only the guarded loop, which never runs direct forms, keeps
        // the canonical code.
        let _ = writeln!(
            out,
            "    if !G {{ return CompiledExit::InterpretFrame {{ ip: resume }}; }}"
        );
    }
    if emitter.uses_loop {
        let _ = writeln!(out, "    let mut state = resume;");
        let _ = writeln!(out, "    'dispatch: loop {{");
    }
    for block in blocks.iter().rev() {
        let _ = write!(out, "    'b{}: {{", block.start);
    }
    out.push('\n');
    let _ = writeln!(out, "    match {state} {{");
    for block in &blocks {
        let _ = writeln!(out, "        {} => break 'b{},", block.start, block.start);
    }
    let _ = writeln!(
        out,
        "        _ => return CompiledExit::Interpret {{ ip: {state} }},"
    );
    let _ = writeln!(out, "    }}");
    out.push_str(&emitter.out);
    if emitter.uses_loop {
        let _ = writeln!(out, "    }}");
    }
    let _ = writeln!(out, "}}\n");

    emitter.stats
}

/// Whether control goes on after an instruction's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    /// The next instruction's code runs next (possibly in the next block).
    Continues,
    /// The code always jumps or leaves; the block ends here.
    Leaves,
}

/// Writes the code of one function's instructions.
struct Emitter<'a> {
    out: String,
    function: &'a Function,
    context: FunctionContext<'a>,
    /// Bitset of the instructions that start a block.
    starts: Vec<u64>,
    /// The start of the block being written.
    block_start: u32,
    /// Whether a backward jump needs the outer `loop`.
    uses_loop: bool,
    stats: LoweredUnitStats,
}

impl<'a> Emitter<'a> {
    /// Only fuse within one resume block. A guard failure before the
    /// first store can retry the original instruction without replaying PHP.
    fn scalar_run(&mut self, ip: u32, end: u32) -> Option<u32> {
        use Instruction as I;
        let code = &self.function.instructions;
        if end - ip < 2 {
            return None;
        }
        let first = code[ip as usize];
        if let I::LoadConst { dst, constant } = first {
            let branch = code[ip as usize + 1];
            let (I::BinaryBranch {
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
            }) = branch
            else {
                return None;
            };
            if rhs != dst
                || !matches!(op, BinaryOp::Identical | BinaryOp::NotIdentical)
                || !matches!(
                    self.context.unit.constants.get(constant.index()),
                    Some(phera_bytecode::Constant::String(_))
                )
            {
                return None;
            }
            let when = matches!(branch, I::BinaryBranchIf { .. }) == (op == BinaryOp::Identical);
            self.conditional(
                ip + 1,
                &format!(
                    "ctx.literal_identical({ip}, Reg({}), ConstId({}), Reg({}))",
                    dst.0, constant.0, lhs.0
                ),
                when,
                target.0,
            );
            return Some(ip + 2);
        }
        let I::BinaryInt { dst, lhs, .. } = first else {
            return None;
        };
        if dst.index() < self.function.locals.len() {
            return None;
        }
        // Parameters can have been reassigned or aliased, even with a
        // declaration. Guard the input once and propagate i64 only along
        // the chain of checked operations overwriting this same temporary.
        let float = self
            .function
            .parameters
            .get(lhs.index())
            .and_then(|param| param.ty)
            .and_then(|ty| self.context.unit.types.get(ty.index()))
            .is_some_and(|ty| ty.mask == phera_bytecode::TypeMask::FLOAT && ty.classes.is_empty());
        let mut next = ip;
        let mut expr = if float {
            format!("ctx.get_float(Reg({}))", lhs.0)
        } else {
            format!("ctx.switch_int(Reg({}))", lhs.0)
        };
        // Bound both Rust expression nesting and LLVM's work on long chains.
        while next < end && next - ip < 8 {
            let I::BinaryInt {
                dst: out,
                lhs: input,
                op,
                rhs,
            } = code[next as usize]
            else {
                break;
            };
            if out != dst || (next != ip && input != dst) {
                break;
            }
            let (method, operator) = match op {
                BinaryOp::Add => ("checked_add", "+"),
                BinaryOp::Subtract => ("checked_sub", "-"),
                BinaryOp::Multiply => ("checked_mul", "*"),
                _ => break,
            };
            if float {
                let _ = write!(expr, ".map(|v| v {operator} ({rhs}f64))");
            } else {
                let _ = write!(expr, ".and_then(|v| v.{method}({rhs}i64))");
            }
            next += 1;
        }
        if next - ip < 2 {
            return None;
        }
        // A guarded release may have to run a destructor between stores.
        self.line(&format!("if G {{ return ctx.interpret_at({ip}); }}"));
        self.line(&format!(
            "let Some(value) = {expr} else {{ return ctx.interpret_at({ip}); }};"
        ));
        let store = if float { "load_float" } else { "load_int" };
        self.line(&format!("ctx.{store}(Reg({}), value);", dst.0));
        Some(next)
    }

    /// Fold a straight-line prefix of dedicated argument definitions. No
    /// entry into the middle, no reads of an earlier temporary, and no
    /// operation that can transfer control before the call.
    fn local_call(&mut self, ip: u32, end: u32) -> Option<u32> {
        use Instruction as I;
        let code = &self.function.instructions;
        // MakeReference has a resume entry at the call. Keep that
        // standalone call for the first binding or an interpreter resume.
        let across_reference = matches!(code.get(end as usize - 1), Some(I::MakeReference { .. }))
            && matches!(code.get(end as usize), Some(I::CallNativeDirect { .. }))
            && self.is_block_start(end + 1);
        let stop = (end + u32::from(across_reference)).min(ip + 5);
        let offset = code[ip as usize..stop as usize]
            .iter()
            .position(|op| matches!(op, I::CallNativeDirect { .. }))?;
        let call = ip + offset as u32;
        let I::CallNativeDirect {
            function,
            args,
            count,
            dst,
            ..
        } = code[call as usize]
        else {
            return None;
        };
        if offset == 0 || offset != usize::from(count) {
            return None;
        }
        let mut operands = String::new();
        for (i, &op) in code[ip as usize..call as usize].iter().enumerate() {
            let (target, expr) = match op {
                I::Move { dst, src }
                    if src.index() < args.index() || src.index() >= args.index() + offset =>
                {
                    (dst, format!("Copy(Reg({}))", src.0))
                }
                I::LoadInt { dst, value } => (dst, format!("Int({value})")),
                I::LoadConst { dst, constant } => {
                    (dst, format!("Constant(ConstId({}))", constant.0))
                }
                I::MakeReference { dst, path } if i + 1 == offset => {
                    let path = self.function.paths.get(path.index())?;
                    let phera_bytecode::PathBase::Register(local) = path.base else {
                        return None;
                    };
                    if !path.steps.is_empty() || local.index() >= args.index() {
                        return None;
                    }
                    (dst, format!("Reference(Reg({}))", local.0))
                }
                _ => return None,
            };
            if target.index() != args.index() + i {
                return None;
            }
            let _ = write!(operands, "phera_vm::native_aot::Operand::{expr},");
        }
        self.line(&format!(
            "let v{call} = match ctx.local_call({ip}, SymbolId({}), Reg({}), Reg({}), &[{operands}]) {{ Ok(v) => v, Err(exit) => return exit }};",
            function.0, args.0, dst.0
        ));
        if call + 1 == end
            && let Some(&I::Jump { target }) = code.get(call as usize + 1)
            && target.0 > call + 1
            && let Some(&I::AssignTake { local, src }) = code.get(target.index())
            && src == dst
            && local != dst
            && self.is_block_start(target.0 + 1)
        {
            self.plain(&format!(
                "ctx.local_assign({call}, Reg({}), v{call}, {}, Reg({}))",
                dst.0, target.0, local.0
            ));
            self.line(&format!("break 'b{};", target.0 + 1));
        } else {
            self.plain(&format!(
                "ctx.local_result({call}, Reg({}), v{call})",
                dst.0
            ));
        }
        if call == end {
            self.line(&format!("break 'b{};", call + 1));
        }
        Some(end.min(call + 1))
    }

    fn is_block_start(&self, ip: u32) -> bool {
        let ip = ip as usize;
        self.starts
            .get(ip / 64)
            .is_some_and(|word| word & (1 << (ip % 64)) != 0)
    }

    /// The statement that continues at `target` from the instruction at `ip`:
    /// a `break` forward, a round of the loop backward (counted as work, so a
    /// long loop still hands over to other tasks).
    fn goto(&mut self, ip: u32, target: u32) -> String {
        if !self.is_block_start(target) {
            return format!("return CompiledExit::Interpret {{ ip: {target} }};");
        }
        if target > self.block_start {
            return format!("break 'b{target};");
        }
        self.uses_loop = true;
        if target <= ip {
            format!(
                "if let Some(exit) = ctx.check_yield({target}) {{ return exit; }} state = {target}; continue 'dispatch;"
            )
        } else {
            format!("state = {target}; continue 'dispatch;")
        }
    }

    fn line(&mut self, text: &str) {
        self.out.push_str("    ");
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// `expr` answers whether a destructor became due.
    fn destructors(&mut self, ip: u32, expr: &str) -> Flow {
        self.line(&format!(
            "if {expr} {{ return CompiledExit::Destructors {{ ip: {} }}; }}",
            ip + 1
        ));
        Flow::Continues
    }

    /// `expr` answers `Result<(), CompiledExit>`, continuing at `ip + 1`.
    fn plain(&mut self, expr: &str) -> Flow {
        self.line(&format!("if let Err(exit) = {expr} {{ return exit; }}"));
        Flow::Continues
    }

    /// `expr` answers `Result<u32, CompiledExit>`: where to go on, one of
    /// `ip + 1` (fall through) and the `targets` the instruction can jump to.
    /// Any other position (never expected) is left to `Machine::run`.
    fn branching(&mut self, ip: u32, expr: &str, targets: &[u32]) -> Flow {
        let next = ip + 1;
        self.line(&format!("match {expr} {{"));
        self.line(&format!("    Ok({next}) => {{}}"));
        let mut seen = vec![next];
        for &target in targets {
            if seen.contains(&target) {
                continue;
            }
            seen.push(target);
            let goto = self.goto(ip, target);
            self.line(&format!("    Ok({target}) => {{ {goto} }}"));
        }
        self.line("    Ok(next) => return ctx.resume_exit(next),");
        self.line("    Err(exit) => return exit,");
        self.line("}");
        Flow::Continues
    }

    /// A conditional jump: `expr` answers `Result<bool, CompiledExit>`.
    fn conditional(&mut self, ip: u32, expr: &str, jump_when: bool, target: u32) -> Flow {
        let goto = self.goto(ip, target);
        self.line(&format!("match {expr} {{"));
        self.line(&format!("    Ok({jump_when}) => {{ {goto} }}"));
        self.line(&format!("    Ok({}) => {{}}", !jump_when));
        self.line("    Err(exit) => return exit,");
        self.line("}");
        Flow::Continues
    }

    fn jump(&mut self, ip: u32, target: u32) -> Flow {
        let goto = self.goto(ip, target);
        self.line(&goto);
        Flow::Leaves
    }

    /// How many `Clear`s follow each other from `ip` in the block that ends
    /// at `end` (0 when the instruction at `ip` is no `Clear`).
    fn clear_run(&self, ip: u32, end: u32) -> u32 {
        let insts = &self.function.instructions;
        (ip..end)
            .take_while(|&at| matches!(insts[at as usize], Instruction::Clear { .. }))
            .count() as u32
    }

    /// One call for the `count` `Clear`s from `ip`.
    fn clear_registers(&mut self, ip: u32, count: u32) {
        let regs: Vec<String> = (ip..ip + count)
            .filter_map(|at| match self.function.instructions[at as usize] {
                Instruction::Clear { reg } => Some(format!("Reg({})", reg.0)),
                _ => None,
            })
            .collect();
        self.plain(&format!("ctx.clear_regs({ip}, &[{}])", regs.join(", ")));
        self.stats.lowered_instructions += count as usize;
    }

    /// Before the first comparison of a `switch` over literal cases, a
    /// `match` that jumps straight to the matching case (or the default),
    /// where the interpreter compares the subject with one case after the
    /// other. The comparisons stay below it for a subject the `match` does
    /// not take.
    fn switch_dispatch(&mut self, ip: u32) {
        if self.int_switch(ip) || self.string_switch(ip) {
            self.stats.switches += 1;
        }
    }

    /// `switch ($op) { case 0: ... }` (see [`switches::int_switch`]).
    fn int_switch(&mut self, ip: u32) -> bool {
        let Some(switch) = switches::int_switch(self.function, ip) else {
            return false;
        };
        self.line(&format!(
            "match ctx.switch_int(Reg({})) {{",
            switch.subject.0
        ));
        for (value, target) in switch.cases {
            let goto = self.goto(ip, target);
            self.line(&format!("    Some({value}) => {{ {goto} }}"));
        }
        if let Some(default) = switch.default {
            let goto = self.goto(ip, default);
            self.line(&format!("    Some(_) => {{ {goto} }}"));
        }
        self.line("    _ => {}");
        self.line("}");
        true
    }

    /// `switch ($name) { case 'year': ... }` (see
    /// [`switches::string_switch`]), emitted at its first comparison. The
    /// `match` leaves the case register holding the case the interpreter's
    /// last comparison loaded.
    fn string_switch(&mut self, ip: u32) -> bool {
        let Some(switch) = switches::string_switch(self.context.unit, self.function, ip, |at| {
            self.is_block_start(at)
        }) else {
            return false;
        };
        let none = u32::MAX;
        let otherwise = if switch.default.is_some() {
            switch.cases.len() as u32
        } else {
            none
        };
        self.line(&format!(
            "let arm = match ctx.switch_str(Reg({})) {{",
            switch.subject.0
        ));
        for (arm, case) in switch.cases.iter().enumerate() {
            self.line(&format!(
                "    Some({}) => {arm}u32,",
                fmt_byte_string(case.bytes)
            ));
        }
        self.line(&format!("    Some(_) => {otherwise},"));
        self.line(&format!("    None => {none},"));
        self.line("};");
        self.line("match arm {");
        let temp = switch.temp.0;
        for (arm, case) in switch.cases.iter().enumerate() {
            let goto = self.goto(ip, case.target);
            if arm == 0 {
                self.line(&format!("    0 => {{ {goto} }}"));
            } else {
                self.line(&format!(
                    "    {arm} => {{ if let Err(exit) = ctx.load_const({}, Reg({temp}), ConstId({})) {{ return exit; }} {goto} }}",
                    case.load_ip, case.constant
                ));
            }
        }
        if let Some(default) = switch.default {
            let (load_ip, constant) = switch.last_load;
            let goto = self.goto(ip, default);
            self.line(&format!(
                "    {otherwise} => {{ if let Err(exit) = ctx.load_const({load_ip}, Reg({temp}), ConstId({constant})) {{ return exit; }} {goto} }}"
            ));
        }
        self.line("    _ => {}");
        self.line("}");
        true
    }

    /// The direct form of a call's expected callee, if it has one.
    fn direct_callee(&self, call: u32) -> Option<(BodyRef, &'a direct_lower::DirectShape)> {
        let callee = self.context.targets.at(call)?;
        Some((callee, self.context.direct.get(callee)?))
    }

    /// Writes the attempt of a direct call before a canonical one: `setup`
    /// binds `g` (the callee) and the `a{i}` arguments, or leaves with
    /// `break 'direct None`; on success `finish` runs, the result goes into
    /// `dst` and the code continues with `then`.
    fn direct_attempt(
        &mut self,
        ip: u32,
        (callee, shape): (BodyRef, &direct_lower::DirectShape),
        (setup, (this, called), argc): (&[String], (&str, &str), usize),
        (finish, dst, then): (&[String], Reg, &str),
    ) {
        let args: Vec<(String, String)> = (0..argc.min(shape.params))
            .map(|index| (format!("Some(a{index})"), format!("Some(&a{index})")))
            .collect();
        let call = direct_lower::call_expr(
            callee,
            shape,
            self.context.unit_index,
            ("g", this, called),
            &args,
        );
        let restarts = direct_lower::restarts_path(callee, self.context.unit_index);
        self.line(&format!("if !G && !{restarts}.off() {{"));
        self.line("    let depth = ctx.direct_depth();");
        self.line("    let f = ctx.direct_here();");
        self.line("    let direct = 'direct: {");
        for line in setup {
            self.line(&format!("        {line}"));
        }
        self.line(&format!("        {call}"));
        self.line("    };");
        self.line("    if let Some(value) = direct {");
        for line in finish {
            self.line(&format!("        {line}"));
        }
        self.line(&format!(
            "        if let Err(exit) = ctx.direct_result({ip}, Reg({}), value) {{ return exit; }}",
            dst.0
        ));
        self.line(&format!("        {then}"));
        self.line("    }");
        self.line("}");
        self.stats.direct_calls += 1;
    }

    /// `CallMethod` of a method with a direct form: tried first.
    fn direct_method_call(&mut self, ip: u32, site_index: usize, dst: Reg) {
        let Some(target) = self.direct_callee(ip) else {
            return;
        };
        let Some(&site) = self.function.method_sites.get(site_index) else {
            return;
        };
        let Some(arguments) = self.function.site_arguments.get(site.argument_range()) else {
            return;
        };
        let argc = arguments.len();
        let expected = direct_lower::expected_body(target.0, self.context.unit_index);
        let mut setup = vec![
            format!(
                "let Some(receiver) = ctx.direct_copy(Reg({})) else {{ break 'direct None }};",
                site.receiver.0
            ),
            format!(
                "let Some(g) = ctx.direct_method(f, MethodSiteId({site_index}), &receiver, {argc}, {expected}) else {{ direct::discard(receiver); break 'direct None }};"
            ),
        ];
        for (index, argument) in arguments.iter().enumerate().take(target.1.params) {
            setup.push(format!(
                "let Some(a{index}) = ctx.direct_copy(Reg({})) else {{ direct::discard(receiver); break 'direct None }};",
                argument.register().0
            ));
        }
        setup.push("let value =".to_owned());
        let mut finish = Vec::new();
        if site.receiver_taken {
            finish.push(format!("ctx.direct_consume(Reg({}));", site.receiver.0));
        }
        let then = self.goto(ip, site.after.0);
        // The call text follows `let value =`; the receiver is let go after.
        self.direct_attempt_with_tail(
            ip,
            target,
            (&setup, ("Some(&receiver)", "DirectClass::NONE"), argc),
            (&finish, dst, &then),
            "direct::discard(receiver); value",
        );
    }

    /// [`Self::direct_attempt`] whose call's value is bound by the last
    /// setup line and answered by `tail`.
    fn direct_attempt_with_tail(
        &mut self,
        ip: u32,
        target: (BodyRef, &direct_lower::DirectShape),
        (setup, (this, called), argc): (&[String], (&str, &str), usize),
        (finish, dst, then): (&[String], Reg, &str),
        tail: &str,
    ) {
        let (callee, shape) = target;
        let args: Vec<(String, String)> = (0..argc.min(shape.params))
            .map(|index| (format!("Some(a{index})"), format!("Some(&a{index})")))
            .collect();
        let call = direct_lower::call_expr(
            callee,
            shape,
            self.context.unit_index,
            ("g", this, called),
            &args,
        );
        let mut setup = setup.to_vec();
        if let Some(last) = setup.last_mut() {
            last.push_str(&format!(" {call};"));
        }
        setup.push(tail.to_owned());
        let restarts = direct_lower::restarts_path(callee, self.context.unit_index);
        self.direct_attempt_raw(ip, &restarts, &setup, (finish, dst, then));
    }

    /// Writes a direct attempt whose `'direct` block is `body`, skipped at
    /// once (before any argument is copied) while the callee's form is off
    /// (`restarts`, its tally).
    fn direct_attempt_raw(
        &mut self,
        ip: u32,
        restarts: &str,
        body: &[String],
        (finish, dst, then): (&[String], Reg, &str),
    ) {
        self.line(&format!("if !G && !{restarts}.off() {{"));
        self.line("    let depth = ctx.direct_depth();");
        self.line("    let f = ctx.direct_here();");
        self.line("    let direct = 'direct: {");
        for line in body {
            self.line(&format!("        {line}"));
        }
        self.line("    };");
        self.line("    if let Some(value) = direct {");
        for line in finish {
            self.line(&format!("        {line}"));
        }
        self.line(&format!(
            "        if let Err(exit) = ctx.direct_result({ip}, Reg({}), value) {{ return exit; }}",
            dst.0
        ));
        self.line(&format!("        {then}"));
        self.line("    }");
        self.line("}");
        self.stats.direct_calls += 1;
    }

    /// `CallDirect` of a function with a direct form: tried first, inside
    /// a block `'c{ip}` that the canonical call closes. Answers whether it
    /// opened that block.
    fn direct_unit_call(
        &mut self,
        ip: u32,
        (function, args, count): (u32, Reg, u16),
        (by_copy, dst): (bool, Reg),
    ) -> bool {
        let callee = BodyRef {
            unit: self.context.unit_index,
            ordinal: function + 1,
        };
        let Some(shape) = self.context.direct.get(callee) else {
            return false;
        };
        let expected = direct_lower::expected_body(callee, self.context.unit_index);
        let argc = count as usize;
        let mut setup = vec![format!(
            "let Some(g) = ctx.direct_function(f, FunctionId({function}), {count}, {expected}) else {{ break 'direct None }};"
        )];
        for index in 0..argc.min(shape.params) {
            setup.push(format!(
                "let Some(a{index}) = ctx.direct_copy(Reg({})) else {{ break 'direct None }};",
                args.0 + index as u16
            ));
        }
        let finish: Vec<String> = if by_copy {
            Vec::new()
        } else {
            (0..count)
                .map(|offset| format!("ctx.direct_consume(Reg({}));", args.0 + offset))
                .collect()
        };
        self.line(&format!("'c{ip}: {{"));
        let then = format!("break 'c{ip};");
        self.direct_attempt(
            ip,
            (callee, shape),
            (&setup, ("None", "DirectClass::NONE"), argc),
            (&finish, dst, &then),
        );
        true
    }

    /// `InitStaticCall` followed only by sends and its `Call`, of a method
    /// with a direct form: tried first, continuing after the `Call`.
    fn direct_static_call(&mut self, ip: u32) {
        use Instruction as I;
        let insts = &self.function.instructions;
        let mut call = ip as usize + 1;
        while matches!(
            insts.get(call),
            Some(
                I::SendLocal { .. }
                    | I::SendValue { .. }
                    | I::SendTake { .. }
                    | I::SendConst { .. }
            )
        ) {
            call += 1;
        }
        let Some(&I::Call { dst, .. }) = insts.get(call) else {
            return;
        };
        let call = call as u32;
        let Some(target) = self.direct_callee(call) else {
            return;
        };
        let argc = (call - ip - 1) as usize;
        let expected = direct_lower::expected_body(target.0, self.context.unit_index);
        let find = if direct_lower::binds_late(self.context.unit, self.function, ip) {
            "direct_late_static"
        } else {
            "direct_static"
        };
        let mut setup = vec![
            "let caller_this = ctx.direct_this();".to_owned(),
            "let caller_called = ctx.direct_called();".to_owned(),
            format!(
                "let Some((g, how, gc)) = ctx.{find}(f, {ip}, ({argc}, {expected}), caller_this.as_ref(), caller_called) else {{ if let Some(this) = caller_this {{ direct::discard(this); }} break 'direct None }};"
            ),
            "let this = match how { DirectThis::None => { if let Some(this) = caller_this { direct::discard(this); } None } DirectThis::Caller => match caller_this { Some(this) => Some(this), None => break 'direct None } };".to_owned(),
        ];
        let mut finish = Vec::new();
        for (index, at) in (ip + 1..call).enumerate() {
            let value = match insts[at as usize] {
                I::SendLocal { local: src } | I::SendValue { src, .. } => {
                    format!("ctx.direct_copy(Reg({}))", src.0)
                }
                I::SendTake { src, .. } => {
                    finish.push(format!("ctx.direct_consume(Reg({}));", src.0));
                    format!("ctx.direct_copy(Reg({}))", src.0)
                }
                I::SendConst { constant } => {
                    format!("ctx.direct_const(f, ConstId({}))", constant.0)
                }
                _ => return,
            };
            if index < target.1.params {
                setup.push(format!(
                    "let Some(a{index}) = {value} else {{ if let Some(this) = this {{ direct::discard(this); }} break 'direct None }};"
                ));
            }
        }
        setup.push("let value =".to_owned());
        let then = self.goto(ip, call + 1);
        self.direct_attempt_with_tail(
            ip,
            target,
            (&setup, ("this.as_ref()", "gc"), argc),
            (&finish, dst, &then),
            "if let Some(this) = this { direct::discard(this); } value",
        );
    }

    #[allow(clippy::too_many_lines)]
    fn instruction(&mut self, ip: u32, inst: Instruction) -> Flow {
        use Instruction as I;
        let flow = match inst {
            I::Nop => Flow::Continues,

            // ---- Loads & register movement ---------------------------------
            I::LoadInt { dst, value } => self.destructors(
                ip,
                &format!("ctx.load_int(Reg({}), {}i64)", dst.0, i64::from(value)),
            ),
            I::LoadBool { dst, value } => {
                self.destructors(ip, &format!("ctx.load_bool(Reg({}), {value})", dst.0))
            }
            I::LoadNull { dst } => self.destructors(ip, &format!("ctx.load_null(Reg({}))", dst.0)),
            I::LoadConst { dst, constant } => self.plain(&format!(
                "ctx.load_const({ip}, Reg({}), ConstId({}))",
                dst.0, constant.0
            )),
            I::AssignConst { local, constant } => self.plain(&format!(
                "ctx.assign_const({ip}, Reg({}), ConstId({}))",
                local.0, constant.0
            )),
            I::Move { dst, src } => self.plain(&format!(
                "ctx.move_reg({ip}, Reg({}), Reg({}))",
                dst.0, src.0
            )),
            I::Assign { local, src } => self.plain(&format!(
                "ctx.assign_reg({ip}, Reg({}), Reg({}))",
                local.0, src.0
            )),
            I::AssignTake { local, src } => self.plain(&format!(
                "ctx.assign_take({ip}, Reg({}), Reg({}))",
                local.0, src.0
            )),
            I::ClearSet { registers } => self.plain(&format!(
                "ctx.clear_set({ip}, phera_bytecode::RegisterSet {{ first: Reg({}), others: {} }})",
                registers.first.0, registers.others,
            )),
            I::Clear { reg } => self.destructors(ip, &format!("ctx.clear_reg(Reg({}))", reg.0)),
            I::UnsetLocal { local } => {
                self.plain(&format!("ctx.unset_local({ip}, Reg({}))", local.0))
            }
            I::FetchThis { dst } => self.plain(&format!("ctx.fetch_this({ip}, Reg({}))", dst.0)),
            I::ThisOrNull { dst } => self.plain(&format!("ctx.this_or_null({ip}, Reg({}))", dst.0)),

            // ---- Scalar & value operators ----------------------------------
            I::Binary {
                op: BinaryOp::Concat,
                dst,
                lhs,
                rhs,
            } => self.plain(&format!(
                "ctx.concat({ip}, Reg({}), Reg({}), Reg({}))",
                dst.0, lhs.0, rhs.0
            )),
            I::Binary {
                op: op @ (BinaryOp::Identical | BinaryOp::NotIdentical),
                dst,
                lhs,
                rhs,
            } => self.plain(&format!(
                "ctx.identical({ip}, Reg({}), (Reg({}), Reg({})), {})",
                dst.0,
                lhs.0,
                rhs.0,
                op == BinaryOp::NotIdentical
            )),
            I::Binary { op, dst, lhs, rhs } => self.plain(&format!(
                "ctx.binary_op({ip}, {}, Reg({}), Reg({}), Reg({}))",
                fmt_binary_op(op),
                dst.0,
                lhs.0,
                rhs.0
            )),
            I::BinaryInt { op, dst, lhs, rhs } => self.plain(&format!(
                "ctx.binary_int({ip}, {}, Reg({}), Reg({}), {rhs}i32)",
                fmt_binary_op(op),
                dst.0,
                lhs.0
            )),
            I::AssignOp {
                op: BinaryOp::Concat,
                local,
                src,
            } => self.plain(&format!(
                "ctx.assign_concat({ip}, Reg({}), Reg({}), false)",
                local.0, src.0
            )),
            I::AssignOpTake {
                op: BinaryOp::Concat,
                local,
                src,
            } => self.plain(&format!(
                "ctx.assign_concat({ip}, Reg({}), Reg({}), true)",
                local.0, src.0
            )),
            I::AssignOp { op, local, src } => self.plain(&format!(
                "ctx.assign_op({ip}, {}, (Reg({}), Reg({})), false)",
                fmt_binary_op(op),
                local.0,
                src.0
            )),
            I::AssignOpTake { op, local, src } => self.plain(&format!(
                "ctx.assign_op({ip}, {}, (Reg({}), Reg({})), true)",
                fmt_binary_op(op),
                local.0,
                src.0
            )),
            I::Unary { op, dst, src } => self.plain(&format!(
                "ctx.unary_op({ip}, {}, Reg({}), Reg({}))",
                fmt_unary_op(op),
                dst.0,
                src.0
            )),
            I::Cast { to, dst, src } => self.plain(&format!(
                "ctx.cast({ip}, {}, Reg({}), Reg({}))",
                fmt_cast_kind(to),
                dst.0,
                src.0
            )),
            I::IncDecLocal { mode, dst, local } => self.plain(&format!(
                "ctx.inc_dec_local({ip}, {}, Reg({}), Reg({}))",
                fmt_inc_dec(mode),
                dst.0,
                local.0
            )),

            // ---- Control flow & fused branches -----------------------------
            I::Jump { target } => self.jump(ip, target.0),
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                self.line(&format!(
                    "if let Err(exit) = ctx.inc_local({ip}, Reg({}), {delta}i8) {{ return exit; }}",
                    local.0
                ));
                self.jump(ip, target.0)
            }
            I::JumpIf { condition, target } => self.conditional(
                ip,
                &format!("ctx.is_truthy({ip}, Reg({}))", condition.0),
                true,
                target.0,
            ),
            I::JumpIfNot { condition, target } => self.conditional(
                ip,
                &format!("ctx.is_truthy({ip}, Reg({}))", condition.0),
                false,
                target.0,
            ),
            I::JumpIfNull { value, target } => self.conditional(
                ip,
                &format!("ctx.is_null({ip}, Reg({}))", value.0),
                true,
                target.0,
            ),
            I::JumpIfNotNull { value, target } => self.conditional(
                ip,
                &format!("ctx.is_null({ip}, Reg({}))", value.0),
                false,
                target.0,
            ),
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => self.conditional(
                ip,
                &format!(
                    "ctx.compare_branch({ip}, {}, Reg({}), Reg({}))",
                    fmt_binary_op(op),
                    lhs.0,
                    rhs.0
                ),
                false,
                target.0,
            ),
            I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => self.conditional(
                ip,
                &format!(
                    "ctx.compare_branch({ip}, {}, Reg({}), Reg({}))",
                    fmt_binary_op(op),
                    lhs.0,
                    rhs.0
                ),
                true,
                target.0,
            ),
            I::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            } => self.conditional(
                ip,
                &format!(
                    "ctx.compare_int_branch({ip}, {}, Reg({}), {rhs}i32)",
                    fmt_binary_op(op),
                    lhs.0
                ),
                false,
                target.0,
            ),
            I::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => self.conditional(
                ip,
                &format!(
                    "ctx.compare_int_branch({ip}, {}, Reg({}), {rhs}i32)",
                    fmt_binary_op(op),
                    lhs.0
                ),
                true,
                target.0,
            ),
            I::InstanceOfBranch { src, class, target } => self.branching(
                ip,
                &format!(
                    "ctx.instance_of_branch({ip}, (Reg({}), SymbolId({})), Target({}), false)",
                    src.0, class.0, target.0
                ),
                &[target.0],
            ),
            I::InstanceOfBranchIf { src, class, target } => self.branching(
                ip,
                &format!(
                    "ctx.instance_of_branch({ip}, (Reg({}), SymbolId({})), Target({}), true)",
                    src.0, class.0, target.0
                ),
                &[target.0],
            ),
            I::ReceiveDefault { param, passed } => self.branching(
                ip,
                &format!(
                    "ctx.receive_default({ip}, Reg({}), Target({}))",
                    param.0, passed.0
                ),
                &[passed.0],
            ),
            I::GuardBuiltin { call, .. } => {
                if self.context.locals {
                    self.line(&format!("if !bound_groups.contains({ip}) {{"));
                }
                let flow = self.branching(ip, &format!("ctx.guard_builtin({ip})"), &[call.0]);
                if self.context.locals {
                    self.line("}");
                }
                flow
            }

            // ---- Returns -----------------------------------------------------
            I::Return { src } => {
                self.line(&format!(
                    "return ctx.return_at({ip}, Some(Reg({})));",
                    src.0
                ));
                Flow::Leaves
            }
            I::ReturnNull => {
                self.line(&format!("return ctx.return_at({ip}, None);"));
                Flow::Leaves
            }

            // ---- Arrays & unary built-ins ------------------------------------
            I::NewArray { dst, capacity } => {
                self.plain(&format!("ctx.new_array({ip}, Reg({}), {capacity})", dst.0))
            }
            I::ArrayPush { array, src } => self.plain(&format!(
                "ctx.array_push({ip}, Reg({}), Reg({}))",
                array.0, src.0
            )),
            I::ArraySet { array, key, src } => self.plain(&format!(
                "ctx.array_set({ip}, Reg({}), Reg({}), Reg({}))",
                array.0, key.0, src.0
            )),
            I::AppendLocal { local, src } => self.plain(&format!(
                "ctx.append_local({ip}, Reg({}), Reg({}))",
                local.0, src.0
            )),
            I::ArrayKeyExists { dst, key, array } => self.plain(&format!(
                "ctx.array_key_exists({ip}, Reg({}), Reg({}), Reg({}))",
                dst.0, key.0, array.0
            )),
            // A namespaced built-in runs behind its `GuardBuiltin`, as the
            // plain one does.
            I::BuiltinUnary { op, dst, src } | I::NamespacedBuiltin { op, dst, src } => {
                self.plain(&format!(
                    "ctx.builtin_unary({ip}, {}, Reg({}), Reg({}))",
                    fmt_builtin_unary(op),
                    dst.0,
                    src.0
                ))
            }
            I::FetchIndex {
                dst,
                base,
                index,
                path,
                mode,
            } => self.plain(&format!(
                "ctx.fetch_index_at({ip}, Reg({}), (Reg({}), Reg({})), PathId({}), {})",
                dst.0,
                base.0,
                index.0,
                path.0,
                fmt_fetch_mode(mode)
            )),

            // ---- Properties and paths ----------------------------------------
            I::FetchProp {
                dst,
                object,
                path,
                mode,
                is_this,
            } => self.plain(&format!(
                "ctx.fetch_prop_at({ip}, (Reg({}), Reg({})), PathId({}), {}, {is_this})",
                dst.0,
                object.0,
                path.0,
                fmt_fetch_mode(mode)
            )),
            I::AssignProp {
                object,
                src,
                path,
                is_this,
            } => self.plain(&format!(
                "ctx.assign_prop_at({ip}, (Reg({}), Reg({})), PathId({}), {is_this})",
                object.0, src.0, path.0
            )),
            I::IncDecProp {
                dst,
                object,
                path,
                mode,
                is_this,
            } => self.plain(&format!(
                "ctx.inc_dec_prop_at({ip}, {}, (Reg({}), Reg({})), PathId({}), {is_this})",
                fmt_inc_dec(mode),
                dst.0,
                object.0,
                path.0
            )),
            I::Fetch { dst, path, mode } => self.plain(&format!(
                "ctx.fetch_path({ip}, Reg({}), PathId({}), {})",
                dst.0,
                path.0,
                fmt_fetch_mode(mode)
            )),
            I::AssignPath { path, src } => self.plain(&format!(
                "ctx.assign_path({ip}, PathId({}), Reg({}))",
                path.0, src.0
            )),
            I::AssignPathFromLocal { path, src, dst } => self.plain(&format!(
                "ctx.assign_path_from_local({ip}, PathId({}), Reg({}), Reg({}))",
                path.0, src.0, dst.0
            )),
            I::AssignOpPath { op, dst, path, src } => self.plain(&format!(
                "ctx.assign_op_path({ip}, {}, Reg({}), PathId({}), Reg({}))",
                fmt_binary_op(op),
                dst.0,
                path.0,
                src.0
            )),
            I::IncDecPath { mode, dst, path } => self.plain(&format!(
                "ctx.inc_dec_path({ip}, {}, Reg({}), PathId({}))",
                fmt_inc_dec(mode),
                dst.0,
                path.0
            )),
            I::UnsetPath { path } => {
                self.plain(&format!("ctx.unset_path({ip}, PathId({}))", path.0))
            }

            // ---- Objects, classes, constants, type checks --------------------
            I::New { class } => self.branching(
                ip,
                &format!("ctx.new_object({ip}, SymbolId({}))", class.0),
                &[ip + 2],
            ),
            I::Clone {
                dst,
                src,
                with: None,
            } => self.plain(&format!(
                "ctx.clone_object({ip}, Reg({}), Reg({}))",
                dst.0, src.0
            )),
            I::CheckType { local, ty } => self.plain(&format!(
                "ctx.check_type({ip}, Reg({}), TypeId({}))",
                local.0, ty.0
            )),
            I::FetchClassName { dst, class } => self.plain(&format!(
                "ctx.fetch_class_name({ip}, Reg({}), SymbolId({}))",
                dst.0, class.0
            )),
            I::FetchClassConstant { dst, class, name } => self.plain(&format!(
                "ctx.fetch_class_constant({ip}, Reg({}), Reg({}), NameId({}))",
                dst.0, class.0, name.0
            )),
            I::FetchNamedClassConstant { dst, class, name } => self.plain(&format!(
                "ctx.fetch_named_class_constant({ip}, Reg({}), SymbolId({}), NameId({}))",
                dst.0, class.0, name.0
            )),
            I::FetchConstant { dst, constant } => self.plain(&format!(
                "ctx.fetch_constant({ip}, Reg({}), SymbolId({}))",
                dst.0, constant.0
            )),
            I::InstanceOf { dst, src, class } => self.plain(&format!(
                "ctx.instance_of({ip}, Reg({}), Reg({}), SymbolId({}))",
                dst.0, src.0, class.0
            )),
            I::InLiteralArray {
                dst,
                needle,
                haystack,
                strict,
            } => self.plain(&format!(
                "ctx.in_literal_array({ip}, Reg({}), Reg({}), ConstId({}), {strict})",
                dst.0, needle.0, haystack.0
            )),

            // ---- foreach over arrays -----------------------------------------
            I::IterStart { iter, src, .. } => self.plain(&format!(
                "ctx.iter_start({ip}, IterId({}), Reg({}))",
                iter.0, src.0
            )),
            I::IterNext { iter, value, end } => self.branching(
                ip,
                &format!(
                    "ctx.iter_next({ip}, IterId({}), Reg({}), Target({}))",
                    iter.0, value.0, end.0
                ),
                &[end.0],
            ),
            I::IterNextKeyed {
                iter,
                key,
                value,
                end,
            } => self.branching(
                ip,
                &format!(
                    "ctx.iter_next_keyed({ip}, IterId({}), (Reg({}), Reg({})), Target({}))",
                    iter.0, key.0, value.0, end.0
                ),
                &[end.0],
            ),
            I::IterEnd { iter } => self.plain(&format!("ctx.iter_end({ip}, IterId({}))", iter.0)),

            // ---- finally -------------------------------------------------------
            I::FinallyCall {
                state,
                target,
                reason,
            } => self.branching(
                ip,
                &format!(
                    "ctx.finally_call({ip}, Reg({}), Target({}), {})",
                    state.0,
                    target.0,
                    fmt_finally_entry(reason)
                ),
                &[target.0],
            ),
            I::FinallyReturn { state } => {
                // A `finally` body entered by `FinallyCall` continues after
                // one of the calls that use its state register.
                let returns: Vec<u32> = self
                    .function
                    .instructions
                    .iter()
                    .enumerate()
                    .filter(
                        |(_, inst)| matches!(inst, I::FinallyCall { state: s, .. } if *s == state),
                    )
                    .map(|(call, _)| call as u32 + 1)
                    .collect();
                self.branching(
                    ip,
                    &format!("ctx.finally_return({ip}, Reg({}))", state.0),
                    &returns,
                )
            }
            I::FinallyDiscard { state } => {
                self.plain(&format!("ctx.finally_discard({ip}, Reg({}))", state.0))
            }

            // ---- Calls ---------------------------------------------------------
            I::InitMethodCall { receiver, method } => self.branching(
                ip,
                &format!(
                    "ctx.init_method_call({ip}, Reg({}), NameId({}))",
                    receiver.0, method.0
                ),
                &[ip + 2],
            ),
            I::InitCall { function } => self.branching(
                ip,
                &format!("ctx.init_call({ip}, SymbolId({}))", function.0),
                &[ip + 2],
            ),
            I::InitStaticCall {
                class,
                method,
                binding,
            } => {
                self.direct_static_call(ip);
                self.branching(
                    ip,
                    &format!(
                        "ctx.init_static_call({ip}, (SymbolId({}), SymbolId({})), {})",
                        class.0,
                        method.0,
                        fmt_class_binding(binding)
                    ),
                    &[ip + 2, ip + 3],
                )
            }
            I::InitDynamicCall { callee } => self.branching(
                ip,
                &format!("ctx.init_dynamic_call({ip}, Reg({}))", callee.0),
                &[ip + 2, ip + 3],
            ),
            I::StaticCall {
                class,
                method,
                binding,
            } => self.branching(
                ip,
                &format!(
                    "ctx.static_call({ip}, (Reg({}), Reg({})), {})",
                    class.0,
                    method.0,
                    fmt_class_binding(binding)
                ),
                &[ip + 2, ip + 3],
            ),
            I::SendValue { src, .. } => {
                self.plain(&format!("ctx.send_value({ip}, Reg({}))", src.0))
            }
            I::SendTake { src, .. } => self.plain(&format!("ctx.send_take({ip}, Reg({}))", src.0)),
            I::SendLocal { local } => {
                self.plain(&format!("ctx.send_local({ip}, Reg({}))", local.0))
            }
            I::SendConst { constant } => {
                self.plain(&format!("ctx.send_const({ip}, ConstId({}))", constant.0))
            }
            I::SendPath { path } => self.plain(&format!("ctx.send_path({ip}, PathId({}))", path.0)),
            I::Call { dst, .. } => match self.context.targets.at(ip) {
                Some(callee) => {
                    self.stats.known_calls += 1;
                    self.plain(&format!(
                        "ctx.call_prepared_known({ip}, Reg({}), {}::<G>)",
                        dst.0,
                        callee.path_from(self.context.unit_index)
                    ))
                }
                None => self.plain(&format!("ctx.call_prepared({ip}, Reg({}))", dst.0)),
            },
            I::CallNativeDirect {
                function,
                args,
                count,
                dst,
                result,
            } => self.plain(&format!(
                "ctx.call_native_direct({ip}, SymbolId({}), (Reg({}), {count}), Reg({}), {})",
                function.0,
                args.0,
                dst.0,
                fmt_call_result(result)
            )),
            I::CallDirect {
                function,
                args,
                count,
                dst,
                by_copy,
                ..
            } => {
                // `FunctionId(k)` is the unit's function `k`, ordinal `k + 1`.
                let ordinal = function.0 + 1;
                let direct = self.direct_unit_call(ip, (function.0, args, count), (by_copy, dst));
                let flow = if self.context.compiled.binary_search(&ordinal).is_ok() {
                    self.plain(&format!(
                        "ctx.call_direct_compiled({ip}, FunctionId({}), (Reg({}), {count}), ({by_copy}, Reg({})), {}::<G>)",
                        function.0,
                        args.0,
                        dst.0,
                        rust_name(self.context.unit_index, ordinal)
                    ))
                } else {
                    self.plain(&format!(
                        "ctx.call_direct({ip}, FunctionId({}), (Reg({}), {count}), {by_copy}, Reg({}))",
                        function.0, args.0, dst.0
                    ))
                };
                if direct {
                    self.line("}");
                }
                flow
            }
            I::CallMethod { site, dst, .. } => {
                let after = self
                    .function
                    .method_sites
                    .get(site.index())
                    .map(|site| site.after.0);
                self.direct_method_call(ip, site.index(), dst);
                let call = match self.context.targets.at(ip) {
                    Some(callee) => {
                        self.stats.known_calls += 1;
                        format!(
                            "ctx.call_method_known({ip}, MethodSiteId({}), Reg({}), {}::<G>)",
                            site.0,
                            dst.0,
                            callee.path_from(self.context.unit_index)
                        )
                    }
                    None => format!(
                        "ctx.call_method_at({ip}, MethodSiteId({}), Reg({}))",
                        site.0, dst.0
                    ),
                };
                self.branching(ip, &call, after.as_slice())
            }

            // `$object->$name(...)`: the computed name resolved in the loop.
            I::DynamicMethodCall { receiver, method } => self.branching(
                ip,
                &format!(
                    "ctx.dynamic_method_call({ip}, Reg({}), Reg({}))",
                    receiver.0, method.0
                ),
                &[ip + 2],
            ),
            I::SendSpread { src } => self.plain(&format!("ctx.send_spread({ip}, Reg({}))", src.0)),
            // `static $cache = [...];` once the static has its value; the
            // first run, the initializer, is the interpreter's.
            I::BindStatic {
                local,
                variable,
                initialized,
            } => self.branching(
                ip,
                &format!(
                    "ctx.bind_static({ip}, Reg({}), StaticId({}), Target({}))",
                    local.0, variable.0, initialized.0
                ),
                &[initialized.0],
            ),

            // ---- References and globals ----------------------------------------
            I::MakeReference { dst, path } => self.plain(&format!(
                "ctx.make_reference({ip}, Reg({}), PathId({}))",
                dst.0, path.0
            )),
            I::BindGlobal { local, name } => self.plain(&format!(
                "ctx.bind_global({ip}, Reg({}), NameId({}))",
                local.0, name.0
            )),

            // ---- Output ----------------------------------------------------------
            I::Echo { src } => self.plain(&format!("ctx.echo({ip}, Reg({}))", src.0)),

            // ---- Exact fallback for every remaining instruction ----------------
            // What is left only the VM's general handler runs (it may await
            // a native, include a file, throw): the interpreter takes over.
            _ => {
                self.stats.fallback_instructions += 1;
                self.line(&format!("return ctx.interpret_at({ip});"));
                return Flow::Leaves;
            }
        };
        self.stats.lowered_instructions += 1;
        flow
    }
}

/// `bytes` as a Rust byte string literal.
pub(crate) fn fmt_byte_string(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() + 3);
    out.push_str("b\"");
    for &byte in bytes {
        match byte {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b' '..=b'~' => out.push(byte as char),
            _ => {
                let _ = write!(out, "\\x{byte:02x}");
            }
        }
    }
    out.push('"');
    out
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

fn fmt_finally_entry(entry: FinallyEntry) -> &'static str {
    match entry {
        FinallyEntry::Fallthrough => "FinallyEntry::Fallthrough",
        FinallyEntry::Return => "FinallyEntry::Return",
        FinallyEntry::Break => "FinallyEntry::Break",
        FinallyEntry::Continue => "FinallyEntry::Continue",
        FinallyEntry::Goto => "FinallyEntry::Goto",
    }
}

pub(crate) fn fmt_builtin_unary(op: BuiltinUnary) -> String {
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
