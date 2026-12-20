//! The speed and the size of the word VM, in a release build:
//!
//! ```text
//! cargo test --release -p phera-runtime --test word_vm_parity -- \\
//!     --ignored --nocapture --test-threads=1
//! ```

use std::process::Command;
use std::time::{Duration, Instant};

use phera_runtime::Runtime;

/// The benchmarks that the word VM supports all of.
pub const BENCHMARKS: [&str; 17] = [
    "bench-arithmetic",
    "bench-array",
    "bench-calls",
    "bench-closures",
    "bench-exceptions",
    "bench-fib",
    "bench-framework-patterns",
    "bench-function-array",
    "bench-function-loop",
    "bench-function-objects",
    "bench-hierarchy",
    "bench-methods",
    "bench-object-sort",
    "bench-objects",
    "bench-properties",
    "bench-typed-objects",
    "bench-value-allocations",
];

/// Most machine code the interpreter loop may have, in bytes.
const LOOP_LIMIT: u64 = 28 * 1024;

/// The shortest of seven runs. What `prepare` does is not timed.
fn shortest<T>(prepare: impl Fn() -> T, run: impl Fn(T)) -> Duration {
    let runs = (0..7).map(|_| {
        let prepared = prepare();
        let start = Instant::now();
        run(prepared);
        start.elapsed()
    });
    runs.min().expect("seven runs")
}

/// Times whole runs in this process: reading, compiling and running a file.
#[test]
#[ignore = "timings, for a release build on a quiet machine"]
fn speed_against_the_general_vm() {
    let host = super::RuntimeHost::default();
    println!("| benchmark | general VM | word VM | speedup |");
    println!("|---|---:|---:|---:|");
    for name in BENCHMARKS {
        let script = super::repository().join(format!("benchmarks/{name}.php"));
        let general = shortest(Runtime::new, |runtime| {
            runtime.run_file_blocking(&script, &[], None).expect("run");
        });
        let word = shortest(
            || (),
            |()| {
                host.run(&super::compile(&script))
                    .expect("the word VM supports it");
            },
        );
        let [general, word] = [general, word].map(|time| time.as_secs_f64() * 1e3);
        println!(
            "| {name} | {general:.1} ms | {word:.1} ms | {:.2}x |",
            general / word
        );
    }
}

fn tool(name: &str, arguments: &[&str]) -> String {
    let output = Command::new(name).args(arguments).output().expect(name);
    assert!(
        output.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("text")
}

/// The loop fits the instruction cache and never drops a Rust value itself.
#[test]
#[ignore = "needs a release build, nm and objdump"]
fn the_loop_is_small_and_drops_nothing() {
    let binary = std::env::current_exe().expect("this test");
    let binary = binary.to_str().expect("a readable path");
    let symbols = tool("nm", &["-n", binary]);
    let mut symbols = symbols.lines().filter_map(|line| {
        let mut fields = line.split_whitespace();
        let address = u64::from_str_radix(fields.next()?, 16).ok()?;
        Some((address, fields.nth(1)?))
    });
    let is_loop =
        |name: &str| name.contains("word_vm") && name.contains("WordVm") && name.contains("3run");
    let (start, name) = symbols
        .find(|(_, name)| is_loop(name))
        .expect("WordVm::run");
    let (end, _) = symbols
        .find(|(address, _)| *address > start)
        .expect("what follows it");
    let code = tool(
        "objdump",
        &[&format!("--disassemble-symbols={name}"), binary],
    );
    let drops = code
        .lines()
        .filter(|line| line.contains("drop_in_place"))
        .count();
    println!(
        "WordVm::run: {} bytes, {drops} calls of drop_in_place",
        end - start
    );
    assert!(end - start <= LOOP_LIMIT);
    assert_eq!(drops, 0);
}
