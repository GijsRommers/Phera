# Post-link optimization stays opt-in

- Date: 2026-12-16
- Area: Speed and method
- Decided by: Measurement

## Decision

Keep the existing release and PGO builds as defaults. On Linux x86-64, an
application trainer can also produce a separate executable optimized by LLVM
BOLT. The trainer receives the absolute path to the executable, runs the
workload, checks its output and stops its workers before returning. It runs
three times when building from scratch, once for PGO, once for branch sampling
and once to validate the rewritten executable. Use a disposable workload that
can be repeated. Reserve other inputs for benchmarking.

The host needs hardware branch recording, permission to use perf, readelf,
Python 3, perf2bolt and llvm-bolt. Use matching BOLT tools. The measured
pair used LLVM 23.1.7.

```sh
.github/scripts/build-pgo.sh --borrowed-string-calls \
    --train-with ./train-app --bolt-output ./target/phera-bolt
```

For a generated AOT application, use the application's usual build arguments
with `--emit-rust-only --native-out "$crate"`. The example assumes a generated
crate named `phera-app` and an existing PGO profile for that application.
Run from the Phera workspace. Use absolute paths for the crate and profile.

```sh
export CARGO_TARGET_DIR="$crate/target"
RUSTFLAGS="-Cprofile-use=$profile -Cllvm-args=-split-machine-functions=false -Cllvm-args=-align-all-functions=4" \
    cargo rustc --release --manifest-path "$crate/Cargo.toml" -- -C link-arg=-Wl,--emit-relocs
python3 tools/bolt.py "$crate/target/release/phera-app" \
    --train-with ./train-app --output "$crate/phera-app-bolt"
```

## Why

Branch records show which basic blocks and functions run together. BOLT
reorders both, then separates less frequent blocks. It needs the final
executable's relocation records to move functions. Splitting the same functions
in LLVM before linking caused incomplete profiles in earlier experiments.
Cargo appends environment rustflags after the arguments to `cargo rustc`.
Set the splitting option in the environment so that the workspace's normal
layout flags cannot override it.

The tool writes the candidate in a temporary directory on the destination
filesystem. It publishes the new file only after the trainer exits successfully
against the rewritten executable. The trainer is responsible for exercising
the behavior the application needs, including paths outside the hot workload.

## Measurements

On Hades, one Laravel 13.42.0 worker served the same SQLite-backed route
through nginx in five rotating rounds. Median throughput on
`/api/v1/chirps` rose from 63.10 to 64.53 requests per second for the VM
and from 66.48 to 68.47 for the native application. FrankenPHP Octane served
133.72. The BOLT training workload exercised a different page of the listing,
individual resources, a missing resource and the health check. The VM also
trained on CLI scripts and HTTP controls.

The measured binaries used existing PGO profiles, direct registers and
borrowed string calls. The comparison includes the link flag changes and
the updated AOT image revision. The VM's L1 instruction cache misses per
request fell from 5.16 to 4.68 million. AOT went from 5.14 to 4.83 million.
Retired instructions fell by less than 0.3% in either case.

A separate instruction profile of the optimized AOT build placed 82.7% of
37,990 samples in VM symbols and 1.0% in generated application symbols.
Inlined code counts toward its containing function. These figures measure
where instructions ran and cannot tell us how many PHP opcodes were compiled.

The saved LLVM profiles had one control-flow mismatch for the VM and 23 for
AOT. BOLT warned about sample volume, SQLite split functions and assembly
metadata in ring. Rebuild the profiles and exercise the application's full
workload before deployment.

The VM's four HTTP controls gained 3.4% to 8.0% over four rounds.
Across seven CLI rounds, closures took 1.6% longer, methods 0.7% longer
and Zend/bench.php 0.6% longer. The tradeoffs depend on the workload.

## How it is tested

Check the trainer's exit status and compare application responses to PHP 8.5.
For the measured pair, the VM passed 7,063 PHPT cases with no failures,
17 skips and seven expected failures. Both builds matched PHP on 224
concurrent requests each. All 50 response samples taken around the
Laravel trials matched the PHP response. Recheck throughput, cycles,
instructions, branch misses and instruction cache misses on the deployment
host before choosing a binary.
