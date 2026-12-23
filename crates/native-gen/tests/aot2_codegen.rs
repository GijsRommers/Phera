//! Runs AOT 2.0 code: generated for PHP fixtures, committed next to them,
//! compiled into this test and hosted by a small strict machine.
//!
//! What is compared is what a PHP program can see: the output, with the
//! order of destructors and the traces of exceptions in it. What the machine
//! adds is what a PHP program cannot see: every reference count is exact and
//! nothing is alive at the end, on every way out of every body.
//!
//! `aot2_fixtures` checks that the committed code is current, and
//! regenerates it.

#[path = "aot2/classes.rs"]
mod classes;
#[allow(dead_code)] // `aot2_fixtures` uses the rest.
#[path = "aot2/fixture.rs"]
mod fixture;
#[path = "aot2/interpreter.rs"]
mod interpreter;
#[allow(dead_code)] // `aot2_fixtures` uses the rest.
#[path = "aot2/program.rs"]
mod program;
#[path = "aot2/runtime.rs"]
mod runtime;
#[path = "aot2/values.rs"]
mod values;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_native_gen::aot2::abi::ShadowFrame;

use fixture::Fixture;
use runtime::{Entry, Machine, Plan};

macro_rules! fixture {
    ($name:ident, $path:literal) => {
        #[allow(clippy::all, unused)]
        #[path = $path]
        mod $name;
    };
}
fixture!(loops, "fixtures/aot2/loops.rs");
fixture!(objects, "fixtures/aot2/objects.rs");
fixture!(references, "fixtures/aot2/references.rs");
fixture!(exceptions, "fixtures/aot2/exceptions.rs");
fixture!(strings, "fixtures/aot2/strings.rs");
fixture!(split_strings, "fixtures/aot2/split/strings.rs");
fixture!(
    split_framework,
    "fixtures/aot2/split/bench_framework_patterns.rs"
);
fixture!(bench_calls, "fixtures/aot2/bench_calls.rs");
fixture!(
    bench_framework_patterns,
    "fixtures/aot2/bench_framework_patterns.rs"
);

impl Fixture {
    /// The output with every reference accounted for, and the machine.
    fn run<'p>(&'p self, registry: &[(u32, Entry<'p>)], plan: Plan) -> (String, Machine<'p>) {
        let mut machine = Machine::new(&self.program, registry, plan);
        machine.run_script();
        assert_eq!(
            machine.heap.live_count(),
            0,
            "{} with {plan:?} leaks {:#?}",
            self.name,
            machine.heap.leaks()
        );
        let output = String::from_utf8(std::mem::take(&mut machine.output)).expect("UTF-8");
        (output, machine)
    }

    /// What Phera and, when there is one, PHP 8.5 print for the script.
    fn expected(&self) -> String {
        let directory = tempfile::tempdir().expect("temporary directory");
        let script = directory.path().join("index.php");
        std::fs::write(&script, &self.source).expect("write script");
        let result = phera_runtime::Runtime::new().run_file_blocking(&script, &[], None);
        let result = result.expect("run the script in Phera");
        let phera = String::from_utf8(result.output).expect("UTF-8");
        if let Some(php) = php85() {
            let output = Command::new(php)
                .arg("-n")
                .arg(&script)
                .env_clear()
                .output()
                .expect("run PHP");
            let output = String::from_utf8(output.stdout).expect("UTF-8");
            assert_eq!(phera, output, "Phera and PHP 8.5 disagree on {}", self.name);
        }
        phera
    }

    /// The whole comparison, with the code in `registry`. Every kind of exit
    /// in `kinds`, which are flags of [`ShadowFrame`], has to have happened.
    fn check<'p>(&'p self, registry: &[(u32, Entry<'p>)], kinds: &[u32]) {
        let expected = self.expected();
        let (interpreted, _) = self.run(&[], Plan::default());
        assert_eq!(interpreted, expected, "the test's interpreter is wrong");

        let (compiled, machine) = self.run(registry, Plan::default());
        assert_eq!(compiled, expected, "{}", self.name);
        assert!(machine.entered > 0);
        let helpers = machine.asked;

        // Leaving at every place a body can leave at, one per run.
        let mut exits = BTreeSet::new();
        for suspend in [false, true] {
            let plan = Plan {
                refuse: None,
                suspend,
            };
            let (output, mut machine) = self.run(registry, plan);
            assert_eq!(output, expected, "{} with {plan:?}", self.name);
            exits.append(&mut machine.exits);
            for number in 0..helpers.max(machine.asked) {
                let plan = Plan {
                    refuse: Some(number),
                    suspend,
                };
                let (output, mut machine) = self.run(registry, plan);
                assert_eq!(output, expected, "{} with {plan:?}", self.name);
                exits.append(&mut machine.exits);
            }
        }
        for &kind in kinds {
            assert!(
                exits.iter().any(|&(_, _, flags)| flags == kind),
                "{} never left with flags {kind}",
                self.name
            );
        }
    }
}

/// Leaving between two instructions.
const PLAIN: u32 = 0;

/// Whether the interpreter is never needed once the code is entered.
fn never_leaves<'p>(fixture: &'p Fixture, registry: &[(u32, Entry<'p>)]) -> bool {
    let (_, machine) = fixture.run(registry, Plan::default());
    machine.exits.is_empty()
}

fn php85() -> Option<PathBuf> {
    let php = find_php()?;
    php_version_id().filter(|id| (80_500..80_600).contains(id))?;
    Some(php)
}

#[test]
fn loops_stay_unboxed_and_leave_exactly() {
    Fixture::new("loops").check(&loops::registry(), &[PLAIN]);
}

#[test]
fn properties_and_method_calls() {
    Fixture::new("objects").check(
        &objects::registry(),
        &[
            PLAIN,
            ShadowFrame::AWAIT_RESULT,
            ShadowFrame::RESULT_READY,
            ShadowFrame::STATIC_CLASS,
        ],
    );
}

#[test]
fn variables_that_are_references() {
    Fixture::new("references").check(&references::registry(), &[PLAIN, ShadowFrame::AWAIT_RESULT]);
}

#[test]
fn exceptions_and_traces() {
    Fixture::new("exceptions").check(
        &exceptions::registry(),
        &[
            PLAIN,
            ShadowFrame::AWAIT_RESULT,
            ShadowFrame::PENDING_EXCEPTION,
            ShadowFrame::RESULT_READY,
        ],
    );
}

#[test]
fn strings_arrays_and_regular_expressions() {
    let registry = if phera_bytecode::SPLIT_BUILTIN_FALLBACKS {
        split_strings::registry()
    } else {
        strings::registry()
    };
    let fixture = Fixture::new("strings");
    fixture.check(&registry, &[PLAIN, ShadowFrame::AWAIT_RESULT]);
    // Six attempts in Router::match and three in last_digits. These use
    // both register and literal patterns and reuse the output local.
    let (_, machine) = fixture.run(&registry, Plan::default());
    assert_eq!(machine.borrowed_matches, 9);
}

#[test]
fn call_benchmark() {
    let fixture = Fixture::new("bench_calls");
    // Its calls take their temporaries over, so none has a receiver or an
    // argument left to release when its result is ready.
    fixture.check(
        &bench_calls::registry(),
        &[PLAIN, ShadowFrame::AWAIT_RESULT],
    );
    assert!(never_leaves(&fixture, &bench_calls::registry()));
}

#[test]
fn framework_benchmark() {
    let fixture = Fixture::new("bench_framework_patterns");
    let registry = if phera_bytecode::SPLIT_BUILTIN_FALLBACKS {
        split_framework::registry()
    } else {
        bench_framework_patterns::registry()
    };
    fixture.check(&registry, &[PLAIN, ShadowFrame::AWAIT_RESULT]);
    assert!(never_leaves(&fixture, &registry));
}

#[test]
fn generated_code_borrows_the_value_heap_word_slice() {
    use phera_native_gen::aot2::abi::{Aot2Res, Aot2Val};
    use phera_value::val8::Val;

    // This must compile without translating, copying, or casting the slice.
    fn generated(args: &[Aot2Val]) -> Aot2Res {
        Aot2Res::new(args[1])
    }
    let args = [Val::NULL, Val::small_str(b"\x00\xffabc").unwrap()];
    let returned: Val = generated(&args).val();
    assert_eq!(returned, args[1]);
    assert_eq!(Aot2Res::DECLINED.val(), Val::DECLINED);
    assert_eq!(size_of::<Aot2Val>(), 8);
    assert!(!std::mem::needs_drop::<Aot2Val>());
}
