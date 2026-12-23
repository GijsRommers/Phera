# A SQLite connection is asked for its state at the snapshot

- Date: 2026-12-23
- Area: Server and requests, databases
- Decided by: Claude (correction to
  [a database connection the boot made reconnects in each fork](2026-11-20-boot-connections-reconnect-in-each-fork.md))

## Decision

At `Phera\snapshot()` a PDO connection to SQLite is asked what its settings
are and which files are attached to it, on its own thread. The same is read
from a new connection to the same file, and each fork repeats the
differences in one text when it connects. The statements the boot ran play
no part. `phera_sqlite::Database::session` lists every pragma that belongs to a
connection; a test fails if SQLite gets one that nobody classified.

The snapshot is refused, with the reason, for what a new connection cannot
have: an open transaction, a temporary table, view or trigger, an attached
in-memory or temporary database, and `locking_mode = exclusive`, which would
lock every request out.

MySQL and PostgreSQL cannot be asked, so they keep the log of statements.
It now sees every call that runs one (prepared statements with their values,
`pg_query_params()`, `pg_send_query()`, `pg_set_client_encoding()`), judges
each statement of a text by itself, and knows that PostgreSQL's `RESET`,
`DISCARD ALL` and `ROLLBACK` undo a `SET`. `pg_prepare()` refuses the
snapshot.

## Why

Only `exec()` on SQLite reached the log. Laravel's connector sends its
pragmas with `prepare()->execute()`, so every request of a warmed-up Laravel
ran without foreign keys: the rows they protect were accepted silently.
Noting two more calls would have left the log wrong in other ways. It cannot
tell `PRAGMA foreign_keys = 1` in a transaction (which SQLite ignores) or
`PRAGMA table_info(x)` from a setting, SQLite applies some pragmas when it
prepares them, and `PRAGMA ...; INSERT ...` in one text ran the `INSERT`
again in every request.

## Not repeated

`lastInsertId()`, `changes()` and `total_changes()` of the boot start at 0 in
a request that did not write. `set_config()`, `SELECT ... INTO @x`,
`GET_LOCK()` and advisory locks are still not recognised in the log of MySQL
and PostgreSQL.

## Turned down

- Refusing every connection with a changed setting: a framework's connector
  always changes one, and each request would run from the top.
- Keeping SQLite's text log and noting more calls: see above.
