# Selective native bodies

Use a representative full profile. Coverage trimming sorts by calls and can discard a loop that does most of the work in a few entries.

```sh
phera run --record-hot hot.json app.php
jq '. + {text_budget: 49152, max_functions: 10}' hot.json > selective.json
phera build --hot selective.json app.php
```

The same JSON works with a profile from `phera serve --record-hot`. Stop the worker cleanly to flush its profile. Existing filters without `text_budget` retain their selection behavior.

* `calls` counts entries. `dynamic_ops` counts bytecode fetches in the offline profiling loop. A call completed by a fast path can have zero fetches. Neither count measures CPU instructions.
* `text_budget` enables resumable canonical bodies. Selection ranks eligible functions by fetches per estimated byte, breaking ties by source hash and ordinal. It skips functions that do not fit. `max_functions` is an optional additional cap.
* The initial estimate uses 512 bytes per function plus 80 per bytecode instruction. Supply a positive `text_bytes` on an entry to use a previous link's measurement instead. Match the ordinal and source hash in the generated registry to the corresponding symbol. Recalibrate when changing target, LTO or PGO settings.
* During a linked build, Phera runs `nm -S -C --defined-only` before installing the executable. It rejects missing symbols and generated body text over budget. This requires an unstripped executable and an nm implementation that demangles Rust. Folded bodies count once. The limit covers generated functions including guarded instantiations. Shared VM helpers, dispatch tables and alignment are outside this limit. Measure those separately when comparing builds.
* `--emit-rust-only` performs selection without linking or checking actual sizes. Use `--native-bodies auto` or `all` for a budgeted build.

An unguarded arithmetic chain may keep a checked integer or declared float in a Rust local until the last overwrite of the same temporary. Input guards still apply after PHP reassignments. Guard failure or integer overflow returns to the first operation before any write. The guarded executor retains intermediate release points. Strict string equality borrows the operands after materializing the literal so that either branch can resume with the original register contents.

## Stack arguments and results

Budgeted bodies snapshot the request's fully bound builtin groups when entered or resumed. These bits represent sticky global bindings. An unresolved group still consults the original guard at the first executed site, so a declaration in an intervening PHP call can affect unseen sites.

For a contiguous sequence of up to four argument producers, the generator emits a static operand list. A shared helper reads the inputs once and runs the linked lean handler on a stack array of values. Pure handlers use the existing optional-slot adapter on the stack. A final reference operand can reuse an existing local cell. Missing bindings, coercions, occupied scratch slots and first-time reference creation leave at the first producer before any side effects. An already invoked handler transfers diagnostics and owned arguments to the VM's replay path. It never retries the call.

The generated result stays in a Rust variable until its store. A forward jump to a matching consuming assignment can write the local directly. The original assignment remains a resume target for the namespaced arm and diagnostic replay. Other PHP locals remain in the canonical frame, including across nested PHP calls. The body budget excludes the shared helper, so include its symbol in CPU and size comparisons.

## Differential check

The fixture leaves the variadic callback bridge in the VM between two selected functions. Use PHP 8.5 with mbstring and the same error settings as Phera. Run from the repository root with the built CLI on PATH.

```sh
dir=$(mktemp -d)
cp crates/native-gen/tests/fixtures/selective.php "$dir/main.php"
cd "$dir"
"$PHERA_PHP" main.php > expected
phera run --record-hot raw.json main.php > interpreted
jq '. + {text_budget: 49152} | .functions |= map(select(.name != "bridge"))' raw.json > hot.json
phera build --target cli --entry main.php --hot hot.json -o app .
./app main.php > actual
diff -u expected interpreted
diff -u expected actual
```
