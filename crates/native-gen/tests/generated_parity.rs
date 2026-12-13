//! Runs the committed native code of two fixture scripts and checks it
//! against the interpreter and PHP 8.5.
//!
//! `tests/fixtures/parity_*.php` are lowered by this crate; the Rust that
//! comes out is committed next to them as `parity_*.rs` and compiled into
//! this test. That way the test runs real generated code, not hand-written
//! bodies: compiled-to-compiled calls, recursion past the native depth
//! bound, exceptions, `debug_backtrace()`, the guarded loop's destructor
//! order and dynamic scope. The fixtures register both forms of every
//! body (as `phera build --emit-guarded` does); a test also runs
//! the destructor fixture with unguarded bodies only, the default, where
//! the guarded loop interprets.
//!
//! When the lowering or the bytecode changes, regenerate the fixtures with
//! `PHERA_BLESS=1 cargo test -p phera-native-gen --test generated_parity`
//! and review the diff.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use phera_aot::{ImageTarget, blake2b_128};
use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_native_gen::{HotFilter, NativeBodies, generate_units_with};
use phera_runtime::Runtime;
use phera_runtime::image::{compile_bytes_for_target, native_abi};
use phera_vm::native_aot::{CompiledBodyPair, NativeAotRegistry};

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_calls.rs"]
mod parity_calls;

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_destructors.rs"]
mod parity_destructors;

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_dispatch.rs"]
mod parity_dispatch;

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_direct.rs"]
mod parity_direct;

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_direct_a8.rs"]
mod parity_direct_a8;

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_direct_a9.rs"]
mod parity_direct_a9;

/// Generated with [`NativeBodies::Callers`]: only functions with a direct
/// form and functions calling one have native code.
#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_direct_a10.rs"]
mod parity_direct_a10;

/// Borrowed parameters, arrays written in locals and property writes,
/// generated with [`NativeBodies::Callers`].
#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_direct_a11.rs"]
mod parity_direct_a11;

/// Two files whose bodies call each other's: `u0` is parity_cross.php,
/// `u1` parity_cross_lib.php.
#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_cross/mod.rs"]
mod parity_cross;

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_committed.rs"]
mod parity_committed;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// The generated units for the scripts `names` (one build), each followed
/// by the table of its bodies, with the number of functions of each file.
fn generated_units(names: &[&str]) -> Vec<(String, usize)> {
    generated_units_with(names, NativeBodies::All)
}

/// [`generated_units`] keeping the bodies `bodies` selects.
fn generated_units_with(names: &[&str], bodies: NativeBodies) -> Vec<(String, usize)> {
    let units: Vec<_> = names
        .iter()
        .map(|name| {
            let bytes =
                std::fs::read(fixtures().join(format!("{name}.php"))).expect("read fixture");
            compile_bytes_for_target(&bytes, &format!("{name}.php"), ImageTarget::Cli)
                .expect("compile fixture")
        })
        .collect();
    let refs: Vec<_> = units.iter().collect();
    let generated = generate_units_with(&refs, native_abi(), &HotFilter::All, bodies);
    generated
        .units
        .iter()
        .zip(&units)
        .map(|(lowered, unit)| (with_entries(lowered), unit.functions.len() + 1))
        .collect()
}

/// The generated unit for `name.php`, followed by the table of its bodies.
fn generated_fixture(name: &str) -> (String, usize) {
    generated_units(&[name]).remove(0)
}

/// A generated unit's source with `ENTRIES`, the table of its bodies.
fn with_entries(lowered: &phera_native_gen::LoweredUnit) -> String {
    let mut source = lowered.rust_source.clone();
    source.push_str("\nuse phera_vm::native_aot::CompiledBodyPair;\n\n");
    source.push_str("/// Every compiled body of this unit by ordinal.\n");
    source.push_str("pub static ENTRIES: &[(u32, CompiledBodyPair)] = &[\n");
    for function in &lowered.functions {
        let rust = &function.rust_name;
        let body = match &function.restarts {
            Some(restarts) => format!(
                "CompiledBodyPair::compact_with_guarded({rust}::<false>, {rust}::<true>, &{restarts})"
            ),
            None => {
                format!("CompiledBodyPair::lowered_with_guarded({rust}::<false>, {rust}::<true>)")
            }
        };
        let body = if function.committed {
            format!("{body}.with_committed({rust}_stack)")
        } else {
            body
        };
        let leaf = if function.leaf { ".leaf()" } else { "" };
        source.push_str(&format!("    ({}, {body}{leaf}),\n", function.ordinal));
    }
    source.push_str("];\n");
    source
}

/// The number of bodies a generated unit registers in `ENTRIES`.
fn bodies(source: &str) -> usize {
    source
        .matches("CompiledBodyPair::lowered_with_guarded(")
        .count()
        + source
            .matches("CompiledBodyPair::compact_with_guarded(")
            .count()
}

fn check_fixture_is_current(name: &str, all_compiled: bool) {
    let (expected, functions) = generated_fixture(name);
    check_generated(&format!("{name}.rs"), &expected, functions, all_compiled);
}

fn check_generated(relative: &str, expected: &str, functions: usize, all_compiled: bool) {
    let name = relative;
    if all_compiled {
        assert_eq!(
            bodies(expected),
            functions,
            "{name}: every function of the fixture should be compiled"
        );
    }
    let path = fixtures().join(relative);
    if std::env::var_os("PHERA_BLESS").is_some() {
        std::fs::write(&path, expected).expect("write fixture");
        return;
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == expected,
        "{} is stale: run `PHERA_BLESS=1 cargo test -p phera-native-gen --test generated_parity` and review the diff",
        path.display()
    );
}

fn registry(name: &str, entries: &[(u32, CompiledBodyPair)]) -> Arc<NativeAotRegistry> {
    registry_of(&[(name, entries)])
}

/// One registry for the bodies of several files.
fn registry_of(files: &[(&str, &[(u32, CompiledBodyPair)])]) -> Arc<NativeAotRegistry> {
    let mut registry = NativeAotRegistry::new(native_abi());
    for &(name, entries) in files {
        let bytes = std::fs::read(fixtures().join(format!("{name}.php"))).expect("read fixture");
        let hash = blake2b_128(&bytes);
        for &(ordinal, body) in entries {
            registry.register(hash, ordinal, body);
        }
    }
    Arc::new(registry)
}

fn run_phera(script: &Path, registry: Option<Arc<NativeAotRegistry>>) -> (i32, String) {
    let mut runtime = Runtime::new();
    if let Some(registry) = registry {
        runtime = runtime
            .try_with_native_registry(registry)
            .expect("matching runtime ABI hash");
    }
    let result = runtime
        .run_file_blocking(script, &[], None)
        .expect("run fixture in Phera");
    (
        result.status,
        String::from_utf8_lossy(&result.output).into_owned(),
    )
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

fn assert_parity(name: &str, entries: &[(u32, CompiledBodyPair)]) -> String {
    assert_parity_with(name, registry(name, entries))
}

fn assert_parity_with(name: &str, registry: Arc<NativeAotRegistry>) -> String {
    let script = fixtures().join(format!("{name}.php"));
    let (interp_status, interp_out) = run_phera(&script, None);
    let (native_status, native_out) = run_phera(&script, Some(registry));
    assert_eq!(
        native_status, interp_status,
        "{name}: exit status\n{native_out}"
    );
    assert_eq!(
        native_out, interp_out,
        "{name}: native output differs from the interpreter"
    );
    if let Some(php_out) = run_php85(&script) {
        assert_eq!(
            native_out, php_out,
            "{name}: native output differs from PHP 8.5"
        );
    }
    native_out
}

#[test]
fn calls_fixture_is_current() {
    check_fixture_is_current("parity_calls", true);
}

#[test]
fn destructors_fixture_is_current() {
    check_fixture_is_current("parity_destructors", true);
}

#[test]
fn dispatch_fixture_is_current() {
    check_fixture_is_current("parity_dispatch", true);
}

#[test]
fn direct_fixture_is_current() {
    check_fixture_is_current("parity_direct", true);
}

#[test]
fn direct_a8_fixture_is_current() {
    check_fixture_is_current("parity_direct_a8", true);
}

#[test]
fn direct_a9_fixture_is_current() {
    check_fixture_is_current("parity_direct_a9", true);
}

#[test]
fn direct_a10_fixture_is_current() {
    let (expected, functions) =
        generated_units_with(&["parity_direct_a10"], NativeBodies::Callers).remove(0);
    check_generated("parity_direct_a10.rs", &expected, functions, false);
}

#[test]
fn direct_a11_fixture_is_current() {
    let (expected, functions) =
        generated_units_with(&["parity_direct_a11"], NativeBodies::Callers).remove(0);
    check_generated("parity_direct_a11.rs", &expected, functions, false);
}

#[test]
fn cross_fixture_is_current() {
    let units = generated_units(&["parity_cross", "parity_cross_lib"]);
    for (index, (expected, functions)) in units.iter().enumerate() {
        check_generated(
            &format!("parity_cross/u{index}.rs"),
            expected,
            *functions,
            true,
        );
    }
}

#[test]
fn generated_code_calls_named_bodies_and_dispatches_switches() {
    let (dispatch, _) = generated_fixture("parity_dispatch");
    // `$this->getKeyName()` names the body of Model::getKeyName.
    assert!(dispatch.contains("ctx.call_method_known("), "{dispatch}");
    assert!(dispatch.contains("ctx.call_prepared_known("), "{dispatch}");
    assert!(dispatch.contains("match ctx.switch_int(Reg("), "{dispatch}");
    assert!(dispatch.contains("match ctx.switch_str(Reg("), "{dispatch}");
    assert!(dispatch.contains("ctx.echo("), "{dispatch}");
    assert!(dispatch.contains("ctx.clear_set("), "{dispatch}");
    // A numeric case keeps its comparisons: two string `match`es, not three.
    assert_eq!(
        dispatch.matches("match ctx.switch_str(").count(),
        2,
        "{dispatch}"
    );

    let units = generated_units(&["parity_cross", "parity_cross_lib"]);
    // The script calls the library's function by its generated name.
    assert!(
        units[0].0.contains("super::u1::phera_aot_u1_f"),
        "{}",
        units[0].0
    );
}

#[test]
fn switches_echo_and_named_calls_match_php() {
    let out = assert_parity("parity_dispatch", parity_dispatch::ENTRIES);
    assert!(
        out.contains("zero one minus two three forty other\n"),
        "{out}"
    );
    assert!(out.contains("\n123450\n51000\n"), "{out}");
    assert!(out.contains("uuid users.models.uuid User:user\n"), "{out}");
    assert!(out.contains("\n100\nmagic missing(1,2)\n"), "{out}");
}

#[test]
fn calls_across_files_match_php() {
    let registry = registry_of(&[
        ("parity_cross", parity_cross::u0::ENTRIES),
        ("parity_cross_lib", parity_cross::u1::ENTRIES),
    ]);
    let out = assert_parity_with("parity_cross", registry);
    assert!(out.contains("42 lib_trace:16 < use_lib\n"), "{out}");
    assert!(out.contains("caught negative -1 at line 8\n"), "{out}");
    assert!(
        out.contains("LibBase/lib/b Local/local/l lib+local base"),
        "{out}"
    );
}

#[test]
fn compiled_calls_recursion_exceptions_and_backtrace_match_php() {
    let out = assert_parity("parity_calls", parity_calls::ENTRIES);
    // Recursion of 200 and 150 calls passes the native depth bound.
    assert!(out.contains("\ndeep\n150\n"), "{out}");
    assert!(out.contains("caught too big: 5 at line 39"), "{out}");
    assert!(out.contains("trace_inner:63 < trace_outer:91"), "{out}");
}

#[test]
fn guarded_destructor_order_matches_php() {
    let out = assert_parity("parity_destructors", parity_destructors::ENTRIES);
    assert!(
        out.contains("drop first\nreplaced\ndrop second\nunset done"),
        "{out}"
    );
    assert!(
        out.contains("drop level 0\ndrop level 1\ndrop level 2\ndrop level 3"),
        "{out}"
    );
}

#[test]
fn guarded_loop_interprets_without_guarded_bodies() {
    let unguarded: Vec<(u32, CompiledBodyPair)> = parity_destructors::ENTRIES
        .iter()
        .map(|&(ordinal, body)| {
            (
                ordinal,
                CompiledBodyPair {
                    guarded: None,
                    ..body
                },
            )
        })
        .collect();
    let out = assert_parity("parity_destructors", &unguarded);
    assert!(
        out.contains("drop first\nreplaced\ndrop second\nunset done"),
        "{out}"
    );
}

#[test]
fn direct_forms_are_generated_and_called() {
    let (direct, _) = generated_fixture("parity_direct");
    // Small functions get a direct form, called from canonical bodies and
    // from each other.
    for name in [
        "fib",
        "add",
        "label",
        "Shape::get",
        "Shape::enabled",
        "Square::parentName",
    ] {
        assert!(
            direct.contains(&format!("// PHP: {name} (direct form)")),
            "{name} has no direct form\n{direct}"
        );
    }
    assert!(
        direct.contains("ctx.direct_method(f, MethodSiteId("),
        "{direct}"
    );
    assert!(direct.contains("ctx.direct_static(f, "), "{direct}");
    assert!(
        direct.contains("ctx.direct_function(f, FunctionId("),
        "{direct}"
    );
    assert!(direct.contains("return ctx.direct_entered("), "{direct}");
    // `run` echoes and makes objects: no direct form.
    assert!(!direct.contains("// PHP: run (direct form)"), "{direct}");
    // `$this->label()` reaches a subclass, not the abstract declaration.
    assert!(
        !direct.contains("// PHP: Named::title (direct form)"),
        "{direct}"
    );
    assert!(direct.contains("static RESTARTS_U0_F"), "{direct}");
    assert!(
        direct.contains("// PHP: Keyed::keyType (direct form)"),
        "{direct}"
    );
}

#[test]
fn direct_forms_restart_exactly_and_match_php() {
    let out = assert_parity("parity_direct", parity_direct::ENTRIES);
    assert!(out.starts_with("6765\n5 2.5 7\nfloat(7)\n"), "{out}");
    assert!(
        out.contains("DivisionByZeroError: Modulo by zero line 23"),
        "{out}"
    );
    assert!(
        out.contains("  intdiv_like:21\n  divide:25\n  outer_divide:103\n  run:150\n"),
        "{out}"
    );
    assert!(
        out.contains("\n300\nfloat(9.223372036854776E+18)\n42\n"),
        "{out}"
    );
    assert!(
        out.contains("first\ndrop first\nsecond\ndrop second\ndone\n"),
        "{out}"
    );
}

#[test]
fn direct_forms_cover_builtins_reads_constants_and_loops() {
    let (direct, _) = generated_fixture("parity_direct_a8");
    for name in [
        "App\\size",
        "Shadow\\size",
        "App\\kind",
        "App\\text",
        "App\\pick",
        "App\\element",
        "App\\limit",
        "App\\later",
        "App\\total",
        "App\\find",
        "App\\within",
        "App\\head",
        "App\\headOf",
        "Base::format",
        "Base::make",
        "Base::create",
        "Base::registered",
        "Base::known",
        "Base::instance",
        "Base::name",
        "Base::read",
        "Base::whoami",
        "Base::same",
        "Base::shaped",
        "Child::rawFormat",
        "Stamp::rawFormat",
        "Stamp::format",
        "Child::parentName",
        "Child::kind",
        "Magic::x",
        "Hooked::full",
        "late_value",
        "select_callbacks",
    ] {
        assert!(
            direct.contains(&format!("// PHP: {name} (direct form)")),
            "{name} has no direct form\n{direct}"
        );
    }
    for helper in [
        "ctx.direct_builtin(f, ",
        "direct::type_check(TypeMask(",
        "ctx.direct_native(f, SymbolId(",
        "ctx.direct_instance_of(f, SymbolId(",
        "ctx.direct_constant(f, SymbolId(",
        "ctx.direct_class_name(f, SymbolId(",
        "ctx.direct_class_constant(f, (SymbolId(",
        "ctx.direct_static_prop(f, PathId(",
        "ctx.direct_late_static(f, ",
        "ctx.direct_named(f, (SymbolId(",
        "ctx.direct_parent_native(f, (SymbolId(",
        "direct::iter_next(&mut it",
        "direct::iter_next_keyed(&mut it",
        "continue 'l",
    ] {
        assert!(direct.contains(helper), "no {helper}\n{direct}");
    }
    // `run` echoes, registers handlers and makes objects: no direct form.
    assert!(!direct.contains("// PHP: run (direct form)"), "{direct}");
}

#[test]
fn direct_forms_restart_on_shadows_warnings_autoload_and_magic() {
    let out = assert_parity("parity_direct_a8", parity_direct_a8::ENTRIES);
    assert!(out.starts_with("3 -1\n"), "{out}");
    assert!(
        out.contains("__get(x)\nmagic x __isset(x)\ntrue plain\nAda Lovelace\n"),
        "{out}"
    );
    assert!(
        out.contains("E2: Undefined array key \"b\" @46\nNULL\n"),
        "{out}"
    );
    assert!(
        out.contains("Error: Undefined constant \"App\\LATER_A8\"\nnow defined now defined\n"),
        "{out}"
    );
    assert!(out.contains("autoload LateLoaded\nlate late\n"), "{out}");
    assert!(
        out.ends_with("24 1\n3.5\nTypeError: Unsupported operand types: int + array\ndone\na\nb\n"),
        "{out}"
    );
}

#[test]
fn a9_lowers_statics_dynamic_calls_and_spreads() {
    let (a9, _) = generated_fixture("parity_direct_a9");
    // The canonical bodies run the three instructions in the loop's own
    // handlers instead of handing the frame to the interpreter.
    for helper in [
        "ctx.bind_static(",
        "ctx.dynamic_method_call(",
        "ctx.send_spread(",
    ] {
        assert!(a9.contains(helper), "no {helper}\n{a9}");
    }
    // Read-only statics: Date::get and the lookup table get direct forms
    // that read the static's value.
    for name in [
        "A9\\Stamp::get",
        "A9\\Stamp::__get",
        "A9\\table",
        "A9\\Unit::toName",
    ] {
        assert!(
            a9.contains(&format!("// PHP: {name} (direct form)")),
            "{name} has no direct form\n{a9}"
        );
    }
    assert!(a9.contains("ctx.direct_static_var(f, StaticId("), "{a9}");
    // A static the function writes, and a native only the canonical body
    // runs: no direct form.
    for name in ["A9\\counter", "A9\\normalize"] {
        assert!(
            !a9.contains(&format!("// PHP: {name} (direct form)")),
            "{name} should have no direct form\n{a9}"
        );
    }
    // A form that turned itself off is skipped before its arguments are
    // copied.
    assert!(a9.contains("&& !RESTARTS_U0_F"), "{a9}");
    assert!(a9.contains("pub(crate) static RESTARTS_U0_F"), "{a9}");
}

#[test]
fn a9_statics_dynamic_calls_and_spreads_match_php() {
    let out = assert_parity("parity_direct_a9", parity_direct_a9::ENTRIES);
    assert!(out.starts_with("int(2026)\nint(2026)\nint(12)\n"), "{out}");
    assert!(
        out.contains("caught boom inside get @58\"\n613500\n"),
        "{out}"
    );
    assert!(
        out.contains("Unknown getter 'nope' line 64\n  get:172\n  A9\\run:216\n"),
        "{out}"
    );
    assert!(out.contains("\n123\n600\nbase<1<2<3 base<1\n"), "{out}");
    assert!(out.contains("missing(1,2) secret 4+5\n"), "{out}");
    assert!(out.ends_with("?\ndone\n"), "{out}");
}

#[test]
fn a10_keeps_direct_forms_and_their_callers_only() {
    let (a10, functions) =
        generated_units_with(&["parity_direct_a10"], NativeBodies::Callers).remove(0);
    let bodies = bodies(&a10);
    assert!(
        bodies < functions,
        "{bodies} of {functions} bodies kept\n{a10}"
    );
    // Loops: a `for` counter steps in place and a jump back spends the
    // budget; a `foreach` does not.
    for helper in [
        "direct::step(&mut r",
        "budget = budget.checked_sub(1)?; continue 'l",
        "let mut budget: u32 = direct::LOOP_BUDGET;",
        "ctx.direct_named_native(f, (SymbolId(",
        "ctx.direct_native_method(f, MethodSiteId(",
    ] {
        assert!(a10.contains(helper), "no {helper}\n{a10}");
    }
    for name in [
        "A10\\sum_to",
        "A10\\open_for",
        "A10\\digits",
        "A10\\halvings",
        "A10\\grow",
        "A10\\long_sum",
        "A10\\grid",
        "A10\\cached_or_search",
        "A10\\traits_of",
        "A10\\traits_recursive",
        "A10\\has_method",
        "A10\\object_id",
        "A10\\class_of",
        "A10\\nullish",
        "A10\\seen",
        "A10\\year_of",
        "A10\\n_of",
    ] {
        assert!(
            a10.contains(&format!("// PHP: {name} (direct form)")),
            "{name} has no direct form\n{a10}"
        );
    }
    // `drive` has no direct form (it adds to `$total` from calls in a
    // loop it may leave), but calls direct forms: it keeps its body.
    assert!(a10.contains("// PHP: A10\\drive\n"), "{a10}");
    // `run` makes objects and echoes and calls no direct form directly
    // from code that has one... it calls them all: it keeps its body too,
    // while the class methods that only `run` reaches the canonical way
    // are left to the interpreter.
    assert!(!a10.contains("// PHP: A10\\Magic::__get"), "{a10}");
}

#[test]
fn a11_borrows_parameters_and_writes_arrays_and_properties() {
    let (a11, _) = generated_units_with(&["parity_direct_a11"], NativeBodies::Callers).remove(0);
    for helper in [
        // A parameter the form only reads is borrowed.
        "a0: Option<&Value>",
        // Entering from `Machine::run` lends the registers.
        "ctx.direct_lend(Reg(",
        "ctx.direct_unlend(Reg(",
        "ctx.direct_lend_this()",
        // Arrays written in locals.
        "direct::array_set(&mut r",
        "direct::array_push(&mut r",
        "direct::append(&mut r",
        // Property writes: one write, and a run checked before any commits.
        "ctx.direct_assign_prop(f, PathId(",
        "ctx.direct_prop_write(f, PathId(",
        "direct::commit_prop(",
    ] {
        assert!(a11.contains(helper), "no {helper}\n{a11}");
    }
    for name in [
        "A11\\first_key",
        "A11\\same",
        "A11\\pick",
        "A11\\chain",
        "A11\\halve",
        "A11\\name_of",
        "A11\\twice",
        "A11\\build",
        "A11\\literal",
        "A11\\grow",
        "A11\\overwrite",
        "A11\\set_on",
        "A11\\Box::setName",
        "A11\\Box::setRatio",
        "A11\\Box::setNext",
        "A11\\Box::setLabel",
        "A11\\Box::bump",
        "A11\\Box::setAll",
        "A11\\Box::bumpTwice",
        "A11\\Box::done",
        "A11\\Box::nothing",
        "A11\\Box::__clone",
        "A11\\Point::__construct",
        "A11\\Holder::hold",
    ] {
        assert!(
            a11.contains(&format!("// PHP: {name} (direct form)")),
            "{name} has no direct form\n{a11}"
        );
    }
    // A call of a form that writes followed by code that can restart, and
    // a write followed by a call, have no direct form: a restart would
    // write twice.
    for name in ["A11\\Box::bumpThenNew", "A11\\Box::renameAndBump"] {
        assert!(
            !a11.contains(&format!("// PHP: {name} (direct form)")),
            "{name} has a direct form\n{a11}"
        );
    }
}

#[test]
fn a11_borrowed_parameters_and_writes_match_php() {
    let out = assert_parity("parity_direct_a11", parity_direct_a11::ENTRIES);
    assert!(
        out.starts_with("a 2 none seven\n1.5 2.5 dflt given x|x\n"),
        "{out}"
    );
    assert!(out.contains("\n1 changed\nbox\nTypeError: A11\\twice(): Argument #2 ($b) must be of type string, array given\n"), "{out}");
    assert!(out.contains("[1,2] {\"0\":1,\"1\":2,\"2\":3,\"last\":3} 3\nnew [\"new\",\"plain\"]\nError: Cannot add element"), "{out}");
    assert!(out.contains("TypeError: Cannot assign string to property A11\\Box::$count of type int\nall 3 42\nall 7 L\n9 r2\nboth2 both2\n"), "{out}");
    assert!(
        out.contains("100 16\nafter-unset\nthrough-ref\no2\n"),
        "{out}"
    );
    assert!(out.contains("Error: Cannot modify readonly property A11\\Locked::$id\n1 you\nABC\n__set(hidden)\nsecret\n"), "{out}");
    assert!(out.contains("::$made is deprecated"), "{out}");
    assert!(out.contains("\nmade\nlazy made\ninit lazy\n5\n"), "{out}");
    assert!(
        out.ends_with("destruct first\ndestruct second\nheld\n2\ndone\n"),
        "{out}"
    );
}

#[test]
fn a10_loops_builtins_native_methods_and_property_reads_match_php() {
    let out = assert_parity("parity_direct_a10", parity_direct_a10::ENTRIES);
    assert!(
        out.starts_with("55 0 5 9\n55 0 5 9\n55 0 5 9\nint(1024)\n"),
        "{out}"
    );
    assert!(
        out.contains("float(9.223372036854776E+18)\nfloat(5.5)\n"),
        "{out}"
    );
    // `open_for('a', 'c')` increments a string: deprecated, and the
    // canonical path's.
    assert!(
        out.contains("int(20)\nint(0)\nint(4)\nint(6)\nint(13)\nint(30000)\nint(60000)\n"),
        "{out}"
    );
    assert!(
        out.contains("autoload A10\\Later\nA10\\LaterTrait\nA10\\LaterTrait\n"),
        "{out}"
    );
    assert!(
        out.contains("first unseen first\nfirst unseen first\nError: Object A10\\Base#"),
        "{out}"
    );
    assert!(out.contains("2026 stamp:2025\n2026 stamp:2025\n"), "{out}");
    assert!(
        out.ends_with("must not be accessed before initialization\ndone\n"),
        "{out}"
    );
}

#[test]
fn committed_fixture_is_current() {
    let (source, count) =
        generated_units_with(&["parity_committed"], NativeBodies::Committed).remove(0);
    assert!(source.contains("ctx.committed_call("));
    assert!(source.contains("ctx.committed_method("));
    assert!(source.contains("ctx.direct_assign_prop("));
    assert!(!source.contains("Restarts"));
    check_generated("parity_committed.rs", &source, count, false);
}

#[test]
fn committed_calls_and_materialized_traces_match_php() {
    use phera_vm::native_aot::committed::{AotCommittedFn, Outcome};
    use std::sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    };

    // Only nested calls use the descriptor's stack entry. Replacing it
    // also probes the identity guard on a statically named CallDirect.
    static INNER: OnceLock<AotCommittedFn> = OnceLock::new();
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let mut entries = parity_committed::ENTRIES.to_vec();
    let inner = &mut entries
        .iter_mut()
        .find(|(ord, _)| *ord == 1)
        .expect("inner")
        .1;
    INNER.set(inner.committed.expect("stack body")).unwrap();
    inner.committed = Some(|ctx, frame, args| {
        let result = INNER.get().unwrap()(ctx, frame, args);
        if matches!(result, Outcome::Value(_)) {
            CALLS.fetch_add(1, Ordering::Relaxed);
        }
        result
    });
    assert_parity("parity_committed", &entries);
    assert!(
        CALLS.load(Ordering::Relaxed) > 0,
        "inner never returned directly"
    );
}

#[test]
fn committed_depth_fixture_is_current() {
    let (source, count) =
        generated_units_with(&["parity_depth"], NativeBodies::Committed).remove(0);
    assert!(source.contains("ctx.committed_call("));
    check_generated("parity_depth.rs", &source, count, false);
}

#[rustfmt::skip]
#[allow(clippy::all, unused)]
#[path = "fixtures/parity_depth.rs"]
mod parity_depth;

#[test]
fn committed_recursion_obeys_php_frame_limit() {
    use phera_extension_api::{ClassEntry, Registry};
    use std::task::{Context, Poll, Waker};

    let source = include_bytes!("fixtures/parity_depth.php");
    let unit =
        Arc::new(compile_bytes_for_target(source, "parity_depth.php", ImageTarget::Cli).unwrap());
    let mut classes = Registry::new();
    classes.class(ClassEntry::interface("Throwable"));
    classes.class(ClassEntry {
        interfaces: &["Throwable"],
        ..ClassEntry::class("Error")
    });
    let classes = Arc::new(classes);
    for native in [false, true] {
        let mut vm = phera_vm::Vm::new(classes.clone());
        vm.frame_limit = 8;
        if native {
            vm.set_native_registry(registry("parity_depth", parity_depth::ENTRIES));
        }
        // No extensions or asynchronous operations in this fixture.
        {
            let mut run = std::pin::pin!(vm.run(unit.clone()));
            let mut context = Context::from_waker(Waker::noop());
            assert_eq!(run.as_mut().poll(&mut context), Poll::Ready(0));
        }
        assert_eq!(vm.output, b"5\n6\n7\nlimit\nlimit\n");
    }
}
