//! `$pdo->prepare('PRAGMA foreign_keys = 1')->execute()` before the snapshot
//! holds in each request: `Database::session` tells how to repeat it.

use phera_sqlite::{Cell, Database, Opening};
use tempfile::TempDir;

/// Pragmas that do something, or list what is the same everywhere.
const NO_STATE: &[&str] = &[
    "compile_options",
    "data_version",
    "function_list",
    "incremental_vacuum",
    "integrity_check",
    "module_list",
    "optimize",
    "pragma_list",
    "quick_check",
    "shrink_memory",
    "wal_checkpoint",
];

const READ_WRITE_CREATE_URI: i32 = 0x46;

struct Files(TempDir);

impl Files {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn path(&self, name: &str) -> String {
        self.0.path().join(name).to_str().unwrap().to_owned()
    }

    fn opening(&self) -> Opening {
        Opening {
            filename: self.path("main.db"),
            flags: READ_WRITE_CREATE_URI,
            timeout_ms: 1000,
        }
    }

    async fn open(&self) -> Database {
        let Opening {
            filename,
            flags,
            timeout_ms,
        } = self.opening();
        Database::open(filename, flags, timeout_ms).await.unwrap()
    }

    /// The statements that repeat what `sql` did on a new connection.
    async fn session(&self, sql: &str) -> Result<Vec<String>, String> {
        let database = self.open().await;
        for statement in sql.split(';') {
            // As `$pdo->prepare()->execute()`.
            let prepared = database.prepare(statement.trim().into()).await.unwrap();
            prepared.execute(Vec::new()).await.unwrap();
        }
        let session = database.session(self.opening());
        if let Ok(statements) = &session {
            let copy = self.open().await;
            copy.exec(statements.join("; ")).await.unwrap();
            assert_eq!(&copy.session(self.opening()).unwrap(), statements, "{sql}");
            assert_eq!(state(&copy).await, state(&database).await, "{sql}");
        }
        session
    }
}

async fn rows(database: &Database, sql: &str) -> Vec<Vec<String>> {
    let statement = database.prepare(sql.into()).await.unwrap();
    let first = statement.execute(Vec::new()).await.unwrap().first;
    let rows = statement.fetch_all().await.unwrap();
    first
        .iter()
        .chain(&rows)
        .map(|row| row.iter().map(text).collect())
        .collect()
}

/// Everything SQLite has a pragma for.
async fn state(database: &Database) -> String {
    let mut state = String::new();
    // The others end it.
    let first = [vec!["defer_foreign_keys".to_owned()]];
    let names = rows(database, "PRAGMA pragma_list").await;
    for name in first.iter().chain(&names).map(|row| &row[0]) {
        if NO_STATE.contains(&name.as_str()) {
            continue;
        }
        for row in rows(database, &format!("PRAGMA {name}")).await {
            // Listed as soon as something used it.
            if row.get(1).map(String::as_str) != Some("temp") {
                state.push_str(&format!("{name}={}\n", row.join(",")));
            }
        }
    }
    let like = rows(database, "SELECT 'a' LIKE 'A'").await;
    state.push_str(&format!("LIKE={}\n", like[0][0]));
    state
}

fn text(cell: &Cell) -> String {
    match cell {
        Cell::Integer(value) => value.to_string(),
        Cell::Text(value) => String::from_utf8_lossy(value).into_owned(),
        Cell::Null => "null".into(),
        _ => "?".into(),
    }
}

fn block_on(test: impl Future<Output = ()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(test);
}

#[test]
fn settings_are_repeated_as_they_stand() {
    block_on(async {
        let files = Files::new();
        for (sql, expected) in [
            ("PRAGMA foreign_keys = 1", "PRAGMA foreign_keys = 1"),
            ("pragma foreign_keys(on)", "PRAGMA foreign_keys = 1"),
            (
                "PRAGMA foreign_keys = 1; PRAGMA foreign_keys = 0; PRAGMA foreign_keys = yes",
                "PRAGMA foreign_keys = 1",
            ),
            ("PRAGMA foreign_keys = 1; PRAGMA foreign_keys = 0", ""),
            ("PRAGMA busy_timeout = 7", "PRAGMA busy_timeout = 7"),
            ("PRAGMA mmap_size = 4096", "PRAGMA mmap_size = 4096"),
            ("PRAGMA cache_size = 77", "PRAGMA \"main\".cache_size = 77"),
            ("PRAGMA cache_spill = 0", "PRAGMA \"main\".cache_spill = 0"),
            (
                "PRAGMA journal_mode = memory",
                "PRAGMA \"main\".journal_mode = 'memory'",
            ),
            (
                "PRAGMA secure_delete = fast",
                "PRAGMA \"main\".secure_delete = fast",
            ),
            (
                "PRAGMA main.synchronous = OFF",
                "PRAGMA \"main\".synchronous = 0",
            ),
            (
                "PRAGMA max_page_count = 5000",
                "PRAGMA \"main\".max_page_count = 5000",
            ),
            (
                "PRAGMA query_only = 1; PRAGMA temp_store = memory",
                "PRAGMA temp_store = 2; PRAGMA query_only = 1",
            ),
            (
                "PRAGMA case_sensitive_like = 1",
                "PRAGMA case_sensitive_like = 1",
            ),
            (
                "PRAGMA defer_foreign_keys = 1; PRAGMA recursive_triggers = 1",
                "PRAGMA recursive_triggers = 1; PRAGMA defer_foreign_keys = 1",
            ),
        ] {
            let session = files.session(sql).await.unwrap();
            assert_eq!(session.join("; "), expected, "{sql}");
        }
    });
}

#[test]
fn what_only_reads_or_is_in_the_file_is_not_repeated() {
    block_on(async {
        let files = Files::new();
        let sql = "CREATE TABLE a (id INTEGER PRIMARY KEY, name TEXT); \
             INSERT INTO a (name) VALUES ('PRAGMA foreign_keys = 1'); PRAGMA foreign_keys; \
             PRAGMA table_info(a); PRAGMA user_version = 5; PRAGMA application_id = 6; \
             PRAGMA journal_mode = wal; PRAGMA wal_checkpoint(TRUNCATE); PRAGMA optimize; \
             SELECT * FROM a; BEGIN; UPDATE a SET name = 'b'; COMMIT";
        assert!(files.session(sql).await.unwrap().is_empty());
    });
}

#[test]
fn attached_files_come_back_with_their_settings() {
    block_on(async {
        let files = Files::new();
        let other = files.path("it's.db");
        let quoted = other.replace('\'', "''");
        let session = files
            .session(&format!(
                "ATTACH '{quoted}' AS \"o\"\"p\"; PRAGMA \"o\"\"p\".cache_size = 9"
            ))
            .await
            .unwrap();
        assert_eq!(
            session,
            [
                format!("ATTACH '{quoted}' AS \"o\"\"p\""),
                "PRAGMA \"o\"\"p\".cache_size = 9".into()
            ]
        );
        assert!(
            files
                .session(&format!("ATTACH '{quoted}' AS o; DETACH o"))
                .await
                .unwrap()
                .is_empty()
        );

        // A URI's options cannot be read back, so its text is repeated.
        let uri = format!("file:{}?mode=ro", files.path("main.db"));
        let session = files
            .session(&format!("CREATE TABLE a (id); ATTACH '{uri}' AS o"))
            .await
            .unwrap();
        assert_eq!(session, [format!("ATTACH '{uri}' AS \"o\"")]);
    });
}

#[test]
fn what_lives_in_the_connection_is_refused() {
    block_on(async {
        let files = Files::new();
        for (sql, reason) in [
            ("BEGIN", "transaction"),
            ("CREATE TEMP TABLE t (id)", "temporary table"),
            ("CREATE TEMP VIEW v AS SELECT 1", "temporary table"),
            ("ATTACH ':memory:' AS o", "lives only in"),
            ("ATTACH '' AS o", "lives only in"),
            ("PRAGMA locking_mode = exclusive", "locking_mode"),
        ] {
            let refused = files.session(sql).await.unwrap_err();
            assert!(refused.contains(reason), "{sql}: {refused}");
        }
        let undone = "CREATE TEMP TABLE t (id); DROP TABLE t; BEGIN; ROLLBACK";
        files.session(undone).await.unwrap();
    });
}
