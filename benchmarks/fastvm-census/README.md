# Stage 13C FastVm census

This is an offline experiment for 2070ee26. The patch is deliberately outside
the VM. It prints every instruction and changes timing substantially. Use a
disposable source archive, a local test fixture and one worker. Traces contain
function names and bytecode. Never use the probe for timing or production.

## Capture

Run from the root of a clean checkout. Set PHERA_PHP to the PHP 8.5 oracle
wrapper and APP to the Laravel fixture directory containing public. On Hades
the fixture is under ~/.phera-review/hades-main-unified/chirper/apps/laravel-php.
The capture checks the response length and digest and compares three bounded
CLI workloads against PHP. It needs port 18379 free.

```bash
set -eu
D=$HOME/.phera-review/hades-stage13c
P=$PWD/benchmarks/fastvm-census
L=$HOME/.phera-review/hades-build.lock
export CARGO_BUILD_JOBS=2 TMPDIR=$D/tmp CARGO_TARGET_DIR=$D/target
mkdir -p "$TMPDIR"
src=$(mktemp -d "$TMPDIR/src.XXXXXX")
git archive 2070ee26 | tar -x -C "$src"
(cd "$src" && git apply "$P/probe.patch" &&
    flock "$L" env CARGO_PROFILE_DEV_DEBUG=0 cargo build -p phera-cli)
taskset -c 3 python3 "$P/capture.py" "$D/target/debug/phera" "$APP" "$PHERA_PHP" "$D"
cd "$D"
for sample in chirper framework-patterns calls closures; do
    python3 "$P/census.py" "$sample" >"$sample.txt"
done
```

The measured interval starts after warmup and a further priming request. Keep
the startup log for metadata. The probe keys functions by worker-local index
and assumes one stable code table. It records Tier 1 fetches and FastOp
dispatches separately. A fused FastOp is not a bytecode count. The forced
lowering probe bypasses the candidate check without installing its result.
Missing bytecode entries include both fused-away positions and positions
pruned because they reach deopt. The unsupported list is a separate linear
scan with the production span matcher, including unexecuted fallback paths.

## Replay

The first rows for each model apply a length threshold to individual runs
with hindsight. Columns give the floor, entries, fetches, coverage, mean
length, mean read-before-write count and mean distinct dirty count. Rows
beginning with site instead require every observed visit at a given function
and IP to meet the floor. They give model, floor, site count, entries, fetches,
coverage in percent, direct calls, total inputs and total dirty slots. This is
a sensitivity analysis, not a trained policy or an execution proof.
Rows marked early vary the permitted percentage of visits shorter than 16
fetches, then report entries, fetches, coverage and short visits. The
site-10pct rows and early masks use the 10% policy.

* Core admits scalar, string, local and branch operations. Reads adds guards,
  paths, property and index reads, tests and defaults.
* Lean adds observed quiet direct lean calls. Native assumes every direct
  native can stay resident. Reference also assumes MakeReference succeeds.
* Frame restricts lean entry to frame boundaries or IP zero. Linked also
  allows call continuations. The -ref variants admit MakeReference too.
  All models split on observed push, pop, handler transfer and FastVm entry.
  They assume type and binding guards hit, even for paths requiring magic or
  warning handling. They do not model nested execution in a packed caller.

The masks use the lowerer's read visitor and decoded writes. Include consumed
arguments, clears and taken sources because the original window may still
own a value. This conservative dirty set does not prove which temporary drops
can be elided. The site replay also includes argument and result masks for
native bridges. It groups visits by site and does not model branch history,
destructors, COW, reference cells or helper bodies.

## Price transfers

The standalone Rust program uses the real Value layout with alternating
integer and string slots. Strings keep their owners in the original window.
It replays only the mask walk and tag conversion for this trace's low 64
registers. This intentionally optimistic approximation cannot predict a
production speedup. Run from the repository root with D, P, L and environment
as above.

```bash
cat >"$D/Cargo.toml" <<TOML
[package]
name = "transfer"
version = "0.1.0"
edition = "2024"
[dependencies]
phera-value = { path = "$PWD/crates/value" }
[[bin]]
name = "transfer"
path = "$P/transfer.rs"
TOML
flock "$L" cargo build --release --manifest-path "$D/Cargo.toml"
for m in "$D"/early-linked-16.masks "$D"/site-linked-{8,12,16,32}.masks "$D"/site-linked-ref-{16,32}.masks; do
    flock "$L" taskset -c 0 perf stat -x, -r 3 \
        -e cycles:u,instructions:u,L1-icache-load-misses:u \
        -o "$m.perf" "$D/target/release/transfer" "$m"
done
```

Divide counts by 1,000 for one trace. Run stress.php with the uninstrumented
CLI and the oracle. For snapshot isolation serve it as index.php on a single
worker and compare repeated responses with that same oracle output.
