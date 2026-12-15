//! The word VM (`phera_vm::word_vm`) runs PHP from source to output and is
//! held to three standards at once:
//!
//! ```text
//! script.php ─ compile ─ word code ─ WordVm ─┐
//!            └ compile ─ bytecode ── Vm ─────┼─ the same bytes
//! PHP 8.5, when one is installed ────────────┘
//! ```
//!
//! and after each run nothing may be left on its heap.
//!
//! - `word_vm_parity/*.php` are programs written for this test, with the
//!   output of `php -n` beside them in `*.php.out`.
//! - `benchmarks/*.php` are the repository's benchmarks.
//! - `tests/fixtures/**/*.phpt` is the whole collection of PHP fixtures
//!   (see [`corpus`]).
//! - [`kernels`] proves that each of the 94 frameless built-ins really runs.
//! - [`measure`] has the timings, for `--release -- --ignored`.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_bytecode::CompiledUnit;
use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::image::compile_bytes_for_target;
use phera_runtime::word_vm_host::{RuntimeHost, WordRun};
use phera_runtime::{ImageTarget, Runtime};
use phera_vm::word_vm::Outcome;

#[path = "word_vm_parity/corpus.rs"]
mod corpus;
#[path = "word_vm_parity/kernels.rs"]
mod kernels;
#[path = "word_vm_parity/measure.rs"]
mod measure;

fn programs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/word_vm_parity")
}

fn repository() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().expect("the repository")
}

fn compile(script: &Path) -> CompiledUnit {
    let source = std::fs::read(script).expect("the script");
    compile_bytes_for_target(&source, &script.to_string_lossy(), ImageTarget::Cli).expect("compile")
}

/// Runs a script on the word VM. It has to support all of it.
fn run_word(script: &Path) -> WordRun {
    let run = RuntimeHost::default().run(&compile(script));
    let run = run.unwrap_or_else(|feature| panic!("{}: {feature}", script.display()));
    if let Outcome::Unsupported(feature) = &run.outcome {
        panic!("{}: {feature}", script.display());
    }
    assert_eq!(
        run.leaked,
        0,
        "{}: values are left on the heap",
        script.display()
    );
    run
}

/// Runs a script on the VM every Phera program runs on.
fn run_general(script: &Path) -> Vec<u8> {
    let result = Runtime::new().run_file_blocking(script, &[], None);
    result.expect("run").output
}

/// What PHP 8.5 prints, if one is installed.
fn run_php(script: &Path) -> Option<Vec<u8>> {
    let php = find_php()?;
    if !php_version_id().is_some_and(|id| (80500..80600).contains(&id)) {
        return None;
    }
    let run = Command::new(php)
        .args(["-n", "-d", "display_errors=1", "-d", "log_errors=0"])
        .arg(script)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run PHP");
    Some(run.stdout)
}

/// The output as text, with the directory of the programs replaced.
fn readable(output: &[u8]) -> String {
    String::from_utf8_lossy(output).replace(&programs().display().to_string(), "%DIR%")
}

/// Holds a program of this test to PHP's recorded output on both VMs.
fn check(name: &str) {
    let expected = check_word(name);
    let general = run_general(&programs().join(format!("{name}.php")));
    assert_eq!(
        readable(&general),
        expected,
        "{name}: the general VM differs from PHP"
    );
}

/// The same for the word VM alone. Answers the recorded output.
fn check_word(name: &str) -> String {
    let script = programs().join(format!("{name}.php"));
    let recorded = programs().join(format!("{name}.php.out"));
    let expected = std::fs::read_to_string(recorded).expect("the recorded output");
    if let Some(php) = run_php(&script) {
        assert_eq!(
            readable(&php),
            expected,
            "{name}.php.out is not what PHP prints"
        );
    }
    let word = run_word(&script);
    assert_eq!(
        readable(&word.output),
        expected,
        "{name}: the word VM differs from PHP"
    );
    expected
}

#[test]
fn integers_overflow_and_floats_follow_ieee_754() {
    check("numbers");
}

/// Not for the general VM, which does not give this warning yet.
#[test]
fn a_condition_on_nan_warns() {
    check_word("nan-conditions");
}

/// Not for the general VM, which lets the exception out of the function.
#[test]
fn a_return_type_is_checked_inside_the_try() {
    check_word("return-checks");
}

#[test]
fn arrays_and_strings_are_copied_and_references_shared() {
    check("copies-and-references");
}

#[test]
fn frame_ownership_tracks_arguments_and_captures() {
    check("frame-ownership");
}

#[test]
fn finally_destructors_and_handlers_run_in_order() {
    check("exceptions-and-destructors");
}

#[test]
fn classes_and_magic_methods() {
    check("objects");
}

#[test]
fn strict_types_convert_nothing() {
    check("strict-types");
}

#[test]
fn names_returns_and_the_end_of_a_script() {
    check("names-and-endings");
}

#[test]
fn kernels_of_the_zend_benchmark() {
    check("zend-kernels");
}

#[test]
fn the_94_built_ins_with_a_kernel() {
    check("kernels");
}

/// The benchmarks print results, not times, so their output is comparable.
#[test]
fn benchmarks_give_the_same_results() {
    for name in measure::BENCHMARKS {
        let script = repository().join(format!("benchmarks/{name}.php"));
        let word = run_word(&script);
        assert_eq!(
            readable(&word.output),
            readable(&run_general(&script)),
            "{name}: the word VM differs from the general VM"
        );
        if let Some(php) = run_php(&script) {
            assert_eq!(
                readable(&word.output),
                readable(&php),
                "{name}: differs from PHP"
            );
        }
    }
}
