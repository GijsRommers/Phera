//! Unit and codegen tests for `phera-native-gen`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use phera_aot::{
    AotImage, FileFlags, ImageFileEntry, ImageInput, ImageManifest, ImageTarget, blake2b_128,
    encode_image,
};
use phera_bytecode::facts::{BuildMode, DynamicAudit};
use phera_native_gen::{
    CrateEmitConfig, HotFilter, NativeBodies, SkipReason, check_eligibility, emit_crate,
    generate_from_image, generate_units, generate_units_with, partition_blocks,
};
use phera_runtime::image::{compile_bytes_for_target, native_abi, runtime_abi_hash};

fn compile_cli(source: &str, name: &str) -> Arc<phera_bytecode::CompiledUnit> {
    Arc::new(
        compile_bytes_for_target(source.as_bytes(), name, ImageTarget::Cli)
            .expect("compile PHP unit"),
    )
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn eligibility_skips_generators_and_byref_returns_only() {
    let php = r#"<?php
function plain(int $x): int { return $x + 1; }
function gen(): Generator { yield 1; }
function &byref(array &$a) { return $a[0]; }
function uses_args(): int { return func_num_args(); }
function uses_extract(array $a): int { extract($a); return 1; }
echo plain(41);
"#;
    let unit = compile_cli(php, "elig.php");
    assert_eq!(check_eligibility(&unit.main, 0), Ok(()));

    let find = |name: &str| {
        let idx = unit
            .functions
            .iter()
            .position(|f| f.name.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| panic!("missing function {name}"));
        ((idx + 1) as u32, &unit.functions[idx])
    };

    let (ord, f) = find("plain");
    assert_eq!(check_eligibility(f, ord), Ok(()));

    let (ord, f) = find("gen");
    assert_eq!(check_eligibility(f, ord), Err(SkipReason::Generator));

    let (ord, f) = find("byref");
    assert_eq!(check_eligibility(f, ord), Err(SkipReason::ReturnsReference));

    // A compiled body keeps the frame's argument window and its locals in
    // the VM's registers, so `func_get_args()` and `extract()` read and write
    // the same slots they do under the interpreter.
    let (ord, f) = find("uses_args");
    assert_eq!(check_eligibility(f, ord), Ok(()));

    let (ord, f) = find("uses_extract");
    assert_eq!(check_eligibility(f, ord), Ok(()));

    let generated = generate_units(&[unit.as_ref()], native_abi(), &HotFilter::All);
    assert_eq!(generated.stats.units_emitted, 1);
    // {main}, plain, uses_args, uses_extract
    assert_eq!(generated.stats.functions_compiled, 4);
    // gen, byref
    assert_eq!(generated.stats.functions_skipped_ineligible, 2);
}

#[test]
fn hot_filter_parses_json_and_limits_emitted_functions() {
    let php = r#"<?php
function f1(int $x): int { return $x + 1; }
function f2(int $x): int { return $x * 2; }
echo f1(1), f2(2);
"#;
    let unit = compile_cli(php, "hot.php");
    let hash = unit.source_hash.expect("source_hash");
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();

    // Array form
    let json_array = format!(r#"[{{"source_hash": "{hex}", "ordinal": 2}}]"#);
    let filter = HotFilter::from_json_str(&json_array).expect("parse array filter");
    assert_eq!(filter, HotFilter::Only(BTreeSet::from([(hash, 2u32)])));

    // Object form with alternate key names
    let json_obj = format!(r#"{{"functions": [{{"unit_hash": "0x{hex}", "fn_ordinal": 2}}]}}"#);
    let filter_obj = HotFilter::from_json_str(&json_obj).expect("parse object filter");
    assert_eq!(filter_obj, filter);

    let generated = generate_units(&[unit.as_ref()], native_abi(), &filter);
    assert_eq!(generated.stats.functions_compiled, 1);
    assert_eq!(generated.stats.functions_skipped_filtered, 2);
    assert_eq!(generated.units[0].functions.len(), 1);
    assert_eq!(generated.units[0].functions[0].ordinal, 2);
    assert_eq!(generated.units[0].functions[0].rust_name, "phera_aot_u0_f2");
}

#[test]
fn codegen_is_deterministic_and_forbids_unsafe() {
    let php = r#"<?php
class Boxed {
    public int $v = 0;
    public function add(int $n): int {
        $this->v += $n;
        return $this->v;
    }
}
function run(int $n): int {
    $b = new Boxed();
    $s = 0;
    for ($i = 0; $i < $n; $i++) {
        $s += $b->add($i);
    }
    return $s;
}
echo run(10);
"#;
    let unit = compile_cli(php, "det.php");
    let abi = native_abi();
    let g1 = generate_units(&[unit.as_ref()], abi, &HotFilter::All);
    let g2 = generate_units(&[unit.as_ref()], abi, &HotFilter::All);

    assert_eq!(g1.mod_rs, g2.mod_rs);
    assert_eq!(g1.units.len(), 1);
    assert_eq!(g1.units[0].rust_source, g2.units[0].rust_source);
    assert!(!g1.mod_rs.contains("unsafe"));
    assert!(!g1.units[0].rust_source.contains("unsafe"));

    let dir = tempfile::tempdir().expect("tempdir");
    let mut cfg = CrateEmitConfig::new(workspace_root());
    // Every body, whether or not a direct form calls for it.
    cfg.bodies = NativeBodies::All;
    emit_crate(dir.path(), &cfg, &[unit.as_ref()], abi, &HotFilter::All).expect("emit crate");

    let cargo_toml = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    let main_rs = std::fs::read_to_string(dir.path().join("src/main.rs")).unwrap();
    let mod_rs = std::fs::read_to_string(dir.path().join("src/generated/mod.rs")).unwrap();
    let u0_rs = std::fs::read_to_string(dir.path().join("src/generated/u0.rs")).unwrap();

    assert!(cargo_toml.contains("unsafe_code = \"forbid\""));
    assert!(main_rs.starts_with("#![forbid(unsafe_code)]"));
    assert!(main_rs.contains("phera_cli::main_with_native(Some(generated::registry()))"));
    assert!(mod_rs.contains("pub fn registry() -> Arc<NativeAotRegistry>"));
    assert!(u0_rs.contains("pub fn phera_aot_u0_f"));
}

#[test]
fn cfg_includes_try_catch_finally_and_method_site_after_blocks() {
    let php = r#"<?php
class Worker {
    public function work(int $x): int {
        if ($x === 0) {
            throw new RuntimeException("zero");
        }
        return $x * 2;
    }
}
function run(Worker $w, int $x): int {
    $res = 0;
    try {
        $res = $w->work($x);
    } catch (RuntimeException $e) {
        $res = -1;
    } finally {
        $res += 10;
    }
    return $res;
}
"#;
    let unit = compile_cli(php, "exc.php");
    let run_fn = unit
        .functions
        .iter()
        .find(|f| f.name == "run")
        .expect("run function");
    assert!(!run_fn.handlers.is_empty());

    let blocks = partition_blocks(run_fn);
    let starts: BTreeSet<u32> = blocks.iter().map(|b| b.start).collect();
    assert!(starts.contains(&0));
    for h in &run_fn.handlers {
        if let Some(catch) = h.catch {
            assert!(starts.contains(&catch.0), "missing catch block {}", catch.0);
        }
        if let Some(finally) = h.finally {
            assert!(
                starts.contains(&finally.0),
                "missing finally block {}",
                finally.0
            );
        }
    }
    for site in &run_fn.method_sites {
        assert!(
            starts.contains(&site.after.0),
            "missing method_site.after block {}",
            site.after.0
        );
    }
}

#[test]
fn generates_from_encoded_aot_image() {
    let php = r#"<?php
function fib(int $n): int {
    if ($n < 2) return $n;
    return fib($n - 1) + fib($n - 2);
}
echo fib(10);
"#;
    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("fib.php");
    std::fs::write(&script, php).expect("write");
    let canonical = script.canonicalize().expect("canonical");
    let unit = compile_cli(php, &canonical.to_string_lossy());
    let hash = blake2b_128(php.as_bytes());
    let abi = runtime_abi_hash();

    let input = ImageInput {
        runtime_abi_hash: abi,
        manifest: ImageManifest {
            project_root: dir
                .path()
                .canonicalize()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            mode: BuildMode::Hybrid,
            has_web: false,
            has_cli: true,
            allow: Vec::new(),
            framework: None,
            entries: vec!["fib.php".to_owned()],
            include_globs: Vec::new(),
            exclude_globs: Vec::new(),
            include_dev: true,
        },
        files: vec![ImageFileEntry {
            relative_path: "fib.php".to_owned(),
            canonical_path: canonical.to_string_lossy().into_owned(),
            unit_web: None,
            unit_cli: Some(0),
            source_len: php.len() as u64,
            source_hash: hash,
            flags: FileFlags::ENTRY,
        }],
        classmap: Vec::new(),
        units: vec![unit],
        program_facts: None,
        audit: DynamicAudit::default(),
    };
    let encoded = encode_image(&input).expect("encode image");
    let image = AotImage::from_bytes(encoded.into(), Some(abi)).expect("open image");

    let generated = generate_from_image(&image, ImageTarget::Cli, native_abi(), &HotFilter::All)
        .expect("generate from image");
    assert_eq!(generated.stats.units_emitted, 1);
    assert_eq!(generated.stats.functions_compiled, 2); // {main} + fib
    assert!(generated.mod_rs.contains("u0::phera_aot_u0_f1"));
}

#[test]
fn lowers_benchmark_suite_with_high_instruction_coverage() {
    let bench_dir = workspace_root().join("benchmarks");
    let scripts = [
        "bench-fib.php",
        "bench-objects.php",
        "bench-methods.php",
        "bench-properties.php",
        "bench-calls.php",
        "bench-framework-patterns.php",
    ];
    let mut compiled = Vec::new();
    for name in scripts {
        let path = bench_dir.join(name);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let unit = compile_bytes_for_target(&bytes, &path.to_string_lossy(), ImageTarget::Cli)
            .unwrap_or_else(|e| panic!("compile {name}: {}", e.message));
        compiled.push(unit);
    }
    let refs: Vec<&phera_bytecode::CompiledUnit> = compiled.iter().collect();
    let generated = generate_units(&refs, native_abi(), &HotFilter::All);

    assert_eq!(generated.stats.units_emitted, scripts.len());
    assert!(generated.stats.functions_compiled >= 20);
    let total = generated.stats.lowered_instructions + generated.stats.fallback_instructions;
    assert!(total > 0);
    let coverage = (generated.stats.lowered_instructions * 100) / total;
    assert!(
        coverage >= 85,
        "expected >=85% lowered ops across benchmark suite, got {coverage}% ({}/{})",
        generated.stats.lowered_instructions,
        total
    );
}

#[test]
fn init_static_and_dynamic_calls_emit_direct_helpers_and_skip_blocks() {
    let php = r#"<?php
class Util {
    public static function leaf(): int { return 7; }
    public function caller(): int {
        return self::leaf() + 1;
    }
}
$f = static fn(int $x): int => $x + 1;
echo (new Util())->caller() + $f(5);
"#;
    let unit = compile_cli(php, "static_skip.php");
    let caller = unit
        .functions
        .iter()
        .find(|f| f.name.ends_with("caller"))
        .expect("caller method");
    for func in [caller, &unit.main] {
        let blocks = partition_blocks(func);
        let starts: BTreeSet<u32> = blocks.iter().map(|b| b.start).collect();
        for (ip, inst) in func.instructions.iter().enumerate() {
            if matches!(
                inst,
                phera_bytecode::Instruction::InitStaticCall { .. }
                    | phera_bytecode::Instruction::InitDynamicCall { .. }
            ) {
                if ip + 2 < func.instructions.len() {
                    assert!(
                        starts.contains(&((ip + 2) as u32)),
                        "missing skip block {} after {:?}",
                        ip + 2,
                        inst
                    );
                }
                if ip + 3 < func.instructions.len() {
                    assert!(
                        starts.contains(&((ip + 3) as u32)),
                        "missing 2-op skip block {} after {:?}",
                        ip + 3,
                        inst
                    );
                }
            }
        }
    }

    let generated = generate_units(&[unit.as_ref()], native_abi(), &HotFilter::All);
    let src = &generated.units[0].rust_source;
    assert!(
        src.contains("match ctx.init_static_call(") && src.contains("break 'b"),
        "expected a branching init_static_call helper:\n{src}"
    );
    assert!(
        !src.contains("vm_step"),
        "generated code must not go through vm_step:\n{src}"
    );
}

#[test]
fn direct_calls_between_compiled_functions_and_const_guarded_bodies() {
    let php = r#"<?php
function leaf(int $x): int { return $x + 1; }
function middle(int $x): int {
    $s = 0;
    for ($i = 0; $i < $x; $i++) {
        $s += leaf($i);
    }
    return $s;
}
echo middle(10);
"#;
    let unit = compile_cli(php, "direct.php");
    let generated = generate_units(&[unit.as_ref()], native_abi(), &HotFilter::All);
    let src = &generated.units[0].rust_source;
    let leaf = generated.units[0]
        .functions
        .iter()
        .find(|f| f.ordinal == 1)
        .expect("leaf compiled");
    assert!(
        src.contains("call_direct_compiled(") && src.contains(&format!("{}::<G>", leaf.rust_name)),
        "expected a direct Rust call to the compiled leaf:\n{src}"
    );
    assert!(src.contains("<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>"));
    assert!(
        src.contains("continue 'dispatch;"),
        "loop back-edge:\n{src}"
    );
    // Only the unguarded form is registered by default; `--emit-guarded`
    // adds the guarded one.
    assert!(generated.mod_rs.contains("CompiledBodyPair::lowered("));
    assert!(generated.mod_rs.contains("::<false>") && !generated.mod_rs.contains("::<true>"));
    let guarded = phera_native_gen::render_generated_mod(native_abi(), &generated.units, true);
    assert!(guarded.contains("CompiledBodyPair::lowered_with_guarded("));
    assert!(guarded.contains("::<false>") && guarded.contains("::<true>"));
}

#[test]
fn native_bodies_keep_direct_forms_and_their_callers() {
    let php = r#"<?php
class Point {
    public int $x = 1;
    public function x() { return $this->x; }
}
function sum_x(array $points) {
    $total = 0;
    foreach ($points as $point) {
        $total += $point->x();
    }
    echo $total, "\n";
}
function shout(string $text) {
    echo strtoupper($text), "\n";
}
sum_x([new Point(), new Point()]);
shout('a');
"#;
    let unit = compile_cli(php, "bodies.php");
    let generate =
        |bodies| generate_units_with(&[unit.as_ref()], native_abi(), &HotFilter::All, bodies);
    let names = |code: &phera_native_gen::GeneratedNativeCode| -> Vec<String> {
        code.units
            .iter()
            .flat_map(|unit| unit.functions.iter().map(|f| f.php_name.clone()))
            .collect()
    };

    let all = generate(NativeBodies::All);
    assert_eq!(all.stats.functions_skipped_bodies, 0);
    assert!(
        names(&all).contains(&"shout".to_owned()),
        "{:?}",
        names(&all)
    );

    // `Point::x` has a direct form; `sum_x` calls it (and echoes, so has
    // none itself); `shout` and `{main}` call no direct form.
    let callers = generate(NativeBodies::Callers);
    assert_eq!(names(&callers), ["Point::x", "sum_x"]);
    assert_eq!(callers.stats.direct_functions, 1);
    assert_eq!(
        callers.stats.functions_skipped_bodies,
        all.stats.functions_compiled - 2
    );

    let direct = generate(NativeBodies::Direct);
    assert_eq!(names(&direct), ["Point::x"]);
    let source = &direct.units[0].rust_source;
    assert!(
        source.contains("// PHP: Point::x (direct form)"),
        "{source}"
    );
    assert!(!source.contains("sum_x"), "{source}");

    // `auto` keeps every body of a small program, and only direct forms
    // of a large one.
    let auto = generate(NativeBodies::Auto);
    assert_eq!(auto.stats.bodies, NativeBodies::All);
    assert_eq!(names(&auto), names(&all));
    assert_eq!(
        NativeBodies::Auto.resolve(NativeBodies::AUTO_BUDGET),
        NativeBodies::All
    );
    assert_eq!(
        NativeBodies::Auto.resolve(NativeBodies::AUTO_BUDGET + 1),
        NativeBodies::Direct
    );
    assert_eq!(
        NativeBodies::Callers.resolve(1 << 20),
        NativeBodies::Callers
    );

    // A build whose functions all stay in the interpreter emits no module.
    let none = generate_units_with(
        &[compile_cli("<?php echo 1;", "none.php").as_ref()],
        native_abi(),
        &HotFilter::All,
        NativeBodies::Direct,
    );
    assert!(none.units.is_empty());
    assert!(
        none.mod_rs
            .contains("pub fn registry() -> Arc<NativeAotRegistry>")
    );
}

#[test]
fn budget_ranks_fetches_per_byte_and_skips_oversized_bodies() {
    let unit = compile_cli(
        "<?php function a(){} function b(){} function c(){}",
        "budget.php",
    );
    let hash = unit
        .source_hash
        .unwrap()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let profile = serde_json::json!({
        "text_budget": 100, "max_functions": 1,
        "functions": [
            {"source_hash":hash,"ordinal":1,"dynamic_ops":u64::MAX,"text_bytes":101},
            {"source_hash":hash,"ordinal":2,"dynamic_ops":100,"text_bytes":100},
            {"source_hash":hash,"ordinal":3,"dynamic_ops":90,"text_bytes":45}
        ]
    });
    let compile = |p: &serde_json::Value| {
        let filter = HotFilter::from_json_str(&p.to_string()).unwrap();
        generate_units(&[&unit], native_abi(), &filter)
    };
    let generated = compile(&profile);
    assert_eq!(generated.stats.functions_compiled, 1);
    assert_eq!(generated.stats.direct_functions, 0);
    assert_eq!(generated.units[0].functions[0].ordinal, 3);
    let mut profile = profile;
    profile["max_functions"] = 2.into();
    profile["text_budget"] = 146.into();
    assert_eq!(compile(&profile).stats.functions_compiled, 2);
    profile["text_budget"] = 0.into();
    assert_eq!(compile(&profile).stats.functions_compiled, 0);
    profile["functions"][0]["text_bytes"] = 0.into();
    assert!(HotFilter::from_json_str(&profile.to_string()).is_err());
}

#[test]
fn guarded_scalar_runs_preserve_declared_float_and_checked_integer_operations() {
    let unit = compile_cli(
        "<?php function f(float $x) { return ($x*3)+2; } function i(int $x) { return ($x*3)+2; }",
        "scalar.php",
    );
    let generated = budgeted(&unit, &[1, 2]);
    let code = &generated.units[0].rust_source;
    assert!(code.contains("ctx.get_float(Reg(0)).map(|v| v * (3f64)).map(|v| v + (2f64))"));
    assert!(code.contains("v.checked_mul(3i64)).and_then(|v| v.checked_add(2i64)"));
}

fn budgeted(
    unit: &phera_bytecode::CompiledUnit,
    ordinals: &[u32],
) -> phera_native_gen::GeneratedNativeCode {
    let hash = unit
        .source_hash
        .unwrap()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let functions: Vec<_> = ordinals
        .iter()
        .map(|ordinal| serde_json::json!({"source_hash":hash,"ordinal":ordinal,"dynamic_ops":100}))
        .collect();
    let profile = serde_json::json!({"text_budget":65536,"functions":functions});
    generate_units(
        &[unit],
        native_abi(),
        &HotFilter::from_json_str(&profile.to_string()).unwrap(),
    )
}

#[test]
fn budgeted_calls_keep_results_local_and_preserve_shadowed_arms() {
    let unit = compile_cli(
        r#"<?php namespace Example;
        function take($s,$i) {
            $part = mb_substr($s,$i,1);
            if (preg_match('/x/', $part, $out)) return $out;
            return $part;
        }"#,
        "take.php",
    );
    let generated = budgeted(&unit, &[1]);
    let code = &generated.units[0].rust_source;
    assert_eq!(
        code.matches("ctx.bound_builtin_groups()").count(),
        1,
        "{code}"
    );
    assert!(code.contains("ctx.local_assign("), "{code}");
    assert!(code.contains("Operand::Reference("), "{code}");
    assert!(code.contains("ctx.guard_builtin("));
    assert!(code.contains("ctx.call_prepared("));
}
