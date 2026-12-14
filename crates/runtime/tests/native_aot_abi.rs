//! Integration tests for the safe-Rust AOT `CompiledBody` / `CompiledExit` ABI,
//! unit-hash-keyed `NativeAotRegistry`, `CodeTable` binding, and `Runtime`
//! integration — verified against both Phera's interpreter and PHP 8.5.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use phera_aot::{
    AotImage, FileFlags, ImageFileEntry, ImageInput, ImageManifest, blake2b_128, encode_image,
};
use phera_bytecode::facts::{BuildMode, DynamicAudit};
use phera_bytecode::{
    BinaryOp, FetchMode, FunctionId, IncDec, Instruction, MethodSiteId, PathId, Reg,
};
use phera_extension_api::NativeError;
use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;
use phera_runtime::image::{compile_bytes_for_target, native_abi, runtime_abi_hash};
use phera_value::Value;
use phera_vm::native_aot::{
    CompiledBodyPair, CompiledExit, NativeAbi, NativeAotCtx, NativeAotRegistry,
};

/// The unguarded and guarded instance of one generic test body.
macro_rules! pair {
    ($body:ident) => {
        CompiledBodyPair::new($body::<false>, $body::<true>)
    };
}

fn run_php85(script: &Path) -> Option<String> {
    let php = find_php()?;
    if !php_version_id().is_some_and(|id| (80500..80600).contains(&id)) {
        return None;
    }
    let output = Command::new(php)
        .arg("-n")
        .arg(script)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run PHP 8.5");
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn run_phera(script: &Path, registry: Option<Arc<NativeAotRegistry>>) -> (i32, String) {
    let mut runtime = Runtime::new();
    if let Some(reg) = registry {
        runtime = runtime
            .try_with_native_registry(reg)
            .expect("valid runtime ABI hash");
    }
    let result = runtime
        .run_file_blocking(script, &[], None)
        .expect("run script in Phera");
    (
        result.status,
        String::from_utf8_lossy(&result.output).into_owned(),
    )
}

fn assert_matches_interpreter_and_php85(
    script: &Path,
    registry: Arc<NativeAotRegistry>,
    label: &str,
) -> String {
    let (interp_status, interp_out) = run_phera(script, None);
    let (native_status, native_out) = run_phera(script, Some(registry));
    assert_eq!(
        native_status, interp_status,
        "{label}: exit status differs from interpreter\nnative_out:\n{native_out}\ninterp_out:\n{interp_out}"
    );
    assert_eq!(
        native_out, interp_out,
        "{label}: output differs from interpreter"
    );
    if let Some(php_out) = run_php85(script) {
        assert_eq!(native_out, php_out, "{label}: output differs from PHP 8.5");
    }
    native_out
}

/// Helper: finds the 1-based function ordinal (`1..=unit.functions.len()`) by
/// lowercased function/method name inside a compiled unit.
fn find_fn_ordinal(unit: &phera_bytecode::CompiledUnit, name: &str) -> u32 {
    let target = name.to_ascii_lowercase();
    let idx = unit
        .functions
        .iter()
        .position(|f| f.name.to_ascii_lowercase() == target)
        .unwrap_or_else(|| panic!("function `{name}` not found in compiled unit"));
    (idx + 1) as u32
}

// ============================================================================
// Test 1: Straight-line arithmetic, loops, direct calls, properties & methods
// ============================================================================

#[test]
fn straight_line_arithmetic_loops_calls_and_properties() {
    static SUM_CALLS: AtomicUsize = AtomicUsize::new(0);
    static HELPER_CALLS: AtomicUsize = AtomicUsize::new(0);
    static CALLER_CALLS: AtomicUsize = AtomicUsize::new(0);
    static BUMP_CALLS: AtomicUsize = AtomicUsize::new(0);

    static SUM_FN_ID: AtomicU32 = AtomicU32::new(0);
    static HELPER_FN_ID: AtomicU32 = AtomicU32::new(0);
    static CALLER_SUM_IP: AtomicU32 = AtomicU32::new(0);
    static CALLER_HELPER_IP: AtomicU32 = AtomicU32::new(0);
    static CALLER_SUM_ARGS: AtomicU32 = AtomicU32::new(0);
    static CALLER_SUM_DST: AtomicU32 = AtomicU32::new(0);
    static CALLER_HELPER_ARGS: AtomicU32 = AtomicU32::new(0);
    static CALLER_HELPER_DST: AtomicU32 = AtomicU32::new(0);
    static BUMP_PROP_PATH: AtomicU32 = AtomicU32::new(0);
    static BUMP_METHOD_SITE: AtomicU32 = AtomicU32::new(0);
    static BUMP_METHOD_RECV: AtomicU32 = AtomicU32::new(0);
    static BUMP_METHOD_IP: AtomicU32 = AtomicU32::new(0);
    static BUMP_METHOD_DST: AtomicU32 = AtomicU32::new(0);

    let php = r#"<?php
function sum_to(int $n): int {
    $acc = 0;
    for ($i = 1; $i <= $n; $i++) {
        $acc += $i;
    }
    return $acc;
}

function helper(int $x): int {
    return $x * 3 + 1;
}

function caller(int $n): int {
    $s = sum_to($n);
    return helper($s);
}

class Counter {
    public int $count = 10;

    public function delta(): int {
        return 5;
    }

    public function bump(int $by): int {
        $extra = $this->delta();
        $this->count = $this->count + $by + $extra;
        return $this->count;
    }
}

$c = new Counter();
echo caller(10), "\n";
echo $c->bump(7), "\n";
echo $c->bump(3), "\n";
"#;

    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("arith_loops_calls.php");
    std::fs::write(&script, php).expect("write script");

    let unit = compile_bytes_for_target(
        php.as_bytes(),
        &script.to_string_lossy(),
        phera_aot::ImageTarget::Cli,
    )
    .expect("compile");
    assert_eq!(unit.source_hash, Some(blake2b_128(php.as_bytes())));

    let sum_ord = find_fn_ordinal(&unit, "sum_to");
    let helper_ord = find_fn_ordinal(&unit, "helper");
    let caller_ord = find_fn_ordinal(&unit, "caller");
    let bump_ord = find_fn_ordinal(&unit, "Counter::bump");

    // Inspect caller's CallDirect sites so our compiled body matches exact IPs & regs.
    let caller_fn = &unit.functions[(caller_ord - 1) as usize];
    let mut direct_calls = Vec::new();
    for (ip, inst) in caller_fn.instructions.iter().enumerate() {
        if let Instruction::CallDirect {
            function,
            args,
            dst,
            ..
        } = *inst
        {
            direct_calls.push((ip as u32, function.0, args.0 as u32, dst.0 as u32));
        }
    }
    assert_eq!(direct_calls.len(), 2, "expected 2 CallDirect in caller");
    CALLER_SUM_IP.store(direct_calls[0].0, Ordering::Relaxed);
    SUM_FN_ID.store(direct_calls[0].1, Ordering::Relaxed);
    CALLER_SUM_ARGS.store(direct_calls[0].2, Ordering::Relaxed);
    CALLER_SUM_DST.store(direct_calls[0].3, Ordering::Relaxed);

    CALLER_HELPER_IP.store(direct_calls[1].0, Ordering::Relaxed);
    HELPER_FN_ID.store(direct_calls[1].1, Ordering::Relaxed);
    CALLER_HELPER_ARGS.store(direct_calls[1].2, Ordering::Relaxed);
    CALLER_HELPER_DST.store(direct_calls[1].3, Ordering::Relaxed);

    // Inspect Counter::bump's FetchProp path & CallMethod site.
    let bump_fn = &unit.functions[(bump_ord - 1) as usize];
    let prop_path = bump_fn
        .instructions
        .iter()
        .find_map(|inst| match *inst {
            Instruction::FetchProp { path, .. } => Some(path.0),
            _ => None,
        })
        .expect("FetchProp in Counter::bump");
    BUMP_PROP_PATH.store(prop_path, Ordering::Relaxed);
    let (m_ip, m_site, m_dst) = bump_fn
        .instructions
        .iter()
        .enumerate()
        .find_map(|(ip, inst)| match *inst {
            Instruction::CallMethod { site, dst, .. } => Some((ip as u32, site.0, dst.0 as u32)),
            _ => None,
        })
        .expect("CallMethod in Counter::bump");
    BUMP_METHOD_IP.store(m_ip, Ordering::Relaxed);
    BUMP_METHOD_SITE.store(m_site, Ordering::Relaxed);
    BUMP_METHOD_RECV.store(
        bump_fn.method_sites[m_site as usize].receiver.0 as u32,
        Ordering::Relaxed,
    );
    BUMP_METHOD_DST.store(m_dst, Ordering::Relaxed);

    fn compiled_sum_to<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        base: usize,
        resume: u32,
    ) -> CompiledExit {
        assert_eq!(base, ctx.base());
        SUM_CALLS.fetch_add(1, Ordering::Relaxed);
        if resume != 0 {
            return CompiledExit::Interpret { ip: resume };
        }
        let Some(n) = ctx.get_int(Reg(0)) else {
            return CompiledExit::Interpret { ip: 0 };
        };
        let mut acc: i64 = 0;
        let mut i: i64 = 1;
        while i <= n {
            let Some(next_acc) = acc.checked_add(i) else {
                return CompiledExit::Interpret { ip: 0 };
            };
            acc = next_acc;
            i += 1;
        }
        ctx.load_int(Reg(1), acc);
        CompiledExit::Return(Some(Reg(1)))
    }

    fn compiled_helper<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        HELPER_CALLS.fetch_add(1, Ordering::Relaxed);
        if resume != 0 {
            return CompiledExit::Interpret { ip: resume };
        }
        let Some(x) = ctx.get_int(Reg(0)) else {
            return CompiledExit::Interpret { ip: 0 };
        };
        ctx.load_int(Reg(1), x * 3 + 1);
        CompiledExit::Return(Some(Reg(1)))
    }

    fn compiled_caller<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let sum_ip = CALLER_SUM_IP.load(Ordering::Relaxed);
        let helper_ip = CALLER_HELPER_IP.load(Ordering::Relaxed);
        let sum_args = Reg(CALLER_SUM_ARGS.load(Ordering::Relaxed) as u16);
        let sum_dst = Reg(CALLER_SUM_DST.load(Ordering::Relaxed) as u16);
        let helper_args = Reg(CALLER_HELPER_ARGS.load(Ordering::Relaxed) as u16);
        let helper_dst = Reg(CALLER_HELPER_DST.load(Ordering::Relaxed) as u16);

        if resume == 0 {
            CALLER_CALLS.fetch_add(1, Ordering::Relaxed);
            // Prepare argument for sum_to($n) from Reg(0) into sum_args.
            if let Some(exit) = ctx.move_reg(0, sum_args, Reg(0)).err() {
                return exit;
            }
            if let Some(exit) = ctx
                .call_direct(
                    sum_ip,
                    FunctionId(SUM_FN_ID.load(Ordering::Relaxed)),
                    (sum_args, 1),
                    false,
                    sum_dst,
                )
                .err()
            {
                return exit;
            }
        }
        if resume == 0 || resume == sum_ip + 1 {
            // Move sum_dst into helper_args and call helper($s).
            if let Some(exit) = ctx.move_reg(helper_ip, helper_args, sum_dst).err() {
                return exit;
            }
            if let Some(exit) = ctx
                .call_direct(
                    helper_ip,
                    FunctionId(HELPER_FN_ID.load(Ordering::Relaxed)),
                    (helper_args, 1),
                    false,
                    helper_dst,
                )
                .err()
            {
                return exit;
            }
        }
        if resume == 0 || resume == sum_ip + 1 || resume == helper_ip + 1 {
            return CompiledExit::Return(Some(helper_dst));
        }
        CompiledExit::Interpret { ip: resume }
    }

    fn compiled_bump<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let m_ip = BUMP_METHOD_IP.load(Ordering::Relaxed);
        let m_site = MethodSiteId(BUMP_METHOD_SITE.load(Ordering::Relaxed));
        let m_dst = Reg(BUMP_METHOD_DST.load(Ordering::Relaxed) as u16);
        let prop_path = PathId(BUMP_PROP_PATH.load(Ordering::Relaxed));

        if resume == 0 {
            BUMP_CALLS.fetch_add(1, Ordering::Relaxed);
            let recv = Reg(BUMP_METHOD_RECV.load(Ordering::Relaxed) as u16);
            if let Some(exit) = ctx.fetch_this(0, recv).err() {
                return exit;
            }
            if let Some(exit) = ctx.call_method(m_ip, m_site, m_dst).err() {
                return exit;
            }
        }
        if resume == 0 || resume == m_ip + 1 {
            // Choose a scratch register distinct from Reg(0) ($by) and m_dst ($extra).
            let tmp = if m_dst == Reg(1) { Reg(2) } else { Reg(1) };
            // Read $this->count into tmp, add $by (Reg(0)) and $extra (m_dst),
            // write back via assign_prop, then read back and return.
            if let Some(exit) = ctx
                .fetch_prop_at(m_ip + 1, (tmp, Reg(0)), prop_path, FetchMode::Read, true)
                .err()
            {
                return exit;
            }
            if let Some(exit) = ctx
                .binary_op(m_ip + 1, BinaryOp::Add, tmp, tmp, Reg(0))
                .err()
            {
                return exit;
            }
            if let Some(exit) = ctx
                .binary_op(m_ip + 1, BinaryOp::Add, tmp, tmp, m_dst)
                .err()
            {
                return exit;
            }
            if let Some(exit) = ctx
                .assign_prop_at(m_ip + 1, (Reg(0), tmp), prop_path, true)
                .err()
            {
                return exit;
            }
            if let Some(exit) = ctx
                .fetch_prop_at(m_ip + 1, (tmp, Reg(0)), prop_path, FetchMode::Read, true)
                .err()
            {
                return exit;
            }
            return CompiledExit::Return(Some(tmp));
        }
        CompiledExit::Interpret { ip: resume }
    }

    let hash = blake2b_128(php.as_bytes());
    let reg = Arc::new(
        NativeAotRegistry::new(native_abi())
            .with_fn(hash, sum_ord, pair!(compiled_sum_to))
            .with_fn(hash, helper_ord, pair!(compiled_helper))
            .with_fn(hash, caller_ord, pair!(compiled_caller))
            .with_fn(hash, bump_ord, pair!(compiled_bump)),
    );

    let out = assert_matches_interpreter_and_php85(&script, reg, "arith_loops_calls");
    assert_eq!(out, "166\n22\n30\n");
    assert_eq!(CALLER_CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(SUM_CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(HELPER_CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(BUMP_CALLS.load(Ordering::Relaxed), 2);
}

// ============================================================================
// Test 2: Mid-function CompiledExit::Interpret fallback & clean resume
// ============================================================================

#[test]
fn mid_function_interpret_fallback_and_resume() {
    static ENTER_COUNT: AtomicUsize = AtomicUsize::new(0);
    static RESUMED_AFTER_ECHO: AtomicUsize = AtomicUsize::new(0);
    static ECHO_IP: AtomicU32 = AtomicU32::new(0);
    static ECHO_SRC: AtomicU32 = AtomicU32::new(0);

    let php = r#"<?php
function compute_with_echo(int $a, int $b): int {
    $x = $a + $b;
    echo $x;
    return $x * 10;
}

$r = compute_with_echo(17, 25);
echo "\nres=", $r, "\n";
"#;

    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("mid_interpret.php");
    std::fs::write(&script, php).expect("write script");

    let unit = compile_bytes_for_target(
        php.as_bytes(),
        &script.to_string_lossy(),
        phera_aot::ImageTarget::Cli,
    )
    .expect("compile");
    let ord = find_fn_ordinal(&unit, "compute_with_echo");
    let func = &unit.functions[(ord - 1) as usize];
    let (echo_ip, echo_src) = func
        .instructions
        .iter()
        .enumerate()
        .find_map(|(ip, inst)| match *inst {
            Instruction::Echo { src } => Some((ip as u32, src.0 as u32)),
            _ => None,
        })
        .expect("Echo instruction");
    ECHO_IP.store(echo_ip, Ordering::Relaxed);
    ECHO_SRC.store(echo_src, Ordering::Relaxed);

    fn compiled_compute<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let echo_ip = ECHO_IP.load(Ordering::Relaxed);
        let echo_src = Reg(ECHO_SRC.load(Ordering::Relaxed) as u16);
        if resume == 0 {
            ENTER_COUNT.fetch_add(1, Ordering::Relaxed);
            // Compute $x = $a + $b in compiled Rust into echo_src (which is $x).
            if let Some(exit) = ctx
                .binary_op(0, BinaryOp::Add, echo_src, Reg(0), Reg(1))
                .err()
            {
                return exit;
            }
            // Hand off mid-function to the interpreter for the Echo instruction!
            return CompiledExit::Interpret { ip: echo_ip };
        }
        if resume == echo_ip + 1 {
            // Cleanly resumed back into compiled body right after Echo!
            RESUMED_AFTER_ECHO.fetch_add(1, Ordering::Relaxed);
            if let Some(exit) = ctx
                .binary_int(resume, BinaryOp::Multiply, echo_src, echo_src, 10)
                .err()
            {
                return exit;
            }
            return CompiledExit::Return(Some(echo_src));
        }
        CompiledExit::Interpret { ip: resume }
    }

    let reg = Arc::new(NativeAotRegistry::new(native_abi()).with_fn(
        blake2b_128(php.as_bytes()),
        ord,
        pair!(compiled_compute),
    ));

    let out = assert_matches_interpreter_and_php85(&script, reg, "mid_interpret");
    assert_eq!(out, "42\nres=420\n");
    assert_eq!(ENTER_COUNT.load(Ordering::Relaxed), 1);
    assert_eq!(RESUMED_AFTER_ECHO.load(Ordering::Relaxed), 1);
}

// ============================================================================
// Test 3: Guarded destructor ordering (CompiledExit::Destructors) vs PHP 8.5
// ============================================================================

#[test]
fn guarded_destructor_ordering_parity() {
    static WAS_GUARDED: AtomicUsize = AtomicUsize::new(0);
    static DESTRUCTOR_EXITS: AtomicUsize = AtomicUsize::new(0);
    static RESUMES_AFTER_DESTRUCT: AtomicUsize = AtomicUsize::new(0);
    static ECHO_BETWEEN_START: AtomicU32 = AtomicU32::new(0);
    static ECHO_BETWEEN_END: AtomicU32 = AtomicU32::new(0);

    let php = r#"<?php
class Watch {
    public function __construct(public string $name) {}
    public function __destruct() {
        echo "drop:", $this->name, "\n";
    }
}

function drop_in_order(Watch $a, Watch $b): string {
    $a = null;
    echo "between\n";
    $b = null;
    return "done";
}

$res = drop_in_order(new Watch("first"), new Watch("second"));
echo $res, "\n";
"#;

    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("destructors.php");
    std::fs::write(&script, php).expect("write script");

    let unit = compile_bytes_for_target(
        php.as_bytes(),
        &script.to_string_lossy(),
        phera_aot::ImageTarget::Cli,
    )
    .expect("compile");
    let ord = find_fn_ordinal(&unit, "drop_in_order");
    let func = &unit.functions[(ord - 1) as usize];

    // Find the LoadConst + Echo sequence for `echo "between\n";`.
    let echo_ip = func
        .instructions
        .iter()
        .position(|inst| matches!(inst, Instruction::Echo { .. }))
        .expect("Echo in drop_in_order") as u32;
    let load_const_ip = (0..echo_ip)
        .rev()
        .find(|&i| matches!(func.instructions[i as usize], Instruction::LoadConst { .. }))
        .expect("LoadConst before Echo");
    ECHO_BETWEEN_START.store(load_const_ip, Ordering::Relaxed);
    ECHO_BETWEEN_END.store(echo_ip + 1, Ordering::Relaxed);

    fn compiled_drop_in_order<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let echo_start = ECHO_BETWEEN_START.load(Ordering::Relaxed);
        let echo_end = ECHO_BETWEEN_END.load(Ordering::Relaxed);
        let done_ip = echo_end + 1;

        if resume == 0 {
            if ctx.is_guarded() {
                WAS_GUARDED.fetch_add(1, Ordering::Relaxed);
            }
            // Release $a (Reg(0)): dropping last Rc<Object> queues Watch("first").
            if ctx.load_null(Reg(0)) {
                DESTRUCTOR_EXITS.fetch_add(1, Ordering::Relaxed);
                return CompiledExit::Destructors { ip: echo_start };
            }
            return CompiledExit::Interpret { ip: echo_start };
        }
        if resume >= echo_start && resume < echo_end {
            if resume == echo_start {
                RESUMES_AFTER_DESTRUCT.fetch_add(1, Ordering::Relaxed);
            }
            return CompiledExit::Interpret { ip: resume };
        }
        if resume == echo_end {
            // Release $b (Reg(1)): dropping last Rc<Object> queues Watch("second").
            if ctx.clear_reg(Reg(1)) {
                DESTRUCTOR_EXITS.fetch_add(1, Ordering::Relaxed);
                return CompiledExit::Destructors { ip: done_ip };
            }
            ctx.set_reg(Reg(0), Value::from("done"));
            return CompiledExit::Return(Some(Reg(0)));
        }
        if resume == done_ip {
            RESUMES_AFTER_DESTRUCT.fetch_add(1, Ordering::Relaxed);
            ctx.set_reg(Reg(0), Value::from("done"));
            return CompiledExit::Return(Some(Reg(0)));
        }
        CompiledExit::Interpret { ip: resume }
    }

    let reg = Arc::new(NativeAotRegistry::new(native_abi()).with_fn(
        blake2b_128(php.as_bytes()),
        ord,
        pair!(compiled_drop_in_order),
    ));

    let out = assert_matches_interpreter_and_php85(&script, reg, "guarded_destructors");
    assert_eq!(out, "drop:first\nbetween\ndrop:second\ndone\n");
    assert_eq!(WAS_GUARDED.load(Ordering::Relaxed), 1);
    assert_eq!(DESTRUCTOR_EXITS.load(Ordering::Relaxed), 2);
    assert_eq!(RESUMES_AFTER_DESTRUCT.load(Ordering::Relaxed), 2);
}

// ============================================================================
// Test 4: Exceptions, try/catch/finally, Unwind, exact backtrace & line numbers
// ============================================================================

#[test]
fn exceptions_try_catch_finally_and_backtrace_lines() {
    static MIDDLE_ENTERS: AtomicUsize = AtomicUsize::new(0);
    static MIDDLE_CATCH_RESUMES: AtomicUsize = AtomicUsize::new(0);
    static UNWIND_THROWS: AtomicUsize = AtomicUsize::new(0);
    static STAGED_THROWS: AtomicUsize = AtomicUsize::new(0);

    static MIDDLE_CALL_IP: AtomicU32 = AtomicU32::new(0);
    static MIDDLE_BOOM_FN_ID: AtomicU32 = AtomicU32::new(0);
    static MIDDLE_CALL_DST: AtomicU32 = AtomicU32::new(0);
    static MIDDLE_CATCH_IP: AtomicU32 = AtomicU32::new(0);
    static INNER_THROW_IP: AtomicU32 = AtomicU32::new(0);
    static STAGED_THROW_IP: AtomicU32 = AtomicU32::new(0);

    let php = r#"<?php
function boom(): void {
    $trace = debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS);
    foreach ($trace as $frame) {
        echo "bt:", $frame['function'], ":", $frame['line'], "\n";
    }
    throw new RuntimeException("kaboom");
}

function middle(): string {
    try {
        boom();
        return "unreachable";
    } catch (RuntimeException $e) {
        echo "caught:", $e->getMessage(), ":", $e->getLine(), "\n";
        return "recovered";
    } finally {
        echo "finally-middle\n";
    }
}

function compiled_throws(): void {
    throw new RuntimeException("from-compiled");
}

function compiled_staged(): void {
    throw new RuntimeException("staged-err");
}

$m = middle();
echo "m=", $m, "\n";

try {
    compiled_throws();
} catch (RuntimeException $e) {
    echo "ct:", $e->getMessage(), ":", $e->getLine(), "\n";
}

try {
    compiled_staged();
} catch (RuntimeException $e) {
    echo "cs:", $e->getMessage(), ":", $e->getLine(), "\n";
}
"#;

    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("exceptions_trace.php");
    std::fs::write(&script, php).expect("write script");

    let unit = compile_bytes_for_target(
        php.as_bytes(),
        &script.to_string_lossy(),
        phera_aot::ImageTarget::Cli,
    )
    .expect("compile");

    let middle_ord = find_fn_ordinal(&unit, "middle");
    let throws_ord = find_fn_ordinal(&unit, "compiled_throws");
    let staged_ord = find_fn_ordinal(&unit, "compiled_staged");

    let middle_fn = &unit.functions[(middle_ord - 1) as usize];
    let (call_ip, boom_id, call_dst) = middle_fn
        .instructions
        .iter()
        .enumerate()
        .find_map(|(ip, inst)| match *inst {
            Instruction::CallDirect { function, dst, .. } => {
                Some((ip as u32, function.0, dst.0 as u32))
            }
            _ => None,
        })
        .expect("CallDirect to boom in middle");
    MIDDLE_CALL_IP.store(call_ip, Ordering::Relaxed);
    MIDDLE_BOOM_FN_ID.store(boom_id, Ordering::Relaxed);
    MIDDLE_CALL_DST.store(call_dst, Ordering::Relaxed);
    let catch_ip = middle_fn
        .handlers
        .iter()
        .find_map(|h| h.catch.map(|t| t.0))
        .expect("catch handler in middle");
    MIDDLE_CATCH_IP.store(catch_ip, Ordering::Relaxed);

    let throws_fn = &unit.functions[(throws_ord - 1) as usize];
    let throw_ip = throws_fn
        .instructions
        .iter()
        .position(|inst| matches!(inst, Instruction::Throw { .. }))
        .expect("Throw in compiled_throws") as u32;
    INNER_THROW_IP.store(throw_ip, Ordering::Relaxed);

    let staged_fn = &unit.functions[(staged_ord - 1) as usize];
    let staged_ip = staged_fn
        .instructions
        .iter()
        .position(|inst| matches!(inst, Instruction::Throw { .. }))
        .expect("Throw in compiled_staged") as u32;
    STAGED_THROW_IP.store(staged_ip, Ordering::Relaxed);

    fn compiled_middle<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let call_ip = MIDDLE_CALL_IP.load(Ordering::Relaxed);
        let catch_ip = MIDDLE_CATCH_IP.load(Ordering::Relaxed);
        if resume == 0 {
            MIDDLE_ENTERS.fetch_add(1, Ordering::Relaxed);
            // Push real frame for boom() with caller ip published at call_ip + 1!
            if let Some(exit) = ctx
                .call_direct(
                    call_ip,
                    FunctionId(MIDDLE_BOOM_FN_ID.load(Ordering::Relaxed)),
                    (Reg(0), 0),
                    false,
                    Reg(MIDDLE_CALL_DST.load(Ordering::Relaxed) as u16),
                )
                .err()
            {
                return exit;
            }
            return CompiledExit::Interpret { ip: call_ip + 1 };
        }
        if resume == catch_ip {
            MIDDLE_CATCH_RESUMES.fetch_add(1, Ordering::Relaxed);
        }
        CompiledExit::Interpret { ip: resume }
    }

    fn compiled_throws<const G: bool>(
        _ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let throw_ip = INNER_THROW_IP.load(Ordering::Relaxed);
        if resume == throw_ip {
            UNWIND_THROWS.fetch_add(1, Ordering::Relaxed);
            // Unwind without staged error: delegates Throw at exact throw_ip to VM!
            return CompiledExit::Unwind { ip: throw_ip };
        }
        CompiledExit::Interpret { ip: resume }
    }

    fn compiled_staged<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let staged_ip = STAGED_THROW_IP.load(Ordering::Relaxed);
        if resume == 0 {
            STAGED_THROWS.fetch_add(1, Ordering::Relaxed);
            ctx.stage_error(NativeError::throw("RuntimeException", "staged-err"));
            return CompiledExit::Unwind { ip: staged_ip };
        }
        CompiledExit::Interpret { ip: resume }
    }

    let hash = blake2b_128(php.as_bytes());
    let reg = Arc::new(
        NativeAotRegistry::new(native_abi())
            .with_fn(hash, middle_ord, pair!(compiled_middle))
            .with_fn(hash, throws_ord, pair!(compiled_throws))
            .with_fn(hash, staged_ord, pair!(compiled_staged)),
    );

    let out = assert_matches_interpreter_and_php85(&script, reg, "exceptions_trace");
    assert!(out.contains("bt:boom:12\n"), "unexpected output:\n{out}");
    assert!(out.contains("bt:middle:30\n"), "unexpected output:\n{out}");
    assert!(
        out.contains("caught:kaboom:7\n"),
        "unexpected output:\n{out}"
    );
    assert!(
        out.contains("finally-middle\n"),
        "unexpected output:\n{out}"
    );
    assert!(out.contains("m=recovered\n"), "unexpected output:\n{out}");
    assert!(
        out.contains("ct:from-compiled:23\n"),
        "unexpected output:\n{out}"
    );
    assert!(
        out.contains("cs:staged-err:27\n"),
        "unexpected output:\n{out}"
    );
    assert_eq!(MIDDLE_ENTERS.load(Ordering::Relaxed), 1);
    assert_eq!(MIDDLE_CATCH_RESUMES.load(Ordering::Relaxed), 1);
    assert_eq!(UNWIND_THROWS.load(Ordering::Relaxed), 1);
    assert_eq!(STAGED_THROWS.load(Ordering::Relaxed), 1);
}

// ============================================================================
// Test 5: Async native suspension (`usleep`) inside compiled call stack
// ============================================================================

#[test]
fn async_native_suspension_inside_compiled_call_stack() {
    static SLEEP_ADD_ENTERS: AtomicUsize = AtomicUsize::new(0);
    static SLEEP_ADD_RESUMES: AtomicUsize = AtomicUsize::new(0);
    static OUTER_ENTERS: AtomicUsize = AtomicUsize::new(0);
    static OUTER_RESUMES: AtomicUsize = AtomicUsize::new(0);

    static SLEEP_SEQ_START: AtomicU32 = AtomicU32::new(0);
    static SLEEP_SEQ_END: AtomicU32 = AtomicU32::new(0);
    static OUTER_CALL_IP: AtomicU32 = AtomicU32::new(0);
    static OUTER_CALLEE_ID: AtomicU32 = AtomicU32::new(0);
    static OUTER_CALL_ARGS: AtomicU32 = AtomicU32::new(0);
    static OUTER_CALL_DST: AtomicU32 = AtomicU32::new(0);

    let php = r#"<?php
function sleep_and_add(int $x): int {
    $y = $x * 10;
    usleep(1000);
    return $y + 7;
}

function async_helper(int $v): int {
    usleep(1000);
    return $v + 5;
}

function outer_async(int $x): int {
    $r = async_helper($x);
    return $r * 2;
}

echo sleep_and_add(4), ":", outer_async(6), "\n";
"#;

    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("async_suspend.php");
    std::fs::write(&script, php).expect("write script");

    let unit = compile_bytes_for_target(
        php.as_bytes(),
        &script.to_string_lossy(),
        phera_aot::ImageTarget::Cli,
    )
    .expect("compile");

    let sleep_ord = find_fn_ordinal(&unit, "sleep_and_add");
    let outer_ord = find_fn_ordinal(&unit, "outer_async");

    let sleep_fn = &unit.functions[(sleep_ord - 1) as usize];
    let call_end = sleep_fn
        .instructions
        .iter()
        .position(|inst| {
            matches!(
                inst,
                Instruction::Call { .. }
                    | Instruction::CallNativeDirect { .. }
                    | Instruction::CallNativeSite { .. }
            )
        })
        .expect("usleep call instruction") as u32
        + 1;
    let call_start = sleep_fn
        .instructions
        .iter()
        .position(|inst| {
            matches!(
                inst,
                Instruction::InitCall { .. }
                    | Instruction::LoadInt { value: 1000, .. }
                    | Instruction::CallNativeSite { .. }
            )
        })
        .expect("usleep call start") as u32;
    SLEEP_SEQ_START.store(call_start, Ordering::Relaxed);
    SLEEP_SEQ_END.store(call_end, Ordering::Relaxed);

    let outer_fn = &unit.functions[(outer_ord - 1) as usize];
    let (o_ip, o_fn_id, o_args, o_dst) = outer_fn
        .instructions
        .iter()
        .enumerate()
        .find_map(|(ip, inst)| match *inst {
            Instruction::CallDirect {
                function,
                args,
                dst,
                ..
            } => Some((ip as u32, function.0, args.0 as u32, dst.0 as u32)),
            _ => None,
        })
        .expect("CallDirect in outer_async");
    OUTER_CALL_IP.store(o_ip, Ordering::Relaxed);
    OUTER_CALLEE_ID.store(o_fn_id, Ordering::Relaxed);
    OUTER_CALL_ARGS.store(o_args, Ordering::Relaxed);
    OUTER_CALL_DST.store(o_dst, Ordering::Relaxed);

    fn compiled_sleep_and_add<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let start = SLEEP_SEQ_START.load(Ordering::Relaxed);
        let end = SLEEP_SEQ_END.load(Ordering::Relaxed);
        if resume == 0 {
            SLEEP_ADD_ENTERS.fetch_add(1, Ordering::Relaxed);
            // $y (Reg(1)) = $x (Reg(0)) * 10
            if let Some(exit) = ctx
                .binary_int(0, BinaryOp::Multiply, Reg(1), Reg(0), 10)
                .err()
            {
                return exit;
            }
            return CompiledExit::Interpret { ip: start };
        }
        if resume >= start && resume < end {
            return CompiledExit::Interpret { ip: resume };
        }
        if resume == end {
            // Resumed AFTER Tokio awaited `usleep(1000)`!
            SLEEP_ADD_RESUMES.fetch_add(1, Ordering::Relaxed);
            if let Some(exit) = ctx
                .binary_int(resume, BinaryOp::Add, Reg(1), Reg(1), 7)
                .err()
            {
                return exit;
            }
            return CompiledExit::Return(Some(Reg(1)));
        }
        CompiledExit::Interpret { ip: resume }
    }

    fn compiled_outer_async<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        let call_ip = OUTER_CALL_IP.load(Ordering::Relaxed);
        let args = Reg(OUTER_CALL_ARGS.load(Ordering::Relaxed) as u16);
        let dst = Reg(OUTER_CALL_DST.load(Ordering::Relaxed) as u16);
        if resume == 0 {
            OUTER_ENTERS.fetch_add(1, Ordering::Relaxed);
            if let Some(exit) = ctx.move_reg(0, args, Reg(0)).err() {
                return exit;
            }
            if let Some(exit) = ctx
                .call_direct(
                    call_ip,
                    FunctionId(OUTER_CALLEE_ID.load(Ordering::Relaxed)),
                    (args, 1),
                    false,
                    dst,
                )
                .err()
            {
                return exit;
            }
        }
        if resume == call_ip + 1 {
            // Resumed AFTER interpreted callee awaited `usleep(1000)` and returned!
            OUTER_RESUMES.fetch_add(1, Ordering::Relaxed);
            if let Some(exit) = ctx
                .binary_int(resume, BinaryOp::Multiply, dst, dst, 2)
                .err()
            {
                return exit;
            }
            return CompiledExit::Return(Some(dst));
        }
        CompiledExit::Interpret { ip: resume }
    }

    let hash = blake2b_128(php.as_bytes());
    let reg = Arc::new(
        NativeAotRegistry::new(native_abi())
            .with_fn(hash, sleep_ord, pair!(compiled_sleep_and_add))
            .with_fn(hash, outer_ord, pair!(compiled_outer_async)),
    );

    let out = assert_matches_interpreter_and_php85(&script, reg, "async_suspend");
    assert_eq!(out, "47:22\n");
    assert_eq!(SLEEP_ADD_ENTERS.load(Ordering::Relaxed), 1);
    assert_eq!(SLEEP_ADD_RESUMES.load(Ordering::Relaxed), 1);
    assert_eq!(OUTER_ENTERS.load(Ordering::Relaxed), 1);
    assert_eq!(OUTER_RESUMES.load(Ordering::Relaxed), 1);
}

// ============================================================================
// Test 6: Source-hash mismatch, ABI-hash mismatch & .phb AotImage binding
// ============================================================================

#[test]
fn source_hash_mismatch_abi_mismatch_and_phb_image_binding() {
    static SENTINEL_RUNS: AtomicUsize = AtomicUsize::new(0);
    static IMAGE_RUNS: AtomicUsize = AtomicUsize::new(0);

    let php_v1 = "<?php\nfunction answer(): int { return 42; }\necho answer(), \"\\n\";\n";
    // 1-byte modification (`42` -> `43` or even a 1-byte comment edit):
    let php_v2 = "<?php\nfunction answer(): int { return 42; }\necho answer(), \"\\n\"; //\n";

    let dir = tempfile::tempdir().expect("tempdir");
    let script_v1 = dir.path().join("v1.php");
    let script_v2 = dir.path().join("v2.php");
    std::fs::write(&script_v1, php_v1).expect("write v1");
    std::fs::write(&script_v2, php_v2).expect("write v2");

    let unit_v1 = compile_bytes_for_target(
        php_v1.as_bytes(),
        &script_v1.to_string_lossy(),
        phera_aot::ImageTarget::Cli,
    )
    .expect("compile v1");
    let answer_ord = find_fn_ordinal(&unit_v1, "answer");
    let hash_v1 = blake2b_128(php_v1.as_bytes());

    fn compiled_answer_sentinel<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        _resume: u32,
    ) -> CompiledExit {
        SENTINEL_RUNS.fetch_add(1, Ordering::Relaxed);
        ctx.load_int(Reg(0), 42);
        CompiledExit::Return(Some(Reg(0)))
    }

    // (a) Source-hash mismatch: modifying 1 byte of the source safely falls back
    //     to the interpreter without ever invoking the compiled body.
    let reg_v1 = Arc::new(NativeAotRegistry::new(native_abi()).with_fn(
        hash_v1,
        answer_ord,
        pair!(compiled_answer_sentinel),
    ));

    let out_v2 = assert_matches_interpreter_and_php85(&script_v2, reg_v1.clone(), "hash_mismatch");
    assert_eq!(out_v2, "42\n");
    assert_eq!(
        SENTINEL_RUNS.load(Ordering::Relaxed),
        0,
        "compiled body must NOT run when source hash differs by even 1 byte"
    );

    // Running v1 with the matching hash DOES execute the compiled body.
    let out_v1 = assert_matches_interpreter_and_php85(&script_v1, reg_v1, "hash_match");
    assert_eq!(out_v1, "42\n");
    assert_eq!(SENTINEL_RUNS.load(Ordering::Relaxed), 1);

    // (b) Stale runtime ABI hash is rejected by try_with_native_registry and
    //     ignored safely by with_native_registry.
    SENTINEL_RUNS.store(0, Ordering::Relaxed);
    let stale_reg = Arc::new(
        NativeAotRegistry::new(NativeAbi {
            cli: [0xDE; 16],
            web: [0xDE; 16],
        })
        .with_fn(hash_v1, answer_ord, pair!(compiled_answer_sentinel)),
    );
    assert!(
        Runtime::new()
            .try_with_native_registry(stale_reg.clone())
            .is_err(),
        "stale runtime ABI hash must error in try_with_native_registry"
    );
    let res = Runtime::new()
        .with_native_registry(stale_reg)
        .run_file_blocking(&script_v1, &[], None)
        .expect("run with ignored stale registry");
    assert_eq!(String::from_utf8_lossy(&res.output), "42\n");
    assert_eq!(
        SENTINEL_RUNS.load(Ordering::Relaxed),
        0,
        "stale ABI registry must NEVER dispatch compiled bodies"
    );

    // (c) Units decoded from a `.phb` AotImage also carry `source_hash` and bind
    //     compiled bodies cleanly through `Runtime::with_image().with_native_registry()`.
    fn compiled_answer_image<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        _resume: u32,
    ) -> CompiledExit {
        IMAGE_RUNS.fetch_add(1, Ordering::Relaxed);
        ctx.load_int(Reg(0), 42);
        CompiledExit::Return(Some(Reg(0)))
    }

    let canonical_root = dir.path().canonicalize().expect("canon root");
    let canonical_v1 = script_v1.canonicalize().expect("canon v1");
    let image_unit = Arc::new(
        compile_bytes_for_target(
            php_v1.as_bytes(),
            &canonical_v1.to_string_lossy(),
            phera_aot::ImageTarget::Cli,
        )
        .expect("compile for image"),
    );
    let abi = runtime_abi_hash();
    let image_bytes = encode_image(&ImageInput {
        runtime_abi_hash: abi,
        manifest: ImageManifest {
            project_root: canonical_root.to_string_lossy().into_owned(),
            mode: BuildMode::Strict,
            has_web: false,
            has_cli: true,
            allow: Vec::new(),
            framework: None,
            entries: vec!["v1.php".into()],
            include_globs: Vec::new(),
            exclude_globs: Vec::new(),
            include_dev: false,
        },
        files: vec![ImageFileEntry {
            relative_path: "v1.php".into(),
            canonical_path: canonical_v1.to_string_lossy().into_owned(),
            unit_web: None,
            unit_cli: Some(0),
            source_len: php_v1.len() as u64,
            source_hash: hash_v1,
            flags: FileFlags::ENTRY,
        }],
        classmap: Vec::new(),
        units: vec![image_unit],
        program_facts: None,
        audit: DynamicAudit::default(),
    })
    .expect("encode image");

    let image = AotImage::from_bytes(image_bytes.into(), Some(abi)).expect("open image");
    let reg_img = Arc::new(NativeAotRegistry::new(native_abi()).with_fn(
        hash_v1,
        answer_ord,
        pair!(compiled_answer_image),
    ));
    let res = Runtime::new()
        .with_image(image)
        .with_native_registry(reg_img)
        .run_file_blocking(&canonical_v1, &[], None)
        .expect("run from .phb image");
    assert_eq!(String::from_utf8_lossy(&res.output), "42\n");
    assert_eq!(
        IMAGE_RUNS.load(Ordering::Relaxed),
        1,
        "AotImage unit must bind compiled body via preserved source_hash"
    );
}

// ============================================================================
// Test 7: Cooperative Yield work budget and mid-loop resume
// ============================================================================

#[test]
fn yield_work_budget_and_resume() {
    static YIELDS: AtomicUsize = AtomicUsize::new(0);
    static RESUMES: AtomicUsize = AtomicUsize::new(0);

    let php = r#"<?php
function spin_sum(int $n): int {
    $acc = 0;
    for ($i = 1; $i <= $n; $i++) {
        $acc += $i;
    }
    return $acc;
}
echo spin_sum(200), "\n";
"#;

    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("yield_loop.php");
    std::fs::write(&script, php).expect("write script");

    let unit = compile_bytes_for_target(
        php.as_bytes(),
        &script.to_string_lossy(),
        phera_aot::ImageTarget::Cli,
    )
    .expect("compile");
    let ord = find_fn_ordinal(&unit, "spin_sum");

    fn compiled_spin_sum<const G: bool>(
        ctx: &mut NativeAotCtx<'_, '_, G>,
        _base: usize,
        resume: u32,
    ) -> CompiledExit {
        // Canonical locals: Reg(0) = $n, Reg(1) = $acc, Reg(2) = $i.
        if resume == 0 {
            ctx.load_int(Reg(1), 0);
            ctx.load_int(Reg(2), 1);
        } else if resume == 1 {
            RESUMES.fetch_add(1, Ordering::Relaxed);
        } else {
            return CompiledExit::Interpret { ip: resume };
        }
        let Some(n) = ctx.get_int(Reg(0)) else {
            return CompiledExit::Interpret { ip: 0 };
        };
        let mut steps = 0usize;
        loop {
            let Some(i) = ctx.get_int(Reg(2)) else {
                return CompiledExit::Interpret { ip: 0 };
            };
            if i > n {
                return CompiledExit::Return(Some(Reg(1)));
            }
            if let Some(exit) = ctx
                .assign_op(0, BinaryOp::Add, (Reg(1), Reg(2)), false)
                .err()
            {
                return exit;
            }
            if let Some(exit) = ctx
                .inc_dec_local(0, IncDec::PreIncrement, Reg(3), Reg(2))
                .err()
            {
                return exit;
            }
            steps += 1;
            // Force a cooperative Tokio yield every 50 iterations (and exercise check_yield).
            if let Some(exit) = ctx.check_yield(1) {
                YIELDS.fetch_add(1, Ordering::Relaxed);
                return exit;
            }
            if steps == 50 {
                YIELDS.fetch_add(1, Ordering::Relaxed);
                return CompiledExit::Yield { ip: 1 };
            }
        }
    }

    let reg = Arc::new(NativeAotRegistry::new(native_abi()).with_fn(
        blake2b_128(php.as_bytes()),
        ord,
        pair!(compiled_spin_sum),
    ));

    let out = assert_matches_interpreter_and_php85(&script, reg, "yield_loop");
    assert_eq!(out, "20100\n");
    assert_eq!(YIELDS.load(Ordering::Relaxed), 4);
    assert_eq!(RESUMES.load(Ordering::Relaxed), 4);
}
