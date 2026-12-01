# Zones, patterns and nested drops cost no rebuilding

- Date: 2026-12-01
- Area: Speed and method
- Decided by: Design

## Decision

- **Time zone rules are read once per process.** `Zone::named` used to parse
  the zone's TZif data (jiff's bundle) on every call, and `new
  DateTimeZone('UTC')` called it twice. The parsed rules now live in a
  process-wide table, one entry per bundled zone (about 600 at most), leaked
  so that they are `'static` like the compiled-in `tzdb_data` rules. Offsets
  and their abbreviations are then borrowed (`Cow<'static, str>`), and a zone
  spelled as the database spells it borrows its name too.
- **Zone quirks are recognised when the zone is made.** Dublin, Windhoek,
  Morocco and the four legacy US identifiers are an enum set in `named`,
  where `offset` used to lowercase the name up to four times per call.
- **Abbreviations are a sorted table.** The 144 timelib abbreviations (none
  longer than four bytes) are packed lowercase into `u32` keys and binary
  searched, where every lookup scanned and split the TSV from the top.
- **Dates stay in `i64`.** `Civil::from_timestamp` provably fits `i64`, and
  normalising a component that is already in range skips its divisions; the
  `i128` library division was 1% of a Carbon workload.
- **The PCRE cache is one flat table.** A hit hashes the settings and the
  pattern once with foldhash and compares the bytes; it was two nested SipHash
  maps and a second copy of every pattern for the eviction order. Eviction is
  by insertion number, still PHP's "drop the oldest eighth at 4096".
- **`$matches` is written once.** `preg_match` empties it up front only on
  the two failures that return before matching; named-group keys are made
  once per compiled pattern, interned.
- **Nested arrays free their scalars in place.** When a uniquely owned array
  inside another is released, its scalars and strings are freed on the spot
  and only arrays, objects, references and resources go on the work list, in
  the same order as before, so destructor order is unchanged.
- **Small fixes on hot paths:** `maybe_compact` decides inline when an array
  has no holes; a list turning into a map reserves the 8 slots a scanned map
  can hold; JSON's escape scan tests one bit per byte.

## Why

Laravel's `$paginator->toJson()` profile on Hades put Carbon date and PCRE
work at 1.6% and array alloc/drop churn near 15% of the request. Measured on
this Mac (instructions, min of 5, against the parent commit): a Carbon-style
serialization script -44% (now 1.30x PHP 8.5, was 2.34x), a toArray-style
array churn script -9%, `Zend/bench.php` -0.6%, Laravel gate `/api/hello`
-1.3% and `/api/posts?page=2` -0.7% per request, `bench-array.php` and
`bench-function-array.php` unchanged.

## Turned down

- **A per-thread table of parsed zones.** Lock-free, but it would leak once
  per worker thread; the process-wide table holds one lock for a short scan.
- **Caching the last `DateTimeZone` or the last pattern in front of the
  tables.** The tables themselves are now cheap; a front cache would only hide
  them.
