# Phera Agent Guidelines

## Non-Negotiable Rules

1. **Keep Rust safe outside the two audited boundaries.** Every crate except `crates/jit/` and `crates/value-repr/` must use `#![forbid(unsafe_code)]` and contain no `unsafe` tokens, even behind `#[cfg(...)]`. `crates/jit/` may use isolated blocks for finalized native calls, executable memory release or proven runtime helper pointer access. `crates/value-repr/` may use isolated blocks only for the typed storage and ownership operations documented in its `SAFETY.md`. Both crates must deny or forbid `unsafe_op_in_unsafe_fn`. Document each block immediately above it with `// SAFETY:` and the invariants that make it sound. Run `python3 .github/scripts/check-unsafe.py`, `cargo fmt --check` and `cargo clippy -- -D warnings`.
2. **Match PHP 8.5's observable behavior.** Use real PHP 8.5 (`PHERA_PHP`) as the oracle. Preserve the oracle tests and `.phpt` coverage. Phera can use a different implementation, representation or execution order wherever PHP code cannot tell the difference. Check output, warnings, exceptions, backtraces, reference identity, copy-on-write, callback reentry and destructor order. A fallback must resume at the correct instruction without repeating effects.
3. **Prevent regressions across workloads.** Only implement general optimizations. Never special-case benchmark applications, inputs or routes. Measure CLI workloads, `Zend/bench.php` and HTTP routes including `/plaintext`, `/json`, `/db` and `/fortunes`. Use `perf stat` where relevant. Keep cold branches and unnecessary code out of the Tier-1 loops in `Machine::run` and `fast_calls.rs`.

## Data-Oriented Design Principles

Apply these rules to hot VM, compiler, bytecode, array and server code. Identify which fields the hot operation actually reads, writes, copies and drops. Measure the complete cost, including side tables and conversions at call boundaries.

- **Use flat storage and dense IDs.** Replace hash lookups and pointer chains with contiguous arrays or slices indexed by compact integers such as `u16` or `u32` when the domain is dense. Pack frequently read flags into spare upper bits. Document the range and check that indices and sentinels still fit.
- **Organize fields by access pattern.** When a loop reads only a few fields, use a structure of arrays to separate those fields from cold data. For example, a tag scan can use a compact tag column without touching payloads.
- **Remove redundant work at its source.** Do not add a cache to compensate for an expensive layout, lookup or ownership transfer. Redesign the operation and remove existing caches made redundant by that change. Verify correctness and performance after removal.
- **Borrow or move values across calls.** Read existing storage directly when possible. Transfer a consumed value once. Materialize a PHP value or frame only when the operation or observable behavior requires it.
- **Keep short lists inline.** Prefer fixed stack arrays for bounded temporary lists and inline-capacity buffers such as `SmallVec` when larger inputs must still work. Size them from measured workloads.
- **Pack dense flags into bitsets.** Use `u64` or arrays of words for membership tests. Never use `Vec<bool>` or `[bool; N]` for dense flag sets.
