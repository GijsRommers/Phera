# A SQLite connection lives on the PHP worker and travels

- Date: 2026-12-24
- Area: Databases
- Decided by: Claude

## Decision

A SQLite connection no longer has a thread of its own. It lives on the PHP
worker, which runs every call that cannot take long: a query for at most 1 ms,
and a small write inside a transaction as long as SQLite can keep its pages in
memory. For any other call the connection goes to a pooled thread and comes
back with the answer. `crates/sqlite/README.md` has the table.

The PDO methods for SQLite have a synchronous form (`MethodEntry::with_ready`)
that the VM tries first. It gives nothing back, and has changed nothing that
PHP can see, when the call has to go to a thread; the asynchronous method then
starts from the beginning.

## Why

Each call paid for two hand-overs between threads: `execute()` with `fetch()`
of one row took 21 µs, of which SQLite used 2. A loop over 5000 rows took
28 ms, against 1.4 ms in PHP.

What the thread gave stays: a slow query, a lock that another process has and
a commit that waits for the disk do not hold up the other requests of the
worker. `crates/sqlite/tests/worker.rs` and
`crates/extensions/pdo/tests/sqlite_concurrency.rs` prove that.

## How a query can be stopped

SQLite interrupts a statement that reads without a trace, but rolls back the
whole transaction for one that writes. So only reading statements start on the
worker with a limit. A writing statement starts there only if SQLite's own
program for it (`EXPLAIN`) has no loop over a table, no trigger and no virtual
table.

A cursor cannot change threads. A stopped query starts again and passes the
rows it had. That finds the same rows because a transaction that the script
does not see keeps SQLite's view of the file, and because a statement whose
rows could differ (`random()`, `CURRENT_TIMESTAMP`) never starts on the
worker.

## Turned down

- Fewer and larger hand-overs, with rows read ahead: a lookup of one row still
  pays for one, and reading ahead of `fetch()` is visible: PHP sees the
  changes that a loop makes to the rows that follow.
- Everything on the worker: one slow query would stop all requests there.
- Reading ahead on the worker: it saves a fifth of a `while ($s->fetch())`
  loop, but has to take rows back when the script writes in between.
