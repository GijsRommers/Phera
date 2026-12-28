# Value representation and audit boundary

This leaf crate owns allocation, projection and reference counts for
single-threaded PHP values. The safe `phera-value` crate supplies the concrete
`Php` family. PHP input never supplies Rust types, tags or pointers.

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
The high 24 bits of the immutable kind word are reserved for future flags,
including a possible destructor flag. No flag changes destructor semantics
today. The cold final release selects the payload using the low byte.
An eight-aligned 48-byte string payload fits in a 64-byte allocation.
The current PHP string's short buffer is part of that heap payload.

The runtime keeps a Rust enum for pattern matching. Its discriminants come
from `Tag`. Each counted variant holds a transparent pointer-sized
`Shared<F,T>`, directly or through `PhpString`. The two representations
transfer ownership by checking a typed kind and moving the pointer. Neither
is cast to the other. In particular, the second word of a null enum may be
uninitialized and must never be read as a pointer.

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
The safe `Payload` trait must provide a `Kind<F,Self>` built from those same
constants. If two kinds share an associated type, `from_word` still checks
the exact kind. Neither typed owner nor observer exposes a raw constructor.
Any future kind must update these definitions and the projection tests together.

**I2. Storage and provenance.** Only scalar bits use provenance-free pointers.
No scalar is dereferenced. A static string pointer comes from a shared
static reference and is only read as that type. Counted pointers come from
`Box::into_raw` and retain the original allocation's [provenance](https://doc.rust-lang.org/std/ptr/index.html#provenance).
No identity integer is converted back into a pointer. Field projection uses
the typed allocation to account for padding, including over-aligned payloads.
Full words compare header addresses. Runtime graph keys use payload addresses
consistently for both `Shared::as_ptr` and `Weak::as_ptr`. A weak pointer alone
does not authorize a payload read.

**I3. Counts.** Raw pointer fields prevent Send and Sync. Each strong handle
owns one strong count. Each observer owns one weak count. The initial weak
count keeps the block alive through destruction. Duplicate and upgrade
increment before publishing another owner. All increments check for overflow
and abort before writing on failure. Only owners consume counts, once each.
No user code runs between testing and updating a count. Typed weak handles
use a temporary `ManuallyDrop<WeakWord>` to borrow their existing count. Only
the handle destructor consumes that count.

**I4. Access and COW.** Shared borrows are tied to a strong handle. Mutable
access requires an exclusive handle borrow, one strong count and only the
implicit weak. With multiple owners, cloning can run user code. The old
handle stays live during cloning, and the fresh owner is installed before
releasing the old one. A sole owner with observers moves the payload to a
fresh block. The count is rechecked after allocation in case an observer
upgraded during allocation. The move closes upgrades, transfers the payload
once, and installs the new pointer before releasing the old implicit weak.
Both paths recheck uniqueness.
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

The `value-repr-miri` job in `.github/workflows/ci.yml` runs Stacked Borrows
and Tree Borrows with leak checking. The latter also checks strict provenance.
Native tests also exercise real process aborts, which require subprocesses. Stress covers 100,000 native iterations
and 64 under Miri. Test-only counters compare allocations and actual frees
after COW, reentry, unwind and cycle removal. As with Rc, forgotten owners
and unbroken strong cycles can retain storage. The runtime must still break
cycles and manage deeply nested release. Passing tests do not establish
soundness of future code generators or of an unaudited integration.
