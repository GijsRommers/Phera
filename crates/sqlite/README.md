# phera-sqlite: the SQLite engine behind PDO and SQLite3

```php
$pdo = new PDO('sqlite::memory:');      // PDO's sqlite: driver
$db = new SQLite3('/tmp/app.db');        // the SQLite3 classes
```

Both PHP APIs stand on this crate, not on each other. It uses `rusqlite`
(0.44) with SQLite compiled from its bundled amalgamation, never the system's
library: a C dependency, accepted because nothing else reads and writes
SQLite's file format with SQLite's locking and SQL. The crate itself has no
`unsafe` and no FFI of its own.

## Threads

SQLite has no network protocol to wait on asynchronously: every call does file
I/O and may wait for a lock. Most calls take a few microseconds, though, which
is less than it costs to hand them to another thread. So the connection lives
on the PHP worker, and travels when a call could take long:

```php
$s = $pdo->query('SELECT * FROM users WHERE id = 1'); // on the worker
$pdo->query('SELECT * FROM log ORDER BY text');       // stopped after 1 ms, again on a thread
$pdo->exec('DELETE FROM log');                        // on a thread
```

| On the worker | Until |
| --- | --- |
| Opening a connection that was parked, and compiling | |
| `SELECT` and other reading statements | 1 ms, or a lock that someone else has |
| `INSERT`, `UPDATE` and `DELETE` of a few rows, inside a transaction or in memory | SQLite would write pages to the disk before the commit |
| `BEGIN`; `COMMIT` and `ROLLBACK` of nothing or in memory | |

Everything else goes with the connection to a thread of a pool, and comes back
with the answer: a commit that waits for the disk, a statement that walks over
a table to write, a wait for a lock, `VACUUM`, pragmas, backups. The worker
serves other requests meanwhile. A text that once took long starts on a thread
the next time.

Many quick calls after each other can take long as well. After about a
millisecond of them the worker lets its other requests go first
(`src/turn.rs`).

SQLite can only stop a statement that reads, and a cursor cannot change
threads. A query that is stopped therefore starts again on the thread and
passes the rows that it gave before. It finds the same ones: there is a read
transaction around the move, and only a query that repeats itself stays open on
the worker. Any other one, such as a query of a view with `ORDER BY random()`,
runs on a thread from its first row until its last, and never starts again.
`src/engine.rs` has the rules. `src/shape.rs` reads from SQLite's own program,
which includes the views and triggers, whether a query repeats itself and
whether a statement that writes has a loop.

The value of a setting is always read from SQLite, as any other text can change
it: `PRAGMA foreign_keys = 1` does nothing only if SQLite says that it is 1.
SQLite carries out some pragmas while it compiles them, and again when a schema
change makes it compile them again. Such a statement stays compiled on a thread
as long as the script keeps it.

`PRAGMA user_version` and a few others run on a thread as well. SQLite keeps an old
schema while such a cursor is open, and a move would close it for a moment.

The engine never starts a transaction that the script could notice, and never
reads the schema while SQLite holds no lock on the file: `SELECT 1` inside a
transaction must not lock out other connections.

Opening a file reads nothing from it, as in PHP: the first statement that needs
the schema does, on a thread. For a write-ahead log that also makes the `-wal`
and `-shm` files.

A statement keeps a live cursor between fetches, as in PHP, which holds
SQLite's read locks until the last row or a reset. If it was moved, the
connection stays on that thread until the cursor ends.

On Unix an idle worker can retain a clean file connection for up to five
seconds, with its compiled statements. Calls that can change session state,
explicit close, memory databases, SQLite URIs and shared-cache connections opt
out. The next open checks the filename, flags, device, inode, timestamps and
size. SQLite takes its usual locks on each query. The last user of a WAL
database also closes any parked readers so SQLite can checkpoint and remove
sidecars.

A script goes on after `$pdo = null` or `$statement->closeCursor()` only once
the file is closed or the lock is given up, wherever the connection was:
`$pdo = null; copy('app.db', 'backup.db')` copies all of it.

## Build options

`.cargo/config.toml` compiles the bundled SQLite with the options PHP 8.5's
build has: FTS3/5, R*Tree, Geopoly, math and percentile functions, column
metadata, STAT4, session and preupdate hooks, foreign keys off by default, and
PHP's page, cache and variable limits. Both reported SQLite 3.54.1 on
2026-11-17; [php-compile-options.txt](php-compile-options.txt) and
[phera-compile-options.txt](phera-compile-options.txt) are the full lists.
They differ in the compiler, in `HAVE_ISNAN` (platform detection) and in
`ENABLE_LOAD_EXTENSION`, which is compiled in but never reachable: PDO refuses
`loadExtension()` and SQLite3 reports "SQLite Extensions are disabled", as
PHP's builds do.

Two more options differ on purpose. PHP's build counts the memory of all
connections of the process (`DEFAULT_MEMSTATUS`) and gives them one page cache
(`ENABLE_MEMORY_MANAGEMENT`), each behind one lock. PHP has a process per
request, so nobody waits for them. Phera's workers are threads of one process
and stood in line for every allocation: without the two, four workers answer
almost five times as many requests that open a file and read a row.
[The decision](../../docs/decisions/2026-12-26-sqlite-counts-no-memory.md)
has the numbers.

## What is not there

- **PHP callbacks in SQL**: `createFunction`, `createAggregate`,
  `createCollation`, `setAuthorizer` and the old `sqliteCreate*` methods.
  SQLite calls a callback in the middle of a query, which can run on another
  thread than the PHP values; it needs the worker to answer callback requests
  while its query waits, including callbacks that use the same database.
- **Blob streams**: `openBlob` in PDO and SQLite3 (Phera has no PHP stream
  resources yet). BLOB values as strings work.
- **Backup** needs the destination to have no open statement at all; PHP
  allows idle ones.
- **`PRAGMA hard_heap_limit`** and `soft_heap_limit` give back the value that
  was set, but limit nothing: SQLite would have to count the memory of all
  connections. In PHP a query over the hard limit fails with "out of memory".
- **Setting the explain mode**: `Pdo\Sqlite::ATTR_EXPLAIN_STATEMENT` and
  `SQLite3Stmt::setExplain` (rusqlite has no safe setter).
- Error state is kept by the wrapper, as rusqlite exposes no
  `sqlite3_errcode`: ordinary failures, extended codes, warnings and row/done
  codes match, but not every stale-error combination. SQL text and file names
  that are not UTF-8 are converted lossily (bound values keep their bytes).
