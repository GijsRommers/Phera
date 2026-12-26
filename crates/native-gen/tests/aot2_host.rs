//! Runs AOT 2.0 code in the VM and checks it against the interpreter and PHP
//! 8.5.
//!
//! `aot2_codegen` hosts generated code in a small machine that counts every
//! reference. Here the host is the real one, so these scripts are about what
//! only it does: instructions left to the interpreter, calls the build could
//! not resolve, frames for whoever looks at the stack, and declarations that
//! turn compiled code off.
//!
//! When the generator or the bytecode changes, regenerate the code with
//! `PHERA_BLESS=1 cargo test -p phera-native-gen --test aot2_host` and review
//! the diff.

#[allow(dead_code)] // `aot2_codegen` uses the rest.
#[path = "aot2/program.rs"]
mod program;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use phera_aot::ImageTarget;
use phera_bytecode::facts::{BuildMode, SoundMask};
use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_native_gen::HotEntry;
use phera_native_gen::aot2::emit::{Build, Emitted, emit};
use phera_native_gen::aot2::{Native, budget};
use phera_runtime::Runtime;
use phera_runtime::image::{native_abi, native_facts, native_inventory};
use phera_vm::aot2::ProgramTables;
use phera_vm::native_aot::NativeAotRegistry;

use program::Program;

macro_rules! code {
    ($name:ident, $path:literal) => {
        #[allow(clippy::all, unused)]
        #[path = $path]
        mod $name;
    };
}
code!(aliases, "fixtures/aot2_host/aliases.rs");
code!(arithmetic, "fixtures/aot2_host/arithmetic.rs");
code!(arms, "fixtures/aot2_host/arms.rs");
code!(boundary, "fixtures/aot2_host/boundary.rs");
code!(bridge, "fixtures/aot2_host/bridge.rs");
code!(callback_loops, "fixtures/aot2_host/callback_loops.rs");
code!(callbacks, "fixtures/aot2_host/callbacks.rs");
code!(calls, "fixtures/aot2_host/calls.rs");
code!(chain, "fixtures/aot2_host/chain.rs");
code!(clone, "fixtures/aot2_host/clone.rs");
code!(closures, "fixtures/aot2_host/closures.rs");
code!(dynamic, "fixtures/aot2_host/dynamic.rs");
code!(finish, "fixtures/aot2_host/finish.rs");
code!(getters, "fixtures/aot2_host/getters.rs");
code!(guards, "fixtures/aot2_host/guards.rs");
code!(guesses, "fixtures/aot2_host/guesses.rs");
code!(leaving, "fixtures/aot2_host/leaving.rs");
code!(magic, "fixtures/aot2_host/magic.rs");
code!(namespaces, "fixtures/aot2_host/namespaces.rs");
code!(objects, "fixtures/aot2_host/objects.rs");
code!(offcall, "fixtures/aot2_host/offcall.rs");
code!(natives, "fixtures/aot2_host/natives.rs");
code!(narrowed, "fixtures/aot2_host/narrowed.rs");
code!(quoted, "fixtures/aot2_host/quoted.rs");
code!(references, "fixtures/aot2_host/references.rs");
code!(scope, "fixtures/aot2_host/scope.rs");
code!(settled, "fixtures/aot2_host/settled.rs");
code!(collected, "fixtures/aot2_host/collected.rs");
code!(constants, "fixtures/aot2_host/constants.rs");
code!(wide, "fixtures/aot2_host/wide.rs");
code!(statics, "fixtures/aot2_host/statics.rs");
code!(texts, "fixtures/aot2_host/texts.rs");
code!(again, "fixtures/aot2_host/again.rs");
code!(turns, "fixtures/aot2_host/turns.rs");
code!(unassigned, "fixtures/aot2_host/unassigned.rs");
code!(world, "fixtures/aot2_host/world.rs");

fn fixture(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/aot2_host")
        .join(file)
}

/// What `phera build --aot2-all` makes of a script, and of the files in the
/// directory with its name.
fn generate(name: &str) -> Emitted {
    let read = |path: &Path| std::fs::read_to_string(path).expect("read script");
    let mut files = vec![(
        "index.php".to_owned(),
        read(&fixture(&format!("{name}.php"))),
    )];
    for file in std::fs::read_dir(fixture(name)).into_iter().flatten() {
        let path = file.expect("read directory").path();
        let file = path.file_name().expect("file name").to_string_lossy();
        files.push((format!("{name}/{file}"), read(&path)));
    }
    generate_from(&files, |_| None)
}

/// The same for files with the profile `hot` makes of the first one.
fn generate_from(
    files: &[(String, String)],
    hot: impl FnOnce(&phera_bytecode::CompiledUnit) -> Option<Vec<HotEntry>>,
) -> Emitted {
    let directory = tempfile::tempdir().expect("temporary directory");
    for (name, code) in files {
        let path = directory.path().join(name);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("make directory");
        std::fs::write(path, code).expect("write script");
    }
    let world = Program::load(directory.path(), BuildMode::Hybrid).world;
    let units = world.units.iter().zip(&world.unit_facts);
    let units: Vec<_> = units
        .map(|(file, facts)| {
            let mut unit = phera_bytecode::CompiledUnit::clone(&file.unit);
            unit.facts = Some(Arc::new(facts.clone()));
            unit
        })
        .collect();
    let hot = hot(&units[0]);
    let native = |native: phera_vm::aot2::NativeFacts| Native {
        name: native.name,
        frameless: native.frameless,
        references: native.references,
        returns: SoundMask(native.returns.0),
        accepts: native.accepts.map(|mask| SoundMask(mask.0)),
    };
    let module = emit(&Build {
        units: &units.iter().collect::<Vec<_>>(),
        facts: &world.program_facts,
        natives: native_facts(ImageTarget::Cli)
            .into_iter()
            .map(native)
            .collect(),
        builtins: &native_inventory(ImageTarget::Cli).functions,
        hot: hot.as_deref(),
        budget: 4 * budget::DEFAULT_BUDGET,
        kernels: vec![Vec::new(); units.len()],
        everything: hot.is_none(),
    });
    let module = module.expect("bodies");
    if std::env::var_os("PHERA_AOT2_STATISTICS").is_some() {
        println!("without a body: {:?}", module.module.skipped);
    }
    module
}

fn run(script: &Path, tables: Option<ProgramTables>) -> (i32, String) {
    let mut runtime = Runtime::new();
    let mut program = None;
    if let Some(tables) = tables {
        let registry = NativeAotRegistry::new(native_abi()).with_aot2(tables);
        if std::env::var_os("PHERA_AOT2_STATISTICS").is_some() {
            program = registry.aot2().cloned();
        }
        if let Some(program) = &program {
            program.record_leaves();
        }
        runtime = runtime
            .try_with_native_registry(Arc::new(registry))
            .expect("matching runtime ABI hash");
    }
    let result = runtime
        .run_file_blocking(script, &[], None)
        .expect("run the script in Phera");
    if let Some(program) = program {
        println!("{}", program.report());
    }
    let output = String::from_utf8_lossy(&result.output).into_owned();
    (result.status, output)
}

fn run_php85(script: &Path) -> Option<String> {
    let php = find_php()?;
    php_version_id().filter(|id| (80_500..80_600).contains(id))?;
    let output = Command::new(php)
        .arg("-n")
        .arg(script)
        .env_clear()
        .output()
        .expect("run PHP 8.5");
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The committed code is current, and does what the interpreter and PHP do.
fn check(name: &str, tables: ProgramTables) {
    let source = generate(name).source;
    let path = fixture(&format!("{name}.rs"));
    if std::env::var_os("PHERA_BLESS").is_some() {
        std::fs::write(&path, &source).expect("write fixture");
        // This program still has the code of before, which can do anything
        // with other bytecode. The next build runs the new one.
        return;
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == source,
        "{} is stale: run this test with PHERA_BLESS=1",
        path.display()
    );
    let script = fixture(&format!("{name}.php"));
    let interpreted = run(&script, None);
    assert_eq!(run(&script, Some(tables)), interpreted, "{name}");
    if let Some(php) = run_php85(&script) {
        assert_eq!(interpreted.1, php, "{name}: PHP 8.5 differs");
    }
}

#[test]
fn untyped_arithmetic_keeps_every_representation() {
    check("arithmetic", arithmetic::TABLES);
}

#[test]
fn what_has_no_compiled_form_runs_in_the_interpreter() {
    check("bridge", bridge::TABLES);
}

#[test]
fn hot_calls_across_the_boundary_keep_arguments_and_receivers() {
    check("boundary", boundary::TABLES);
}

#[test]
fn clones_run_their_hook_and_spreads_fill_defaults() {
    check("clone", clone::TABLES);
}

#[test]
fn what_runs_no_php_code_is_done_in_place() {
    check("settled", settled::TABLES);
}

#[test]
fn a_function_with_many_registers_is_compiled() {
    check("wide", wide::TABLES);
    let names: Vec<_> = wide::TABLES.entries.iter().map(|entry| entry.1).collect();
    assert!(names.contains(&"wide"), "{names:?}");
}

#[test]
fn collected_arguments_are_what_a_trace_shows() {
    check("collected", collected::TABLES);
    // `shifted` and `lists` write to theirs, `floats` converts them.
    let names = collected::TABLES.entries.iter();
    let names = names.filter(|entry| collected::TABLES.collectors.contains(&entry.0));
    let names: Vec<_> = names.map(|entry| entry.1).collect();
    for name in ["Kinds::is", "Kinds::any", "Kinds::of", "traced", "keeps"] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    for name in ["shifted", "lists", "floats"] {
        assert!(!names.contains(&name), "{name}: {names:?}");
    }
}

#[test]
fn members_are_found_by_name() {
    check("dynamic", dynamic::TABLES);
}

#[test]
fn a_renamed_class_leaves_compiled_code_on() {
    check("aliases", aliases::TABLES);
    let registry = Arc::new(NativeAotRegistry::new(native_abi()).with_aot2(aliases::TABLES));
    let program = registry.aot2().expect("bodies").clone();
    program.record_leaves();
    let runtime = Runtime::new()
        .try_with_native_registry(registry)
        .expect("matching runtime ABI hash");
    runtime
        .run_file_blocking(fixture("aliases.php"), &[], None)
        .expect("run the script in Phera");
    // The script calls `of_old_name` 20 times. The interpreter makes the
    // objects before each call without entering their constructor.
    let entered: u32 = program.statistics().iter().map(|row| row.1).sum();
    assert!(entered >= 20, "{}", program.report());
}

/// `aot2_registers` looks at the names for many more uses.
#[test]
fn a_variable_without_a_value_has_no_register() {
    check("unassigned", unassigned::TABLES);
}

#[test]
fn declarations_the_build_did_not_see_turn_compiled_code_off() {
    check("world", world::TABLES);
}

#[test]
fn calls_in_a_namespace_keep_the_function_they_found() {
    check("namespaces", namespaces::TABLES);
}

#[test]
fn a_call_behind_a_guard_is_made_once() {
    check("guards", guards::TABLES);
}

#[test]
fn compiled_calls_keep_moved_strings_and_write_back_captures() {
    check("chain", chain::TABLES);
}

#[test]
fn a_missing_property_is_asked_of_the_getter() {
    check("magic", magic::TABLES);
}

#[test]
fn nested_bodies_leave_together() {
    // As deep as in a script, which has a larger stack than a test.
    let stack = phera_value::stack::PHP_STACK_BYTES;
    std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            phera_value::stack::prepare(stack);
            check("leaving", leaving::TABLES);
        })
        .expect("start a thread")
        .join()
        .expect("the thread of the script");
}

#[test]
fn getters_inline_and_static_elements_and_return_checks_stay_exact() {
    check("getters", getters::TABLES);
}

#[test]
fn built_in_functions_and_methods_are_called_without_the_interpreter() {
    check("natives", natives::TABLES);
}

#[test]
fn objects_that_take_over_the_memory_of_others_are_new_objects() {
    check("objects", objects::TABLES);
}

#[test]
fn functions_that_read_the_scope_of_their_caller_see_all_of_it() {
    check("scope", scope::TABLES);
}

#[test]
fn static_variables_a_function_writes_stay_one_variable() {
    check("statics", statics::TABLES);
}

#[test]
fn missing_methods_and_replaced_receivers_are_called_as_php_does() {
    check("calls", calls::TABLES);
}

#[test]
fn calls_with_few_targets_still_find_the_methods_of_unseen_classes() {
    check("arms", arms::TABLES);
}

#[test]
fn closures_keep_their_captures_and_the_class_around_them() {
    check("closures", closures::TABLES);
}

#[test]
fn callbacks_of_built_ins_leave_their_compiled_caller_as_it_was() {
    check("callback_loops", callback_loops::TABLES);
}

#[test]
fn a_built_in_that_called_back_returns_to_its_compiled_caller() {
    check("callbacks", callbacks::TABLES);
}

#[test]
fn variables_that_are_references_are_one_variable() {
    check("references", references::TABLES);
}

/// `$callback` is anything but null where it is called, which is neither
/// every type nor a reference. The body has code for that call.
#[test]
fn a_value_of_a_narrowed_type_is_no_reference() {
    check("narrowed", narrowed::TABLES);
    let source = generate("narrowed").source;
    let body = |name: &str| {
        let (_, behind) = source
            .split_once(&format!("/// `{name}`\n"))
            .expect("a body");
        behind.split_once("\nstatic ").expect("its table").0
    };
    for name in ["tapped", "kept"] {
        assert!(body(name).contains("slow_value("), "{name}: {}", body(name));
    }
    assert!(body("place").contains("call_frameless_2("));
}

#[test]
fn a_guessed_type_only_decides_what_runs_compiled() {
    check("guesses", guesses::TABLES);
}

#[test]
fn short_texts_and_arrays_with_keys_stay_exact() {
    check("texts", texts::TABLES);
}

#[test]
fn long_loops_go_on_in_compiled_code() {
    check("turns", turns::TABLES);
    let registry = Arc::new(NativeAotRegistry::new(native_abi()).with_aot2(turns::TABLES));
    let program = registry.aot2().expect("bodies").clone();
    program.record_leaves();
    let runtime = Runtime::new()
        .try_with_native_registry(registry)
        .expect("matching runtime ABI hash");
    runtime
        .run_file_blocking(fixture("turns.php"), &[], None)
        .expect("run the script in Phera");
    let entered = program.loops_entered();
    assert!(entered >= 12, "{}", program.report());
}

/// Far fewer turns than the interpreter's budget, so it is only the leaving
/// that brings the loops back. One that leaves in each turn is given up.
#[test]
fn a_loop_goes_on_in_compiled_code_after_its_body_left() {
    check("again", again::TABLES);
    let registry = Arc::new(NativeAotRegistry::new(native_abi()).with_aot2(again::TABLES));
    let program = registry.aot2().expect("bodies").clone();
    program.record_leaves();
    let runtime = Runtime::new()
        .try_with_native_registry(registry)
        .expect("matching runtime ABI hash");
    runtime
        .run_file_blocking(fixture("again.php"), &[], None)
        .expect("run the script in Phera");
    let entered = program.loops_entered();
    assert!((8..=20).contains(&entered), "{}", program.report());
}

#[test]
fn a_body_that_leaves_ends_in_the_interpreter_and_its_caller_goes_on() {
    check("finish", finish::TABLES);
    let registry = Arc::new(NativeAotRegistry::new(native_abi()).with_aot2(finish::TABLES));
    let program = registry.aot2().expect("bodies").clone();
    program.record_leaves();
    let runtime = Runtime::new()
        .try_with_native_registry(registry)
        .expect("matching runtime ABI hash");
    runtime
        .run_file_blocking(fixture("finish.php"), &[], None)
        .expect("run the script in Phera");
    let statistics = program.statistics();
    let counts = |name: &str| {
        let &(number, ..) = finish::TABLES
            .entries
            .iter()
            .find(|entry| entry.1 == name)
            .unwrap_or_else(|| panic!("a body for {name}"));
        let row = statistics.iter().find(|row| row.0 == number);
        row.map_or((0, 0), |&(_, entered, left)| (entered, left))
    };
    // How often `body` handed over its frame while it waited on `callee`.
    let report = program.report();
    let handed_over = |body: &str, callee: &str| -> u64 {
        let call = format!(") {callee}");
        let mut total = 0;
        for line in report.lines() {
            let Some(rest) = line.strip_prefix("aot2: left") else {
                continue;
            };
            let Some((count, rest)) = rest.trim_start().split_once(' ') else {
                continue;
            };
            let Some((name, rest)) = rest.split_once(" at ") else {
                continue;
            };
            let flags = rest
                .split(" flags ")
                .nth(1)
                .and_then(|rest| rest.split(' ').next());
            let waited = flags
                .and_then(|flags| flags.parse::<u32>().ok())
                .is_some_and(|flags| flags & 1 != 0);
            let called = rest.contains("CallDirect") || rest.trim_end().ends_with(call.as_str());
            if name == body && waited && called {
                total += count.parse::<u64>().expect("a count");
            }
        }
        total
    };
    // `lookup` leaves wherever it walks an object, and the interpreter
    // finishes it there: `caller` itself never hands over its frame.
    let (entered, left) = counts("caller");
    assert!(entered > 0, "caller ran compiled\n{report}");
    assert_eq!(left, 0, "caller stays in compiled code\n{report}");
    assert!(report.contains(" lookup at "), "lookup left\n{report}");
    for (body, callee) in [
        ("caller", "lookup"),
        ("outer", "holder"),
        ("guarded", "check"),
        ("Child::run", "make"),
        ("Shelf::both", "get"),
        ("speller", "spell"),
    ] {
        assert_eq!(
            handed_over(body, callee),
            0,
            "{body} waits for {callee}\n{report}"
        );
    }
    // A warning's handler runs first, in the outer interpreter.
    assert!(handed_over("asker", "missing") > 0, "asker left\n{report}");
}

#[test]
fn a_switched_off_body_runs_in_the_interpreter_for_its_direct_callers() {
    check("offcall", offcall::TABLES);
    let registry = Arc::new(NativeAotRegistry::new(native_abi()).with_aot2(offcall::TABLES));
    let program = registry.aot2().expect("bodies").clone();
    program.record_leaves();
    let runtime = Runtime::new()
        .try_with_native_registry(registry)
        .expect("matching runtime ABI hash");
    let first = runtime
        .run_file_blocking(fixture("offcall.php"), &[], None)
        .expect("run the script in Phera");
    let statistics = program.statistics();
    let report = program.report();
    let counts = |name: &str| {
        let &(number, ..) = offcall::TABLES
            .entries
            .iter()
            .find(|entry| entry.1 == name)
            .unwrap_or_else(|| panic!("a body for {name}\n{report}"));
        let row = statistics.iter().find(|row| row.0 == number);
        row.map_or((0, 0), |&(_, entered, left)| (entered, left))
    };
    // Each callee left until it was switched off, and was then called
    // through the interpreter: far fewer leaves than calls, and its callers
    // never handed over their frames.
    // (`release` makes a destructor due, which its caller hands over for.)
    // `Box::many` also catches what `Box::pick` throws, in compiled code.
    for (caller, callee, calls) in [("caller", "walk", 300), ("Box::many", "Box::pick", 200)] {
        let (_, left) = counts(callee);
        assert!(left > 0, "{callee} left\n{report}");
        assert!(left < calls / 2, "{callee} was switched off\n{report}");
        assert_eq!(counts(caller).1, 0, "{caller} stays compiled\n{report}");
    }
    // The world of the next run has the bodies again, but the program keeps
    // them switched off: calls of them from the runtime go to the
    // interpreter, not back into the prologue that sent them there.
    let again = runtime
        .run_file_blocking(fixture("offcall.php"), &[], None)
        .expect("run the script in Phera again");
    assert_eq!(
        String::from_utf8_lossy(&again.output),
        String::from_utf8_lossy(&first.output)
    );
}

/// What a constant's name stands for is in the code, and nothing is asked at
/// run time but whether the class is there. Not visible, deprecated or
/// computed ones are the runtime's.
#[test]
fn constants_of_classes_are_their_literals() {
    check("constants", constants::TABLES);
    let code = std::fs::read_to_string(fixture("constants.rs")).expect("read code");
    let sum = code.split("/// `Base::sum`").nth(1).expect("a body");
    let sum = sum.split("static ").next().expect("its code");
    assert_eq!(sum.matches("rt.class_constant(").count(), 1, "{sum}");
}

/// The files with the constants have no code of their own here.
#[test]
fn constants_of_classes_in_other_files_are_literals_too() {
    check("quoted", quoted::TABLES);
    let code = std::fs::read_to_string(fixture("quoted.rs")).expect("read code");
    assert!(!code.contains("rt.class_constant("), "{code}");
}

/// More classes use the trait than get a copy of its method each without a
/// profile; one that names the class it ran in, as PHP writes it, gets one.
#[test]
fn a_trait_has_bodies_for_the_classes_the_profile_names() {
    let code = r#"<?php
trait Counts {
    private int $count = 0;
    public function count(int $by): int {
        for ($i = 0; $i < $by; $i++) { $this->count += $i & 3; }
        return $this->count;
    }
}
final class FirstOne { use Counts; }
final class SecondOne { use Counts; }
final class ThirdOne { use Counts; }
final class FourthOne { use Counts; }
final class FifthOne { use Counts; }
echo (new FifthOne)->count(1000), (new FirstOne)->count(3);
"#;
    let made = generate_from(&[("index.php".to_owned(), code.to_owned())], |unit| {
        let function = 1 + unit
            .functions
            .iter()
            .position(|function| function.name.contains("count"))
            .expect("the method") as u32;
        Some(vec![HotEntry {
            at: (unit.source_hash.expect("a hash"), function),
            calls: 100_000,
            steps: 10_000_000,
            classes: vec![("FifthOne".to_owned(), 100_000)],
        }])
    });
    let table = |name: &str| -> Vec<&str> {
        let table = made.source.split(name).nth(1).expect("a table");
        let rows = table.lines().skip(1).map(str::trim);
        rows.take_while(|row| *row != "],").collect()
    };
    let copies = table("\n    copies: &[");
    let [copy] = copies.as_slice() else {
        panic!("one copy: {copies:?}");
    };
    let class = copy.split("class: ").nth(1).expect("its class");
    let class: usize = class[..class.find(',').expect("a number")]
        .parse()
        .expect("a number");
    let class = table("\n    classes: &[")[class];
    assert!(class.contains("\"fifthone\""), "{class}");
}
