# Value representation and audit boundary

This standalone crate owns the storage of a single-threaded value. The runtime
will supply one concrete `Family`. PHP input never supplies Rust types, tags or
pointers. No runtime, generated-code entry point or workspace policy changes
are part of this phase.

## Layout on 64-bit targets

All offsets are in bytes and integers are native endian.

| Record | Offset | Field |
| --- | ---: | --- |
| `TaggedWord` | 0 | `repr(u64)` tag |
| | 8 | scalar bits, static string pointer or allocation base |
| `Header` | 0 | strong count, `Cell<u32>` |
| | 4 | immutable kind in the low byte, high 24 bits reserved and zero |
| | 8 | weak count, `Cell<u32>`, including one implicit guard |
| `Allocation<T>` | 0 | 12-byte header |
| | 12 rounded up to T's alignment | `MaybeUninit<T>` |

Tags 0–4 are null, boolean, integer, double and interned string. Tags 5–9
are dynamic string, array, object, resource and reference. `FIRST_RC` is 5.
An eight-aligned 48-byte string payload fits in a 64-byte allocation.
The current PHP string's short buffer is part of that heap payload.

The word and its Option are checked at 16 bytes. Only the live word and
header have a specified [C layout](https://doc.rust-lang.org/reference/type-layout.html#the-c-representation).
The Option niche, Rust calling convention and Rust payload layout are private.
A future JIT must preserve pointer provenance, use only live words, honor
the overflow check and transfer the final release to audited teardown
exactly once. No external raw retain or release API exists today.

## Invariants used by the implementation

**I1. Type and tag.** The private fields of `Kind<F,T>` bind each counted
tag to its exact associated type. The family and payload parameters are
invariant, including for function-pointer subtyping. Only the five constants
can supply a kind. Construction writes matching tags to word and header.
Duplication, downgrade and upgrade preserve the tag. Projection checks it
before casting. Both teardown stages use the same exhaustive counted mapping.
Any future kind must update these definitions and the projection tests together.

**I2. Storage and provenance.** Only scalar bits use provenance-free pointers.
No scalar is dereferenced. A static string pointer comes from a shared
static reference and is only read as that type. Counted pointers come from
`Box::into_raw` and retain the original allocation's [provenance](https://doc.rust-lang.org/std/ptr/index.html#provenance).
No identity integer is converted back into a pointer. Field projection uses
the typed allocation to account for padding, including over-aligned payloads.
A graph key identifies the header, so integrations comparing payload addresses
must adopt the same identity convention.

**I3. Counts.** Raw pointer fields prevent Send and Sync. Each strong handle
owns one strong count. Each observer owns one weak count. The initial weak
count keeps the block alive through destruction. Duplicate and upgrade
increment before publishing another owner. All increments check for overflow
and abort before writing on failure. Only owners consume counts, once each.
No user code runs between testing and updating a count.

**I4. Access and COW.** Shared borrows are tied to a strong handle. Mutable
access requires an exclusive handle borrow, one strong count and only the
implicit weak. With multiple owners, cloning can run user code. The old
handle stays live during cloning, and the fresh owner is installed before
releasing the old one. A sole owner with observers moves the payload to a
fresh block, closing upgrades on the old block. Both paths recheck uniqueness.
Interior mutability within a payload follows that type's own borrowing rules.

**I5. Teardown.** The final strong decrement publishes zero before dropping T.
An implicit weak guard remains on the stack, so a destructor can drop or
clone observers but cannot upgrade the dying allocation. Even on unwind,
the guard releases its count. A successful unwrap instead consumes the
sole owner, closes upgrades and moves T out once. Only the last weak release
recovers the [original Box](https://doc.rust-lang.org/std/boxed/struct.Box.html#method.from_raw).
[MaybeUninit](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html)
permits the payload to be dead at that point and prevents a second drop.
PHP-level resurrection via a different incarnation remains runtime policy.

## Validation and limits

Run from this directory. The job fragment in `miri.yml` runs both borrow
models with leak checking. Native tests also exercise real process aborts,
which require spawning subprocesses. Stress covers 100,000 native iterations
and 64 under Miri. Test-only counters compare allocations and actual frees
after COW, reentry, unwind and cycle removal. As with Rc, forgotten owners
and unbroken strong cycles can retain storage. The runtime must still break
cycles and manage deeply nested release. Passing tests do not establish
soundness of future code generators or of an unaudited integration.
