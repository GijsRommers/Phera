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
fixture!(exceptions, "fixtures/aot2/exceptions.rs");
fixture!(strings, "fixtures/aot2/strings.rs");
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
    Fixture::new("strings").check(&strings::registry(), &[PLAIN, ShadowFrame::AWAIT_RESULT]);
}

#[test]
fn call_benchmark() {
    let fixture = Fixture::new("bench_calls");
    fixture.check(
        &bench_calls::registry(),
        &[PLAIN, ShadowFrame::AWAIT_RESULT, ShadowFrame::RESULT_READY],
    );
    assert!(never_leaves(&fixture, &bench_calls::registry()));
}

#[test]
fn framework_benchmark() {
    let fixture = Fixture::new("bench_framework_patterns");
    fixture.check(
        &bench_framework_patterns::registry(),
        &[PLAIN, ShadowFrame::AWAIT_RESULT],
    );
    assert!(never_leaves(
        &fixture,
        &bench_framework_patterns::registry()
    ));
}

#[test]
fn val8_matches_the_generated_code_abi() {
    use phera_native_gen::aot2::abi::{Aot2Res, Aot2Val};
    use phera_value::val8::Val;
    assert_eq!(size_of::<Val>(), 8);
    assert!(!std::mem::needs_drop::<Val>());

    for (ours, theirs) in [
        (Val::TAG_SPECIAL, Aot2Val::TAG_SPECIAL),
        (Val::TAG_INT48, Aot2Val::TAG_INT48),
        (Val::TAG_INTERNED, Aot2Val::TAG_INTERNED),
        (Val::TAG_SMALLSTR, Aot2Val::TAG_SMALLSTR),
        (Val::RC_BASE, Aot2Val::RC_BASE),
        (Val::TAG_OBJECT, Aot2Val::TAG_OBJECT),
        (Val::TAG_ARRAY, Aot2Val::TAG_ARRAY),
        (Val::TAG_STRING, Aot2Val::TAG_STRING),
        (Val::TAG_OTHER, Aot2Val::TAG_OTHER),
        (Val::TAG_WIDE_INT, Aot2Val::TAG_OTHER),
        (Val::OBJ_HAS_DTOR, Aot2Val::OBJ_HAS_DTOR),
        (Val::UNDEF.0, Aot2Val::UNDEF.0),
        (Val::NULL.0, Aot2Val::NULL.0),
        (Val::FALSE.0, Aot2Val::FALSE.0),
        (Val::TRUE.0, Aot2Val::TRUE.0),
        (Val::EMPTY_ARR.0, Aot2Val::EMPTY_ARR.0),
        (Val::DECLINED.0, Aot2Res::DECLINED.val().0),
        (Val::object(9, true).0, Aot2Val::object(9, true).0),
        (Val::object(9, false).0, Aot2Val::object(9, false).0),
    ] {
        assert_eq!(ours, theirs);
    }
    for value in [0, 1, -1, 1 << 46, 1 << 47, -(1 << 47), i64::MIN, i64::MAX] {
        assert_eq!(
            Val::int48(value).map(|val| val.0),
            Aot2Val::int48(value).map(|val| val.0)
        );
    }
    for bits in [0, 1 << 63, 0x7FF8 << 48, 0xFFF8 << 48, 0xFFF9 << 48, !0] {
        let value = f64::from_bits(bits);
        assert_eq!(Val::float(value).0, Aot2Val::float(value).0);
    }

    // The predicates agree on every tag, and on bit 47 and the sub-tags.
    for tag in 0xFFF0..=0xFFFF_u64 {
        for payload in [
            0,
            1,
            2,
            3,
            4,
            5,
            1 << 40,
            1 << 46,
            1 << 47,
            6 << 45,
            7 << 45,
            (1 << 48) - 1,
        ] {
            let bits = tag << 48 | payload;
            let (ours, theirs) = (Val(bits), Aot2Val(bits));
            assert_eq!(ours.is_rc(), theirs.is_rc());
            assert_eq!(ours.is_undef(), theirs.is_undef());
            assert_eq!(ours.is_unset(), theirs.is_unset());
            assert_eq!(ours.is_null(), theirs.is_null());
            assert_eq!(ours.is_bool(), theirs.is_bool());
            assert_eq!(ours.is_true(), theirs.is_true());
            assert_eq!(ours.is_int48(), theirs.is_int48());
            assert_eq!(ours.is_float(), theirs.is_float());
            assert_eq!(ours.is_string(), theirs.is_string());
            assert_eq!(ours.is_array(), theirs.is_array());
            assert_eq!(ours.is_object(), theirs.is_object());
            assert_eq!(ours.small_int(), theirs.small_int());
            assert_eq!(ours.handle(), theirs.handle());
            assert_eq!(ours.or_null().0, theirs.or_null().0);
        }
    }
}
