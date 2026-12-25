//! What takes long goes to a thread, and nothing but time tells the
//! difference: `$pdo->query($slow)` leaves the worker to other requests.

use std::cell::Cell as StdCell;
use std::future::Future;
use std::rc::Rc;
use std::time::{Duration, Instant};

use phera_sqlite::{Cell, Database};
use rusqlite::Connection;

const OPEN: i32 = 6;

/// Counts for a few hundred milliseconds.
fn slow(sql: &str) -> String {
    format!(
        "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 2000000) {sql}"
    )
}

fn block_on<T>(test: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&runtime, test)
}

struct Files {
    directory: tempfile::TempDir,
}

impl Files {
    fn new() -> Self {
        Self {
            directory: tempfile::tempdir().unwrap(),
        }
    }

    fn path(&self) -> String {
        let path = self.directory.path().join("data.sqlite");
        path.to_str().unwrap().to_owned()
    }

    /// Another process, as far as SQLite knows.
    fn other(&self) -> Connection {
        let other = Connection::open(self.path()).unwrap();
        other.busy_timeout(Duration::ZERO).unwrap();
        other
    }

    fn numbered(&self, journal: &str) -> Connection {
        let other = self.other();
        other
            .execute_batch(&format!(
                "PRAGMA journal_mode = {journal};
                 CREATE TABLE t (id INTEGER PRIMARY KEY, a TEXT);
                 INSERT INTO t SELECT value, 'a' || value FROM
                    (WITH RECURSIVE n(value) AS (SELECT 1 UNION ALL SELECT value + 1 FROM n
                     WHERE value < 100) SELECT value FROM n)"
            ))
            .unwrap();
        other
    }

    async fn open(&self, timeout: u64) -> Database {
        Database::open(self.path(), OPEN, timeout).await.unwrap()
    }
}

/// The longest time that `work` kept this thread from everything else, and
/// the time it took.
async fn longest_pause<T>(work: impl Future<Output = T>) -> (T, Duration, Duration) {
    let longest = Rc::new(StdCell::new(Duration::ZERO));
    let seen = longest.clone();
    let watch = tokio::task::spawn_local(async move {
        let mut last = Instant::now();
        loop {
            tokio::task::yield_now().await;
            seen.set(seen.get().max(last.elapsed()));
            last = Instant::now();
        }
    });
    tokio::task::yield_now().await;
    let start = Instant::now();
    let result = work.await;
    let took = start.elapsed();
    tokio::task::yield_now().await;
    watch.abort();
    (result, longest.get(), took)
}

async fn ids(database: &Database, sql: &str) -> Vec<i64> {
    let statement = database.prepare(sql.into()).await.unwrap();
    let first = statement.execute(Vec::new()).await.unwrap().first;
    let mut rows: Vec<_> = first.into_iter().collect();
    rows.extend(statement.fetch_all().await.unwrap());
    rows.iter().map(|row| id(row)).collect()
}

fn id(row: &[Cell]) -> i64 {
    match row[0] {
        Cell::Integer(value) => value,
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn a_slow_query_leaves_the_thread_to_others() {
    block_on(async {
        let files = Files::new();
        files.numbered("DELETE");
        let database = files.open(0).await;
        for sql in [
            slow("SELECT sum(x) FROM n"),
            slow("SELECT id, (SELECT max(x) FROM n WHERE x > t.id) FROM t WHERE id < 3"),
            slow("SELECT x FROM n ORDER BY x DESC LIMIT 1"),
        ] {
            // The second time it is known to be slow.
            for _ in 0..2 {
                let (rows, pause, took) = longest_pause(ids(&database, &sql)).await;
                assert!(!rows.is_empty());
                assert!(took > Duration::from_millis(60), "{took:?} {sql}");
                assert!(pause < took / 3, "{pause:?} of {took:?} {sql}");
            }
        }
        let (changed, pause, took) = longest_pause(database.exec(slow(
            "INSERT INTO t (a) SELECT x FROM n WHERE x % 100000 = 0",
        )))
        .await;
        assert_eq!(changed.unwrap(), 20);
        assert!(pause < took / 3, "{pause:?} of {took:?}");
    });
}

#[test]
fn waiting_for_a_lock_leaves_the_thread_to_others() {
    block_on(async {
        let files = Files::new();
        let other = files.numbered("DELETE");
        let database = files.open(400).await;
        assert_eq!(ids(&database, "SELECT id FROM t WHERE id = 5").await, [5]);

        other.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let query = async {
            let statement = database.prepare("SELECT count(*) FROM t".into()).await?;
            statement.execute(Vec::new()).await.map(drop)
        };
        let (result, pause, took) = longest_pause(query).await;
        assert_eq!(result.unwrap_err().message, "database is locked");
        assert!(took >= Duration::from_millis(300), "{took:?}");
        assert!(pause < Duration::from_millis(100), "{pause:?}");

        let release = async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            other.execute_batch("COMMIT").unwrap();
        };
        let (changed, ()) = tokio::join!(
            database.exec("UPDATE t SET a = 'b' WHERE id = 5".into()),
            release
        );
        assert_eq!(changed.unwrap(), 1);

        // Without a timeout there is nothing to wait for.
        other.execute_batch("BEGIN EXCLUSIVE").unwrap();
        database.timeout(0).await.unwrap();
        let start = Instant::now();
        let failed = database.exec("DELETE FROM t WHERE id = 5".into()).await;
        assert_eq!(failed.unwrap_err().code & 0xff, 5);
        assert!(start.elapsed() < Duration::from_millis(100));
    });
}

/// `foreach ($a as $row) { $pdo->query($slow); }`: SQLite's cursor cannot
/// go along, so it starts again and passes the rows it gave.
#[test]
fn an_open_cursor_sees_the_same_rows_after_a_move() {
    for journal in ["WAL", "DELETE"] {
        block_on(async {
            let files = Files::new();
            let other = files.numbered(journal);
            let database = files.open(0).await;
            let cursor = database
                .prepare("SELECT id, a FROM t WHERE id > ? ORDER BY id".into())
                .await
                .unwrap();
            let start = vec![(1, Cell::Integer(10))];
            let first = cursor.execute(start).await.unwrap().first.unwrap();
            let mut seen = vec![id(&first)];
            seen.push(id(&cursor.fetch().await.unwrap().unwrap()));

            // The cursor keeps a view that no longer is the last one.
            let written = other.execute("DELETE FROM t WHERE id IN (12, 13, 14)", []);
            assert_eq!(written.is_ok(), journal == "WAL");

            assert_eq!(ids(&database, &slow("SELECT sum(x) FROM n")).await.len(), 1);
            seen.push(id(&cursor.fetch().await.unwrap().unwrap()));
            assert_eq!(ids(&database, "SELECT 7").await, [7]);
            seen.extend(cursor.fetch_all().await.unwrap().iter().map(|row| id(row)));
            assert_eq!(seen, (11..=100).collect::<Vec<_>>(), "{journal}");

            // It is over, and the lock is gone.
            other
                .execute("DELETE FROM t WHERE id = 15", [])
                .expect("no lock is left");
            let left = if journal == "WAL" { 96 } else { 99 };
            assert_eq!(ids(&database, "SELECT count(*) FROM t").await, [left]);
        });
    }
}

#[test]
fn a_query_that_gets_slow_after_some_rows_gives_each_once() {
    block_on(async {
        let files = Files::new();
        files.numbered("DELETE");
        let database = files.open(0).await;
        let sql =
            slow("SELECT id, CASE WHEN id = 40 THEN (SELECT sum(x) FROM n) END FROM t ORDER BY id");
        for _ in 0..2 {
            let (rows, pause, took) = longest_pause(async {
                let cursor = database.prepare(sql.clone()).await.unwrap();
                let first = cursor.execute(Vec::new()).await.unwrap().first.unwrap();
                let mut rows = vec![id(&first)];
                while let Some(row) = cursor.fetch().await.unwrap() {
                    rows.push(id(&row));
                }
                rows
            })
            .await;
            assert_eq!(rows, (1..=100).collect::<Vec<_>>());
            assert!(pause < took / 3, "{pause:?} of {took:?}");
        }
    });
}

#[test]
fn a_cancelled_query_leaves_a_usable_connection() {
    block_on(async {
        let files = Files::new();
        let other = files.numbered("DELETE");
        let database = files.open(0).await;
        let statement = database
            .prepare(slow("SELECT id, (SELECT sum(x) FROM n) FROM t"))
            .await
            .unwrap();
        for _ in 0..2 {
            let query = statement.execute(Vec::new());
            let late = tokio::time::timeout(Duration::from_millis(5), query).await;
            assert!(late.is_err());
        }
        // This waits until the connection is back.
        assert_eq!(ids(&database, "SELECT id FROM t WHERE id = 3").await, [3]);
        statement.reset().await.unwrap();
        assert_eq!(ids(&database, "SELECT id FROM t WHERE id = 4").await, [4]);
        other
            .execute("DELETE FROM t WHERE id = 3", [])
            .expect("the cancelled cursor holds no lock");
        drop(statement);
        drop(database);

        // Dropped while it is away.
        let database = files.open(0).await;
        let statement = database
            .prepare(slow("SELECT sum(x) FROM n"))
            .await
            .unwrap();
        let query = statement.execute(Vec::new());
        assert!(
            tokio::time::timeout(Duration::from_millis(5), query)
                .await
                .is_err()
        );
        drop(statement);
        drop(database);
        assert_eq!(
            ids(&files.open(0).await, "SELECT count(*) FROM t").await,
            [99]
        );
    });
}

#[test]
fn a_transaction_continues_on_every_thread() {
    block_on(async {
        let files = Files::new();
        let other = files.numbered("DELETE");
        let database = files.open(0).await;
        database.exec("BEGIN".into()).await.unwrap();
        for id in 101..=110 {
            let sql = format!("INSERT INTO t VALUES ({id}, 'new')");
            assert_eq!(database.exec(sql).await.unwrap(), 1);
        }
        assert_eq!(database.last_id().await.unwrap(), 110);
        assert_eq!(ids(&database, &slow("SELECT sum(x) FROM n")).await.len(), 1);
        assert!(database.transaction().await.unwrap());
        assert_eq!(ids(&database, "SELECT count(*) FROM t").await, [110]);
        let count = |connection: &Connection| -> i64 {
            connection
                .query_row("SELECT count(*) FROM t", [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(count(&other), 100);
        database.exec("COMMIT".into()).await.unwrap();
        assert!(!database.transaction().await.unwrap());
        assert_eq!(count(&other), 110);

        database.exec("BEGIN".into()).await.unwrap();
        database.exec("DELETE FROM t".into()).await.unwrap();
        database.exec("ROLLBACK".into()).await.unwrap();
        assert_eq!(count(&other), 110);
    });
}

#[test]
fn a_setting_ends_with_its_connection() {
    block_on(async {
        let files = Files::new();
        files.numbered("DELETE");
        for _ in 0..3 {
            let database = files.open(0).await;
            assert_eq!(ids(&database, "PRAGMA foreign_keys").await, [0]);
            assert_eq!(ids(&database, "PRAGMA cache_size").await, [-2000]);
            database
                .exec("PRAGMA foreign_keys = 1".into())
                .await
                .unwrap();
            database
                .exec("PRAGMA cache_size = 50".into())
                .await
                .unwrap();
            assert_eq!(ids(&database, "PRAGMA foreign_keys").await, [1]);
            assert_eq!(ids(&database, "SELECT id FROM t WHERE id = 1").await, [1]);
        }
        // The same setting again, after other ones in between.
        for value in [1, 0, 1] {
            let database = files.open(0).await;
            let sql = format!("PRAGMA foreign_keys = {value}");
            database.exec(sql).await.unwrap();
            assert_eq!(ids(&database, "PRAGMA foreign_keys").await, [value]);
        }
    });
}

#[test]
fn a_statement_keeps_the_values_that_it_is_not_given() {
    block_on(async {
        let database = Database::open(":memory:".into(), OPEN, 0).await.unwrap();
        let statement = database.prepare("SELECT ?, ?, ?".into()).await.unwrap();
        let text = |row: Option<Vec<Cell>>| format!("{:?}", row.unwrap());
        let run = async |values| text(statement.execute(values).await.unwrap().first);
        assert_eq!(run(Vec::new()).await, "[Null, Null, Null]");
        let two = vec![(1, Cell::Integer(1)), (3, Cell::Text(b"c".to_vec()))];
        assert_eq!(run(two).await, "[Integer(1), Null, Text([99])]");
        let one = vec![(2, Cell::Blob(vec![0, 255]))];
        assert_eq!(run(one).await, "[Integer(1), Blob([0, 255]), Text([99])]");
        assert_eq!(
            run(Vec::new()).await,
            "[Integer(1), Blob([0, 255]), Text([99])]"
        );
        let last = vec![(3, Cell::Null), (1, Cell::Text(Vec::new()))];
        assert_eq!(run(last).await, "[Text([]), Blob([0, 255]), Null]");
        let outside = statement.execute(vec![(4, Cell::Null)]).await;
        assert_eq!(outside.unwrap_err().code, 25);
        statement.clear().await.unwrap();
        assert_eq!(run(Vec::new()).await, "[Null, Null, Null]");
    });
}

/// More than SQLite keeps in memory until the commit.
#[test]
fn a_large_transaction_keeps_all_its_changes() {
    for journal in ["WAL", "DELETE"] {
        block_on(async {
            let files = Files::new();
            let other = files.numbered(journal);
            let database = files.open(0).await;
            database.exec("BEGIN".into()).await.unwrap();
            let long = Cell::Text(vec![b'x'; 400]);
            let insert = "INSERT INTO t VALUES (?, ?)".into();
            let insert = database.prepare(insert).await.unwrap();
            for id in 101..=8000 {
                let values = vec![(1, Cell::Integer(id)), (2, long.clone())];
                assert_eq!(insert.execute(values).await.unwrap().changes, 1);
            }
            let update = "UPDATE t SET a = ? WHERE id = ?".into();
            let update = database.prepare(update).await.unwrap();
            for step in 0..4000 {
                let id = step * 7919 % 8000 + 1;
                let values = vec![(1, Cell::Integer(step)), (2, Cell::Integer(id))];
                assert_eq!(update.execute(values).await.unwrap().changes, 1);
            }
            let sums = "SELECT count(*) FROM t UNION ALL \
                        SELECT sum(length(a) = 400) FROM t UNION ALL \
                        SELECT count(*) FROM t WHERE length(a) < 5";
            let expected = ids(&database, sums).await;
            assert_eq!(expected[0], 8000);
            assert_eq!(expected.iter().skip(1).sum::<i64>(), 8000, "{expected:?}");
            database.exec("COMMIT".into()).await.unwrap();
            assert_eq!(ids(&database, sums).await, expected);
            let whole: String = other
                .query_row("PRAGMA integrity_check", [], |row| row.get(0))
                .unwrap();
            assert_eq!(whole, "ok");
        });
    }
}

#[test]
fn many_quick_statements_leave_the_thread_to_others() {
    block_on(async {
        let files = Files::new();
        files.numbered("DELETE");
        let database = files.open(0).await;
        // The form without a future stops as well, and `exec` then gives way.
        assert!((0..2000).any(|_| database.try_exec("SELECT 1").is_none()));
        let quick = database.prepare("SELECT a FROM t".into()).await.unwrap();
        let busy = database
            .prepare(
                "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 300) \
                 SELECT sum(x) FROM n"
                    .into(),
            )
            .await
            .unwrap();
        for (statement, times) in [(&quick, 20_000), (&busy, 3000)] {
            let ((), pause, took) = longest_pause(async {
                for _ in 0..times {
                    statement.execute(Vec::new()).await.unwrap();
                }
            })
            .await;
            assert!(pause * 4 < took, "{pause:?} of {took:?}");
        }
    });
}

/// While a cursor that did not look at the schema is open, SQLite keeps the
/// schema from before another process changed it, and refuses other queries.
#[test]
fn an_old_schema_lasts_as_long_as_its_cursor() {
    const COUNT: &str = "SELECT count(*) FROM t";
    let cursors = [
        "PRAGMA user_version",
        "PRAGMA application_id",
        "PRAGMA schema_version",
        "PRAGMA journal_mode",
        "PRAGMA encoding",
        "PRAGMA page_count",
        "PRAGMA table_info(t)",
        "PRAGMA table_list",
        "PRAGMA foreign_keys",
        "SELECT id FROM t",
        "SELECT 1 UNION ALL SELECT 2",
    ];
    let plain = |connection: &Connection, sql: &str| {
        let answer = connection.query_row(sql, [], |row| row.get::<_, i64>(0));
        answer.map_err(|error| error.sqlite_error().unwrap().extended_code.get() & 0xff)
    };
    let mut refused = 0;
    for journal in ["DELETE", "WAL"] {
        let set = format!("PRAGMA journal_mode = {journal}");
        for cursor in cursors.iter().copied().chain([set.as_str()]) {
            let expected = {
                let files = Files::new();
                let other = files.numbered(journal);
                let connection = files.other();
                let mut answers = vec![plain(&connection, COUNT)];
                other.execute_batch("CREATE TABLE more (a)").unwrap();
                let mut open = connection.prepare(cursor).unwrap();
                let mut rows = open.raw_query();
                rows.next().unwrap().unwrap();
                for sql in [COUNT, "PRAGMA foreign_keys", COUNT] {
                    answers.push(plain(&connection, sql));
                }
                drop(rows);
                answers.push(plain(&connection, COUNT));
                answers
            };
            let found = block_on(async {
                let files = Files::new();
                let other = files.numbered(journal);
                let database = files.open(0).await;
                let ask = async |sql: &str| {
                    let answer = async {
                        let statement = database.prepare(sql.into()).await?;
                        Ok(id(&statement.execute(Vec::new()).await?.first.unwrap()))
                    };
                    let answer: Result<_, phera_sqlite::Error> = answer.await;
                    answer.map_err(|error| error.code & 0xff)
                };
                let mut answers = vec![ask(COUNT).await];
                other.execute_batch("CREATE TABLE more (a)").unwrap();
                let open = database.prepare(cursor.into()).await.unwrap();
                open.execute(Vec::new()).await.unwrap();
                for sql in [COUNT, "PRAGMA foreign_keys", COUNT] {
                    answers.push(ask(sql).await);
                }
                drop(open);
                answers.push(ask(COUNT).await);
                answers
            });
            assert_eq!(found, expected, "{journal} {cursor}");
            refused += usize::from(expected[1] == Err(17));
        }
    }
    assert!(refused >= 8, "{refused}");
}

/// `$pdo = null; copy('app.db', 'backup.db')`: the last connection copied the
/// log into the file and gave up its locks, wherever it was.
#[test]
fn a_connection_that_goes_away_has_closed_its_file() {
    let files = Files::new();
    drop(files.numbered("WAL"));
    block_on(async {
        for round in 0..60 {
            let database = files.open(0).await;
            database
                .exec(format!("INSERT INTO t (a) VALUES ('{round}')"))
                .await
                .unwrap();
            if round % 3 > 0 {
                let statement = on_a_thread(&database).await;
                if round % 3 > 1 {
                    statement.stop().await;
                }
            }
            drop(database);
            let log = files.path() + "-wal";
            assert!(!std::path::Path::new(&log).exists(), "round {round}");
            let other = files.other();
            let count: i64 = other
                .query_row("SELECT count(*) FROM t", [], |row| row.get(0))
                .unwrap();
            assert_eq!(count, 101 + round);
        }
    });
}

/// Another process can write as soon as a cursor is closed, also if that is
/// on a thread.
#[test]
fn a_closed_cursor_has_no_lock() {
    let files = Files::new();
    let other = files.numbered("DELETE");
    block_on(async {
        let database = files.open(0).await;
        for round in 0..60 {
            let statement = on_a_thread(&database).await;
            assert!(other.execute_batch("VACUUM").is_err(), "it reads");
            match round % 3 {
                0 => statement.stop().await,
                1 => statement.reset().await.unwrap(),
                _ => {}
            }
            drop(statement);
            other.execute_batch("VACUUM").unwrap();
        }
    });
}

/// A cursor of a query that took its connection to a thread.
async fn on_a_thread(database: &Database) -> phera_sqlite::Statement {
    let sql = "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 200000)
        SELECT id FROM t WHERE (SELECT count(*) FROM n) > 0";
    let statement = database.prepare(sql.into()).await.unwrap();
    statement.execute(Vec::new()).await.unwrap();
    assert!(database.try_last_id().is_none(), "the connection is here");
    statement
}
