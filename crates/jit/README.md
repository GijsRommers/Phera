# Phera runtime JIT

The CLI enables the VM's `runtime-jit` feature on x86-64 and AArch64 with
64-bit pointers. It is on for scripts. The workers of `phera serve`
compile only with `PHERA_JIT=1`, because on web pages the attempts cost
more than the compiled code saves
([decision](../../docs/decisions/2026-12-30-the-server-compiles-only-when-asked.md)).
`PHERA_JIT=0` turns off all native code: runtime compilation everywhere, and
the compiled code inside a package, which then runs as if it had been built
with `--no-native`.
`PHERA_JIT_TRACE=1` writes compilation times, exits, evictions and rejected hot positions to stderr. With the
JIT disabled the worker skips runtime candidate selection, and ordinary
Tier 2 transitions bypass the native call boundary.

Only regions that go round a loop by themselves are compiled, at run time and
in a package. Going into native code and out again costs 400 cycles when the
function is warm in the processor's caches and 450 to 900 when it is not. An
instruction in native code saves about 10 cycles, and a region has at most 64,
so a region without a loop cannot earn that back
([decision](../../docs/decisions/2026-12-31-native-code-only-for-loops.md)).
Whether a function starts with such a region is one bit in its facts, set when
it is loaded: calling any other function costs nothing extra. When a loop turns
out to run for fewer than 24 rounds, or a `foreach` for fewer than 32, the
function stays out of native code for the next 8 calls, and twice as many each
time that happens again, up to 1024. For a loop that is already running the
most is 32 chances.

A function whose loop comes later starts in the VM or in Tier 2. The VM looks
for native code each time that the loop has gone round for a while. Tier 2
stops once, after 64 rounds, to offer the loop, and goes on with it when native
code does not take it; then it leaves out the offer for a while in the same way.

The VM tries the JIT at the existing cold tier transition. A candidate
needs 16 entries at IP zero or two visits to a resumed IP, which is the start
of a loop that has run for at least 64 rounds. The same thresholds apply to
functions and methods. The worker
scan can recognize a method call from its general bytecode sequence.
It never authorizes a call. A live site must resolve before compilation.
Runtime entry skips branches with no register writes or effects, isolated
default-argument setup, constructors and statically unsupported inputs
or operations. A by-value array loop can start at entry when its native
body can reach the backedge. Otherwise it keeps its VM loop schedule.
Native code goes through Rust for each element. A `foreach` that Tier 2 can
run therefore stays there when its body is short: one instruction from 64
elements on, and fewer than four, or six with a key, from 256 on. A function excluded from Tier 2 by a handler can
still keep its snapshot in the JIT.
Counter-only loops stay in Tier 2, which fuses
increments.
Array snapshot headers also run at the start of short calls and keep their heat.
The JIT lowers up to 64 consecutive instructions
with 32 registers and eight invariant inputs. Each taken backward
branch spends one unit of the VM's cooperative budget. Direct calls reserve
one unit per omitted frame and decline if the VM would need to yield there.
A loop whose calls no longer fit in the budget for another round spends the
rest and stops at its head, where the next slice enters the region again.
The first unsupported instruction, including the final PHP return, stays
with the VM. PHP instruction counting bypasses native execution.

A region can inline one non-consuming method site on an invariant receiver.
Each invocation checks the current class and scope, lazy state, frame
budget and the resolved method. An arithmetic method can use a
checked integer operation on one local argument. A
zero-argument getter needs the VM’s plain property getter record and a
fresh slot value that satisfies its return type. References, hooks
and missing or uninitialized slots stay in the VM. Ordinary property reads
also check the slot offset chosen at compilation against the live site.
A change of receiver can use a body only if the new site's guards pass.

A method initializer can end a region. Generated code checks the object
tag, available local sends and work budget. It commits earlier writes
before the VM resolves the method and runs the sends in PHP order. A
failed lookup resumes at the initializer. A partial send, frame switch
or yield uses the continuation published by the VM. Runtime compilation
skips these handoffs when fewer than four other operations precede the
call. Packaged entries are already compiled. The build explanation
counts guarded handoffs separately from direct calls.

A loop can instead call a checked integer leaf without a PHP frame.
The guard reads the current method table or the request's resolved
static site, including caller scope and late-bound class. The native
callee takes an integer and the verified operation, with no class,
object or executable pointer in either argument. A computed integer
send can use the same path when its temporary is also the result
register. A failed argument or arithmetic guard leaves the initializer
and every send intact. A zero-argument method combining literal results
can supply a loop invariant after checking each target and the nested
frame limit. Each omitted call spends one work unit.

A loop that calls PHP functions gets a body of its own kind, from
[`loops`](src/loops/mod.rs). The bytecode of the loop and of every function it
calls becomes one native body: at most 256 instructions, 64 calls and four
calls deep. It reads and writes copies of the registers and of up to 32
declared properties. Values are kept by object and slot, so two names for one
object see each other's writes. A check that fails inside a call leaves the
loop as it was before the outermost call, with the calls before it finished,
and the VM makes that call from the start. The compiler knows one kind for each
value (null, boolean, integer, float or an object of the loop). When the kinds
differ at entry the body is compiled again, at most eight times. Every entry
proves which registers hold the same object, which function each call reaches
from its scope, and the slot, type and visibility of each property. The body
keeps the bytecode of its callees alive and holds no class, function number or
address of a request. These loops are only compiled at run time. A package keeps the
regions described above.

`new` in such a loop makes no object. The body keeps the values of its
properties and its id, for at most eight objects at a time with eight
properties each. When the last handle goes, the id is the next one to be given
out, as in PHP. The VM makes the objects that are still alive when the loop
stops, in the same registers and with the same ids. An object that is alive
between two rounds is taken over at entry, if nothing but registers holds it
and it is no more than its declared properties. At exit it is the same object
again, so a `WeakReference` to it still works. In both cases the class must be
an ordinary PHP class without a destructor, hooks or magic methods: `__set`, for
one, runs for a property that was `unset()`. The constructor must be one that
the caller may call. The VM runs the loop when an object made in it is
stored anywhere but in a local variable, compared with `==` or cloned, or when
one of its properties gets a string, an array or another object.

A callee is left to the VM when its call does more than run its instructions:
attributes, references, variadics, static variables, handlers, generators and
functions that look at their arguments. An argument, result or property value
must fit its type as it is, or be an integer for a float, which PHP converts
with and without strict types.

Forward branches can leave at a PHP return or the start of an unsupported
arm. Optional parameters branch on presence, including explicit null.
Quiet tests distinguish missing slots from ordinary reads. Float truth
treats both zero signs as false and defers NaN diagnostics to PHP. String truth uses PHP’s
empty-string and single-zero rules. Comparisons requiring object casts
or array traversal stay with the VM. For functions with exception handlers,
entry regions leave throwing instructions, catch and finally dispatch to
the interpreter at the original bytecode positions.

A namespace guard resolves at entry or reads an existing binding. An
unseen guard inside a region exits to the VM only if execution reaches
it. This preserves first-use binding when code declares a shadowing
function later. Native type tests compare tags. String byte lengths and
plain array counts come from the input window. Two-argument string
predicates use the live pure builtin link and accept only two strings.
The original PHP call handles coercion, diagnostics and callbacks.

An invariant one-dimensional array read can use the same borrowed
integer or string key lookup as the VM. Missing keys, references and
non-array bases decline before entry. The runtime JIT also has a helper
for changing integer keys inside loops.

A load, getter or array read may produce a counted string, array, object
or resource. Rust checks the u32 strong count before retaining through
the shared owner. A maximum count declines before overflow. Each input
owns its own value. The payload holds string truth in bit 0, the
input number in bits 1 through 3 and length above bit 3. A counted
input flows only into its own destination. The source copy for a
by-value loop gets its own staged owner. Other moves require scalars
except for a single move immediately returned by value. Commit transfers surviving owners and
drops the rest. No existing heap owner can be overwritten by this step.

At a counted append loop, the native region guards the array and integer
tags, computes the next range of counters and charges only taken backedges.
The bound may be a literal or an unchanged register. When the loop adds,
subtracts or multiplies by a constant before appending, native code checks
both endpoints for integer overflow and preserves the final temporary.
The VM requires a
unique array and room below the saturated append key for the entire range.
It uses the ordinary PHP array push for each integer before publishing
the counter and pre- or post-increment result. A failed check leaves the
first append live. Budget exhaustion resumes at the next append.

By-value `foreach` checks the array tag before entering the VM's
snapshot setup. Empty arrays skip the loop. Rust reads packed or
associative entries from the snapshot in iteration order, skipping holes.
The native header distinguishes exhaustion from a null element, binds
the value and optional key, then runs the supported scalar body. A
plain backedge spends a work unit and reuses the register window.
A reference element exits before advancing. A guard miss after binding
resumes in the body with the next cursor. Writes to the iterated array,
object iteration and by-reference loops stay with the VM.

A write to a declared property of the current receiver ends the region.
The VM first commits the preceding registers, then validates the writable
site, class, scope, lazy state and type. A miss resumes at the assignment.
A successful replacement drops the previous owner and returns to VM
dispatch before another instruction can run.

A taken `new` edge can allocate a user class with a literal property
template or call the VM's verified promoted constructor helper. The
class must already be linked. Magic methods, hooks, internal layouts,
argument conversion and general constructors keep their PHP paths.
The trace prints `native new` only after a successful allocation.

A complete forwarding call can combine two to four integer arguments
with checked addition, subtraction and multiplication in left-to-right
order. The live body supplies two bits per operation. Actual sends or
contiguous argument moves determine the operands. Overflow, a type miss
or a frame limit leaves the whole call to PHP, including argument setup.
A leaf that returns a string, array or object parameter by value can
project it from the caller, including a direct send of `$this`. Even
unused arguments must satisfy their declared types without coercion.

One bit per instruction marks the general send and call sequence. A
branch into that sequence rejects the region. The native call consumes
one work unit. A type miss, overflow or insufficient work resumes at
the original method instruction with all preceding writes committed.

## Direct native packages on Linux

Run `phera build --cranelift --target cli index.php -o app` or
`phera build --cranelift --target web -o app .` on x86-64 or AArch64.
The default build writes a PHB image. Both paths use the same
project discovery, PHP compiler, strictness settings and PHB format.
Project roots, application files and runtime library dependencies have
the same requirements as other PHB builds.

`--explain` prints each entry or loop header, the bytecode position and
reason for declining it, or the offset, size, direct calls and guarded
slots chosen for it. It also lists the ten most frequent reasons for
rejecting entries, ordered by count and then by name. A function with
several loop headers can contribute several reasons. A compiled function
has at least one native region.
The VM owns the rest, including every PHP return. `--aot-order hot.json`
orders groups by descending calls from `--record-hot`. Ties use image
order. Record a profile with `phera run --record-hot hot.json index.php`.
Ordering never drops a cold region. There is no global text budget.
`PHERA_AOT_TRACE=1 ./app` writes each exit from the package's own code to
stderr.

Packaged constructors and closures may start in native code at IP zero, when
that leads into a loop.
The VM retains the frame, bound receiver, captures and return convention.
A closure cannot specialize a receiver or a scope-sensitive lookup. A
reference in the scalar window declines entry. A package can also guard
local sends at a named call or an empty destination at an array literal.
The VM resolves the call or builds the array at that instruction. These
terminal handoffs appear separately in `--explain` and can overlap the
constructor and closure counts.

The analyzer propagates return types along direct edges until the worklist
is empty. An unknown cycle cannot bootstrap its own proof. Only a sealed
hierarchy can plan an exact class layout or method. A call to one public
instance method with one local argument can use the same checked integer
leaf as a direct free function. It also checks the live method record,
scope and pinned callee body. When there is no unique static target,
a local argument can still use a guarded arithmetic body. The live site
must prove a checked integer add, subtract or multiply on each entry.
The operation and its immediate are invariant across that activation.
Only overflow of the selected operation causes an exit. A slot prediction
must agree with the live
readable property site, even on a final class with a readonly property.
These checks preserve lazy initialization, visibility, warnings and PHP
return coercions. Arrays requiring the JIT's external helper stay in the
VM. No application or framework name participates in selection.

Strict builds project fixed reads and sealed forwarding targets from
each analyzed world before assembly. A complete forward to one checked
integer add, subtract or multiply can inline its callee. The actual
send registers determine argument order and duplication. Other sends
use ordinary VM argument handling. Cross-file forwards resolve the live
declaration on every entry, including calls made before the first include.
The original PHP return remains in the VM.

Both strict and hybrid builds also use open-world predictions. Class
layouts suggest a slot number. Native storage types and PHPDoc can
select a floating-point tag test. The live property cache must still
match the current class, scope, readability and slot. The generated
arithmetic checks the actual tags and exits on a mismatch. A stale
annotation can cost a fast path but cannot change a PHP value.

A predicted method can inline only a complete, pure integer forward.
The live receiver and scope must match the dispatch record and its
target must own the exact pinned bytecode. The expression uses no
receiver state. The binder can omit a repeated parameter mask scan
when every operand comes from an integer parameter and the callee has
a fixed, by-value integer signature. Overflow resumes at the call.
No analyzer or PHPDoc lookup runs during a request.

Strict packages leave a single literal load after class declarations in
the VM. The build still emits and validates these entries, so the build
summary counts them. Set `PHERA_AOT_DECLARATIONS=1` to enable them in
the same executable for comparison. Hybrid dispatch is unchanged.

### Packaging and publication

A relocatable object linked with a runtime archive would require shipping
a compatible archive and linker for each target, resolving runtime symbols
and repeating a platform link on each build. Copying the already linked
runtime needs one sequential write and keeps all relocations local to
small groups. Cranelift verifies each function. Its ISA text builder binds
the group's entry and Tail callees, resolving every local reference before
any bytes are written. Unexpected external relocations fail the build.
A temporary file in the output directory is installed with an atomic rename.

The file contains the runtime, PHB, 40-byte version 2 rows (unit, ordinal,
bytecode IP, text offset, target unit and ordinal as little-endian u32,
then eight little-endian u16 slot predictions), aligned code groups and a 56-byte
footer. The footer records magic, version, architecture, three lengths and
a BLAKE2b-128 digest over the three section digests. Checksums detect
corruption. They do not authenticate an executable. Only the executable
already launched by the OS, opened via `/proc/self/exe`, supplies native
code. Neither an external `--image` nor a source hash can install or select
code. A package needs procfs and permission to create executable mappings.

The loader checks section lengths, digests, ABI, ordinals and offsets and
reconstructs the bytecode plans before publishing any entry. It copies text
into one private writable mapping and changes it to read-execute. AArch64
uses the safe cache synchronization API in `dynasmrt` before publication
and its instruction barrier before each call.
There is no writable alias. Workers hold a strong reference throughout each
call. The process registry holds only a weak reference. Dropping the last
owner unmaps the text and decrements the same live counters used by the JIT.
Dispatch pins immutable bytecode and compares the exact allocation and IP.
All scalar windows, stack budgets, values and site guards are request-local.

## Safety argument

The trusted components are Rust, Cranelift's host ISA backend, module linker
and system memory provider, and the platform C ABI. PHP code supplies only
bytecode operands and PHP data. It cannot supply an address, symbol name,
calling convention or IR opcode. The following invariants apply to the
documented blocks in `src/native.rs`.

1. **Entry and lifetime.** Each `Owner` exclusively owns one `JITModule`.
   Every definition and relocation completes before the owner can become a
   callable `Native`. The only public execution API accepts safe borrows.
   Only `invoke` obtains the finalized, aligned function address, on the
   executing thread, and calls it synchronously while borrowing the owner.
   The host calling convention passes two pointers and a 64-bit budget as
   three 64-bit words and returns one 64-bit word. The internal Tail ABI
   never crosses the Rust boundary. Local callees live in the same module.
2. **Memory.** The only IR loads and stores use the original exclusive
   pointer to the two initialized u64 arrays at the start of a C-layout
   window. The Rust owners that follow are outside those arrays.
   Each offset comes from `slot`, which bounds the index to 0 through 39
   before computing a constant byte offset. No register supplies an address.
   All bit patterns in the arrays are valid. The scalar copy is disjoint from the VM slots.
   The helper argument points to an aligned local shared slice descriptor
   kept live by the call. The helper borrows it only for that call and checks
   both the register and array index. It cannot write to PHP memory. Neither
   pointer is retained. The VM commits only to prechecked non-heap slots.
3. **Control flow.** Branches name generated blocks or return a checked PHP
   IP. A terminal effect returns the reserved `u32::MAX` marker. The
   host recovers its IP from the verified plan, commits the prefix and
   tries the operation once. Every cycle contains a budget check. Arithmetic overflow and exceptional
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
   callable. Each worker retains at most 4,096 modules and 16 MiB of
   emitted instructions, plus page rounding, linker metadata and one
   in-progress compilation. `live_code` counts modules and emitted bytes.
   A 16,384-slot table combines heat and dense body indices. It probes
   at most 16 slots and replaces only uncompiled counters on collision.
   The VM checks heat before preparing a register window. Under pressure
   a clock gives reused bodies a second chance. After eviction, the next
   4,096 hot misses run in the VM before compilation resumes. Hits still
   run normally. Four consecutive guard failures defer that site briefly.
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
reads, small-cache eviction and 1,536 compilations across 12 workers. On
Linux the lifecycle test also measures anonymous executable mappings and
RSS and rejects writable executable mappings. Run `cargo test -p phera-cli --test jit --test serve jit` with
`PHERA_PHP` pointing to PHP 8.5 for CLI differential and snapshot tests.
On Linux, run `crates/jit/tests/guards.sh /path/to/phera` with the same
PHP oracle. It compares a plain CLI run with JIT disabled, a warm JIT run
and a Cranelift package with runtime compilation disabled. It also checks
the traces for actual native exits in each mode.
Run `crates/jit/tests/append.sh /path/to/phera` for range appends,
constructor and closure entry, copy-on-write and saturated array keys.
Run `crates/jit/tests/methods.sh /path/to/phera` to check method dispatch
and PHP output for both package modes, the JIT and the interpreter.
These tests check the argument above empirically. They cannot prove the
correctness of the native code generator or operating system.

On Linux run `cargo test -p phera-cli --test cranelift` for toolchain-free
builds, profile ordering, deleted sources, overrides, corruption, PHP parity,
guard failures and multi-request mapping and RSS checks. The JIT tests
also exercise relocated Tail chains and verify mapping reclamation.
