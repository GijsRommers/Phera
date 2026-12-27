# WeakMap entries live on their keys, and traces build their frames flat

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A WeakMap entry is its key's attachment, and nothing else is looked up.**
  The value was already stored on the key object; the attachment now also
  carries the entry's position in the map's insertion order (`slot`). So
  `$map[$key]` and `isset($map[$key])` read the key's own short list and never
  touch the map, and `unset($map[$key])` leaves a hole at the stored position
  without searching. The map keeps a flat `Vec<Option<WeakObject>>` for
  `foreach` instead of an `IndexMap` keyed by object id with SipHash, whose
  `shift_remove` was 15% of an unset loop. An object's attachments are one
  allocation with the first entry inline (`SmallVec<[_; 1]>`): most objects
  are keys of no map, most others of one.
- **Holes are squeezed out only when the list would grow**, and only if at
  least half of it is holes or dead keys, the cost spread over the
  insertions as PHP's rehash is. Never while a `foreach` walks the map, so no
  loop loses its place.
- **A loop follows PHP when its current entry is removed.** PHP moves the
  iterator to the next entry at the moment of the removal, and the loop's own
  step then goes one further: `foreach ($map as $k => $v) { unset($map[$k]); }`
  visits every other entry. The cursor does the same at its step. The old
  `shift_remove` matched that by accident for the current entry and got
  removals elsewhere in the map wrong.
- **The interpreter loop reads, writes, tests and unsets WeakMap elements
  directly.** `DirectDimensions` gained optional `exists` and `unset`
  handlers, used by `FetchIndex` in the quiet modes and by `UnsetPath`;
  WeakMap fills all four, as PHP's `zend_weakmap_{read,write,has,unset}_dimension`
  bypass `ArrayAccess`. Every case that throws (a key that is not an object,
  a missing key, `$map[]`) declines and takes the ordinary handlers.
- **An object frees its dynamic properties before its declared ones**, as
  `zend_object_std_dtor` frees the property table before the slots. Phera
  freed them the other way round, which showed in destructor order. Releasing
  properties through the work list also frees their scalars on the spot, as
  arrays already did.
- **Trace frames are built flat.** `debug_backtrace()` and exception traces
  use interned keys (`file`, `line`, ...) and interned function, class and
  operator names, split `Class::method` at its first colon, and gather a
  frame's fields on the stack to build its array in one go
  (`PhpArray::build_distinct`). Each frame allocated eight to ten strings.
- **An exception below `include`, `require` or `eval` keeps its trace
  unbuilt, too** (added 2026-12-27). An exception copies its frames and builds
  their arrays only when PHP code reads them, but a file or `eval` code on the
  stack used to build them all at once. A web application's front controller
  is nearly always such a file. The entry of the construct is now one of the
  copied frames.
- **`hash()` digests on the stack**, the common algorithm names are matched
  before the case-folding search, and the three CRC32s use tables (slicing by
  eight for `crc32b` and `crc32c`) instead of eight shifts per byte.
- **`mb_substr()` validates only what decides the slice.** Counting from the
  start, a slice depends only on the bytes up to its end, so only those are
  validated and walked (ASCII as one byte per character); counting from the
  end validates the whole text once and counts lead bytes. The whole string
  comes back as the argument itself.

## Why

The Hades Laravel 13 sub-phases put a `WeakMap` set/get/unset at 23 times PHP
8.5, `hash('xxh128', ...)` at 17 times and `Onceable::tryFromTrace` at 9 times,
with `mb_substr`'s UTF-8 validation and property drops among the self-time
leaders. The numbers measured for this change are in its pull request.

## Turned down

- **A hash map from object id to position inside the map.** The key object
  already carries the entry; a second index would be a cache of it.
- **Reaching `$this->values[$object]` (Laravel's `Once`) from the loop.** The
  property-then-index read lives in `fast_properties.rs`, which other work was
  changing at the same time; it still takes the VM's general path, which now
  ends in the cheaper handlers above.
- **`$map[null] = 1`.** PHP throws "WeakMap key must be an object"; Phera says
  "Cannot append to WeakMap", because the handlers receive null for `$map[]`
  too. Telling them apart needs the VM to pass an append explicitly; left as
  it was.
