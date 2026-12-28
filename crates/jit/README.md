# Phera runtime JIT

The CLI enables the VM's `runtime-jit` feature on x86-64 and AArch64 with
64-bit pointers. It works for scripts and each worker of `phera serve`.
`PHERA_JIT=0` disables native execution. `PHERA_JIT_TRACE=1` writes
compilation times, exits and rejected hot positions to stderr.

The VM tries the JIT at the existing cold tier transition. A candidate
needs 16 entries at IP zero or two visits to a resumed IP. A visit can be
a whole Tier 2 work slice. Counter-only loops stay in Tier 2, which fuses
increments. A resumed region that exits before 64 work units with budget
remaining defers the next 253 attempts so Tier 2 can run uninterrupted.
The JIT lowers up to 64 consecutive instructions
with 32 registers and eight invariant scalar inputs. Each taken backward
branch spends one unit of the VM's cooperative budget. Direct calls reserve
one unit per omitted frame and decline if the VM would need to yield there.
The first unsupported instruction, including the final PHP return, stays
with the VM. PHP instruction counting bypasses native execution.

## Safety argument

The trusted components are Rust, Cranelift's host ISA backend, module linker
and system memory provider, and the platform C ABI. PHP code supplies only
bytecode operands and PHP data. It cannot supply an address, symbol name,
calling convention or IR opcode. The following invariants apply to the
three documented blocks in `src/native.rs`.

1. **Entry and lifetime.** Each `Owner` exclusively owns one `JITModule`.
   Every definition and relocation completes before the owner can become a
   callable `Native`. The only public execution API accepts safe borrows.
   Only `invoke` obtains the finalized, aligned function address, on the
   executing thread, and calls it synchronously while borrowing the owner.
   The host calling convention passes two pointers and a 64-bit budget as
   three 64-bit words and returns one 64-bit word. The internal Tail ABI
   never crosses the Rust boundary. Local callees live in the same module.
2. **Memory.** The only IR loads and stores use the original exclusive
   pointer to a fully initialized C-layout window of two arrays of u64.
   Each offset comes from `slot`, which bounds the index to 0 through 39
   before computing a constant byte offset. No register supplies an address.
   All bit patterns are valid. The scalar copy is disjoint from the VM slots.
   The helper argument points to an aligned local shared slice descriptor
   kept live by the call. The helper borrows it only for that call and checks
   both the register and array index. It cannot write to PHP memory. Neither
   pointer is retained. The VM commits only to prechecked non-heap slots.
3. **Control flow.** Branches name generated blocks or return a checked PHP
   IP. Every cycle contains a budget check. Arithmetic overflow and exceptional
   divisors branch before assignment. A failed operation leaves its own
   arguments intact. Earlier writes reach the VM once through the common SSA
   exit. Direct call chains contain at most four verified pure frames. Each
   forwarding body ends in `return_call`. Overflow returns a failure flag
   before consuming any PHP argument, so the VM can rebuild the actual call
   and its diagnostics. The one C helper catches panics and returns a guard
   miss. No Rust unwind crosses a machine-code frame.
4. **Reclamation.** There is no exported entry address. The thread-local
   cache is exclusively borrowed for the synchronous invocation. Reentry
   declines. Eviction or thread teardown requires the invocation to have
   ended. The owner's drop takes its module exactly once and frees executable
   memory, including on partial compilation failure. No pointer remains
   callable. Per thread the cache holds at most 64 modules and 512 KiB of
   emitted instructions, plus page rounding, linker metadata and one
   in-progress compilation. `live_code` counts modules and emitted bytes.
5. **Isolation.** Cache entries pin immutable bytecode by cloning its
   copy-on-write handle. A counter collision can affect heat only. Dispatch
   checks both allocation identity and IP. Entries retain no PHP values,
   frames, pending calls, class pointers, property sites, or request data.
   Constants, properties, string and array lengths, and direct callee
   eligibility are loaded or validated anew on every invocation. Only scalar
   tag hints guide specialization and each use is guarded. Workers own
   independent caches outside request snapshots.

## Checks

Run `cargo test -p phera-jit` for arithmetic, exits, Tail calls, array
reads and 512 compilations with repeated eviction and worker teardown. On
Linux the lifecycle test also measures anonymous executable mappings and
RSS. Run `cargo test -p phera-cli --test jit --test serve jit` with
`PHERA_PHP` pointing to PHP 8.5 for CLI differential and snapshot tests.
These tests check the argument above empirically. They cannot prove the
correctness of the native code generator or operating system.
