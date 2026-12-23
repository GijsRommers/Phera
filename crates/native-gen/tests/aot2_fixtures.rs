//! What the AOT 2.0 generator makes: that the committed fixtures are up to
//! date, and how many bytes of machine code they become.
//!
//! When the generator or the bytecode changes, regenerate the fixtures with
//! `PHERA_BLESS=1 cargo test -p phera-native-gen --test aot2_fixtures` and
//! review the diff. `aot2_codegen` then runs them.

#[allow(dead_code)] // `aot2_codegen` uses the rest.
#[path = "aot2/fixture.rs"]
mod fixture;
#[allow(dead_code)] // `aot2_codegen` uses the rest.
#[path = "aot2/program.rs"]
mod program;
#[path = "aot2/size.rs"]
mod size;

use phera_native_gen::aot2::{budget, verify};

use fixture::{BENCHMARKS, Fixture, SCRIPTS};

#[test]
fn committed_code_is_current() {
    for name in SCRIPTS.into_iter().chain(BENCHMARKS) {
        let fixture = Fixture::new(name);
        let module = fixture.program.generate(|_| {});
        let path = fixture.path();
        if std::env::var_os("PHERA_BLESS").is_some() {
            std::fs::write(&path, &module.source).expect("write fixture");
        }
        let committed = std::fs::read_to_string(&path).expect("read generated fixture");
        assert!(
            committed == module.source,
            "{} is stale: run this test with PHERA_BLESS=1",
            path.display()
        );
    }
}

/// Prints the table the pull request and the decision record quote:
/// `cargo test -p phera-native-gen --test aot2_fixtures sizes -- --nocapture`.
#[test]
fn sizes_of_real_bodies_fit_the_joint_budget() {
    for name in BENCHMARKS {
        let fixture = Fixture::new(name);
        let generate = |measured: &[verify::Symbol], budget| {
            fixture.program.generate(|config| {
                config.abi_path = "host".to_owned();
                config.measured = measured.to_vec();
                config.budget = budget;
            })
        };
        let module = generate(&[], budget::DEFAULT_BUDGET);
        let measured = size::measure(&module);
        let sizes = verify::body_sizes(&measured.symbols);
        println!("{name}");
        for body in &module.bodies {
            let bytes = sizes[&(body.function.unit.0, body.function.function)];
            println!("{:30} {:4} words {bytes:5} B", body.name, body.words);
        }
        // The helpers linked here are stand-ins that do nothing, so for those
        // the estimates of the budget's table count.
        let bodies: u32 = sizes.values().sum();
        let helpers = module.selection.helper_bytes;
        println!(
            "{} bodies {bodies} B, helpers {helpers} B (estimated), {} drop_in_place calls\n",
            module.bodies.len(),
            measured.drop_calls
        );
        assert_eq!(measured.drop_calls, 0);
        assert!(bodies + helpers <= budget::DEFAULT_BUDGET);

        // The next build knows these sizes. With a third of the room it has
        // to leave functions out, and what it keeps really fits.
        let tight = (module.selection.total() / 3).max(4096);
        let smaller = generate(&measured.symbols, tight);
        assert!(!smaller.bodies.is_empty());
        assert!(smaller.bodies.len() < module.bodies.len());
        assert!(smaller.selection.total() <= tight);
        let bodies = smaller.bodies.iter().map(|body| body.bytes);
        let charged: u32 = bodies
            .chain(smaller.loops.iter().map(|body| body.bytes))
            .sum();
        assert_eq!(charged, smaller.selection.body_bytes);
        assert_eq!(size::measure(&smaller).drop_calls, 0);
    }
}

#[test]
fn scalar_casts_in_leaves_and_borrowed_abs_stay_unboxed() {
    let program = program::Program::new(
        r#"<?php
        function score(bool $ok): int { return (int) $ok; }
        function magnitude(int $n): int|float { return abs($n); }
        function cost(bool $ok, int $n): int { return score($ok) + $n; }
        echo cost(true, 4), magnitude(-42);
        "#,
    );
    let module = program.generate(|_| {});
    assert!(module.source.contains("score` inside its callers"));
    assert!(module.source.contains("i64::from("));
    assert!(module.source.contains(".checked_abs()"));
    assert!(!module.source.contains("rt.call_frameless_1("));
}

/// The labels a generated function jumps to that it never opens.
fn undeclared_labels(source: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for function in source.split("\npub fn ").skip(1) {
        let name = function.split('<').next().unwrap_or_default();
        let declared = |label: &str| {
            [": {", ": loop {"]
                .iter()
                .any(|opens| function.contains(&format!("'{label}{opens}")))
        };
        for jump in ["break '", "continue '"] {
            for rest in function.split(jump).skip(1) {
                let label: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect();
                if !declared(&label) {
                    missing.push(format!("{name}: '{label}"));
                }
            }
        }
    }
    missing.sort();
    missing.dedup();
    missing
}

#[test]
fn every_jump_goes_to_a_label_the_function_opens() {
    let program = program::Program::new(
        r#"<?php
        if (!function_exists('f')) {
            function f() {
                for (;;) {
                    try { foreach ($this->hs as $v) {} } catch (Throwable) {}
                    isset($r);
                    try { foreach ($c as &$v) unset($v); } catch (Throwable) {}
                }
            }
        }
        "#,
    );
    let module = program.generate(|_| {});
    // The loop of `f` writes the code after its first `catch` twice: once
    // for a way it then gives up. Both copies need the label of the block
    // that `isset($r)` and its other way join in.
    assert!(
        module.source.contains("pub fn aot2_u0_f1_l0"),
        "{}",
        module.source
    );
    assert!(module.broken.is_empty(), "{:?}", module.broken);
    let missing = undeclared_labels(&module.source);
    assert!(missing.is_empty(), "{missing:?} in\n{}", module.source);
}
