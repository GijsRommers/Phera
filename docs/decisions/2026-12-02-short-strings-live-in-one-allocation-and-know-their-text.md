# Short strings live in one allocation and know whether they are text

- Date: 2026-12-02
- Area: Speed and method
- Decided by: Design

## Decision

- **A `PhpString` keeps up to 38 bytes inside its one shared allocation.**
  It was `Rc<Vec<u8>>`: one allocation for the counts and the `Vec`, another
  for the bytes, so every string cost two `malloc`s, two `free`s and a second
  pointer to follow on every read. It is now `Rc<StringData>`, still one
  pointer (8 bytes, so `Value` stays 16), where `StringData` holds either the
  bytes inline or a `Vec` for longer strings. With the two counts the
  allocation is 64 bytes, one allocator size class. 38 bytes holds every
  ISO-8601 timestamp (27), attribute and column names, and short
  concatenations. Appending past 38 bytes moves the bytes to a `Vec` with
  room to grow, so `.=` stays amortised O(1). Longer strings take 24 bytes
  more than before (the inline room they do not use). A string made from a
  `Vec` keeps that `Vec`, however short: copying a short one inline and
  freeing it measured slower (`str_replace` with `implode` +7.7%
  instructions) than keeping it. Strings made from slices, by
  concatenation and from interned strings (`.=` on a literal) go inline.
- **A string remembers whether its bytes are ASCII, other valid UTF-8, or
  neither**, once something has asked (`PhpString::text()`), and forgets it
  when the bytes change; appending ASCII to ASCII keeps it. Interned strings
  find it when they are interned. `mb_strlen`, `mb_substr`, `mb_str_split`,
  `mb_strtolower`/`mb_strtoupper` and the `mb_strpos`/`mb_strstr` family
  use it for UTF-8: ASCII is counted, sliced, cased and searched by bytes,
  valid UTF-8 is not validated again, and invalid UTF-8 goes to the decoder
  at once. `mb_substr` finds the kind only when slicing would read about the
  whole string anyway, so a short slice at the start of a long text stays as
  cheap as before. Slices it returns carry the kind on.
- **The empty string and the 256 one-byte strings are static.**
  `InternedStr::byte(b)` indexes a table filled once from the interner, so
  they stay the canonical interned strings (pointer equality is byte
  equality). `Value::from(&[u8])`, `Value::from(Vec<u8>)` and the `&str`
  forms return them for lengths 0 and 1, so `substr`, `chr`, `mb_substr`,
  `mb_str_split` and every other function building such a result allocate
  nothing. `debug_zval_dump()` shows these as `refcount(1)`, as it already
  did for interned strings: PHP shows a one-byte `mb_substr()` result as
  `refcount(2)` and its interned strings as `interned`.
- **Concatenation writes its result once**, into a string sized for both
  sides (inline when it fits), and an integer side goes in as digits without
  a string of its own.
- `clippy.toml` tells `mutable_key_type` that a `PhpString` is a sound map
  key: hashing and equality read only the bytes, never the remembered kind.

## Turned down

- `Rc<[u8]>` would be one allocation for every length, but it is a 16-byte
  pointer and would make `Value` 24 bytes. A thin pointer to an unsized
  buffer needs `unsafe`.
- A thread-local shared empty `PhpString`: `Value` already has the static
  interned empty string, and a shared one would show a meaningless
  reference count in `debug_zval_dump()`.

## Measured

Lowest of five runs on the same machine, release builds, against
`d38d1789d`: a concatenation loop (short keys, ISO timestamps, a long `.=`)
-3.4% instructions and -5.1% cycles; a Carbon-style `mb_substr` loop -23.4%
instructions, -36.0% cycles and -8.8% peak memory (PHP 8.5 `-n` is now 7%
fewer instructions and the same cycles there); `explode` -12.6%, `sprintf`
-4.0%, `ReflectionClass` -2.1%. `Zend/bench.php` -0.02%,
`bench-framework-patterns` -0.14%, `bench-natives` -0.33%, the array,
object, method, property and SPL benchmarks within +0.07%. One case is
slower: `implode()` of short pieces into a short result, +1.8%
instructions, because each piece is read twice and a read now chooses
between the inline and the heap bytes while the result still comes from a
`Vec`. Building such results inline is left to the functions that make
them.

## Why

The Hades profile of the Laravel 13 `/api/v1/chirps` route on `d38d1789d` put
mimalloc at about 4.5% of CPU, 30% of all `free`s on `Rc<Vec<u8>>`, the top
callers of `malloc` in `concat` and `mb_substr`, and 35% of `str::from_utf8`
in `mb_substr` validating the same text again.
