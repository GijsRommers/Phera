# SQLite counts no memory

- Date: 2026-12-26
- Area: Databases
- Decided by: Claude

## Decision

The bundled SQLite is compiled with `SQLITE_DEFAULT_MEMSTATUS=0` and without
`SQLITE_ENABLE_MEMORY_MANAGEMENT`, unlike the SQLite of the PHP 8.5 build that
Phera is compared with.

## Why

With memory statistics, SQLite takes one lock of the whole process for every
block of memory that it asks for or gives back. With memory management, the
page caches of all connections are one, behind another lock. PHP has one
request per process and never waits for either. Phera's workers are threads of
one process, and did little else under load. Requests per second of
`benchmarks/tfb`, four workers and 16 clients on an Apple M4:

| Route | Before | No memory management | No statistics | Neither |
| --- | --- | --- | --- | --- |
| `/db` | 10,023 | 10,647 | 48,153 | 48,082 |
| `/queries?queries=20` | 13,515 | 13,840 | 26,171 | 28,276 |
| `/fortunes` | 14,685 | 14,964 | 42,381 | 43,846 |
| `/updates?queries=5` | 6,254 | 6,638 | 7,291 | 7,649 |

A single connection gains as well: a query that has to be compiled takes 13%
to 18% fewer instructions.

SQLite's own documentation recommends to leave the statistics out.

## What it costs

`PRAGMA hard_heap_limit = N` no longer makes a query fail with "out of memory"
once SQLite uses more than N bytes. It still gives back N. The limit is for the
process: in Phera, one script that set it limited every other request until the
server stopped. `PRAGMA soft_heap_limit` never changed a result. `PRAGMA
compile_options` lists the options as they are.

## Turned down

- Only leaving out the memory management keeps the limit and gains 3% to 6%.
- Turning the statistics off when the program starts: SQLite takes that
  setting only through a C function that `rusqlite` has no safe form of.
