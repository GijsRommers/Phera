//! What a script changed about its connection, as statements that make the
//! same changes on another connection to the same file:
//!
//! ```php
//! $pdo = new PDO('sqlite:/srv/app.db');
//! $pdo->prepare('PRAGMA foreign_keys = 1')->execute();
//! Phera\snapshot();       // each request: PRAGMA foreign_keys = 1
//! ```
//!
//! The connection is asked for its state, and its statements are not read:
//! however a setting was made, and whatever undid it since, SQLite knows how
//! it stands. A setting is repeated if a new connection to the same file
//! has another value for it. So what the file itself keeps (`user_version`,
//! a write-ahead log) is not repeated, and neither is anything that a
//! statement did or only read.

use rusqlite::Connection;
use rusqlite::types::Value;

use crate::connection::Opening;
use crate::{Database, Error};

/// The settings of a connection, in the order in which they are repeated. A
/// pragma that is neither here nor in the test's list of the others fails
/// that test.
const CONNECTION: &[&str] = &[
    "analysis_limit",
    "automatic_index",
    "busy_timeout",
    "cell_size_check",
    "checkpoint_fullfsync",
    "count_changes",
    "empty_result_callbacks",
    "foreign_keys",
    "full_column_names",
    "fullfsync",
    "ignore_check_constraints",
    "legacy_alter_table",
    // For databases that are attached later. `SCHEMA` has it as well.
    "mmap_size",
    "read_uncommitted",
    "recursive_triggers",
    "reverse_unordered_selects",
    "short_column_names",
    "temp_store",
    "threads",
    "trusted_schema",
    "wal_autocheckpoint",
];

/// The settings that each attached database has for itself. The first three
/// belong to the file, once it has one table.
const SCHEMA: &[&str] = &[
    "encoding",
    "page_size",
    "auto_vacuum",
    "cache_size",
    // Never less than cache_size, so it follows that.
    "cache_spill",
    "journal_mode",
    "journal_size_limit",
    "max_page_count",
    "mmap_size",
    "secure_delete",
    "synchronous",
];

/// The settings that would change or stop the statements after them.
const LAST: &[&str] = &["writable_schema", "query_only"];

/// Lasts until the next statement that reads or writes a table.
const DEFERRED: &str = "defer_foreign_keys";

impl Database {
    /// The statements that give a new connection, opened as this one was
    /// with `opening`, this one's state; or why there are none.
    ///
    /// Waits on the calling thread. It is for the boot of a worker, which
    /// serves nothing meanwhile.
    pub fn session(&self, opening: Opening) -> Result<Vec<String>, String> {
        let files = self.files().map_err(|_| "it is closed".to_owned())?;
        self.wait(move |connection| changes(connection, &opening, &files.attached_uris()))
            .unwrap_or_else(|closed| Err(closed.into()))
            .map_err(|refusal| match refusal {
                Refusal::State(reason) => reason,
                Refusal::Sqlite(error) => {
                    format!("its settings cannot be read: {}", error.message)
                }
            })
    }
}

enum Refusal {
    State(String),
    Sqlite(Error),
}

impl From<rusqlite::Error> for Refusal {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error.into())
    }
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        Self::Sqlite(error)
    }
}

fn refuse<T>(reason: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal::State(reason.into()))
}

struct Attached {
    name: String,
    file: String,
}

fn changes(
    connection: &Connection,
    opening: &Opening,
    uris: &[String],
) -> Result<Vec<String>, Refusal> {
    if !connection.is_autocommit() {
        return refuse("a transaction is open on it");
    }
    // The reading below ends it.
    let deferred = read(connection, DEFERRED)? == Some(Value::Integer(1));
    let databases = databases(connection)?;
    let mut copy = Copy {
        connection: opening.open()?,
        statements: Vec::new(),
    };
    let mut schemas = Vec::with_capacity(databases.len());
    for database in &databases {
        match database.name.as_str() {
            "main" => {}
            // It is listed once something used it.
            "temp" => {
                let tables: i64 =
                    connection.query_row("SELECT count(*) FROM temp.sqlite_schema", [], |row| {
                        row.get(0)
                    })?;
                if tables != 0 {
                    return refuse("it has a temporary table, view or trigger");
                }
                continue;
            }
            name if database.file.is_empty() => {
                return refuse(format!(
                    "the attached database \"{name}\" lives only in this connection"
                ));
            }
            name => {
                copy.attach(database, uris)?;
                if copy.connection.is_readonly(name)? != connection.is_readonly(name)? {
                    return refuse(format!(
                        "the attached database \"{name}\" cannot be attached in the same way"
                    ));
                }
            }
        }
        let schema = identifier(&database.name);
        if read(connection, &format!("{schema}.locking_mode"))?
            == Some(Value::Text("exclusive".into()))
        {
            return refuse("it locks its database for every other connection (locking_mode)");
        }
        schemas.push(schema);
    }
    for pragma in CONNECTION {
        copy.repeat(connection, pragma)?;
    }
    for schema in &schemas {
        for pragma in SCHEMA {
            copy.repeat(connection, &format!("{schema}.{pragma}"))?;
        }
    }
    copy.repeat_like(connection)?;
    for pragma in LAST {
        copy.repeat(connection, pragma)?;
    }
    if deferred {
        let statement = format!("PRAGMA {DEFERRED} = 1");
        connection.execute_batch(&statement)?;
        copy.set(statement)?;
    }
    Ok(copy.statements)
}

/// A new connection to the same file, to which every change is made as soon
/// as it is found: `cache_spill` follows `cache_size`.
struct Copy {
    connection: Connection,
    statements: Vec<String>,
}

impl Copy {
    fn set(&mut self, statement: String) -> Result<(), Refusal> {
        self.connection.execute_batch(&statement)?;
        self.statements.push(statement);
        Ok(())
    }

    fn repeat(&mut self, connection: &Connection, pragma: &str) -> Result<(), Refusal> {
        let value = read(connection, pragma)?;
        let before = read(&self.connection, pragma)?;
        if value == before {
            return Ok(());
        }
        let text = match &value {
            // SQLite reads any other number than 0 as "on".
            Some(Value::Integer(2)) if pragma.ends_with("secure_delete") => "fast".into(),
            Some(Value::Integer(value)) => value.to_string(),
            Some(Value::Text(text)) => literal(text),
            _ => return refuse(format!("its setting {pragma} cannot be repeated")),
        };
        // Only the file can have a write-ahead log. Both connections read
        // that from the file, one of them before it changed.
        let wal = Some(Value::Text("wal".into()));
        if pragma.ends_with("journal_mode") && (value == wal || before == wal) {
            return Ok(());
        }
        self.set(format!("PRAGMA {pragma} = {text}"))?;
        if read(&self.connection, pragma)? != value {
            return refuse(format!("its setting {pragma} cannot be repeated"));
        }
        Ok(())
    }

    /// `PRAGMA case_sensitive_like` has no value to read.
    fn repeat_like(&mut self, connection: &Connection) -> Result<(), Refusal> {
        let sensitive = |connection: &Connection| {
            connection.query_row("SELECT 'a' NOT LIKE 'A'", [], |row| row.get::<_, bool>(0))
        };
        let value = sensitive(connection)?;
        if value != sensitive(&self.connection)? {
            self.set(format!("PRAGMA case_sensitive_like = {}", u8::from(value)))?;
        }
        Ok(())
    }

    /// Attaches the file under its path, or under the URI it was attached
    /// with, since `?mode=ro` or `?immutable=1` cannot be read back.
    fn attach(&mut self, database: &Attached, uris: &[String]) -> Result<(), Refusal> {
        let mut names = Vec::new();
        for uri in uris {
            // Which file a URI names is for SQLite to say. One that no
            // longer opens is not attached now either.
            let attached = self
                .connection
                .execute_batch(&format!("ATTACH {} AS phera_uri", literal(uri)));
            if attached.is_err() {
                continue;
            }
            let same = databases(&self.connection)?
                .iter()
                .any(|other| other.name == "phera_uri" && other.file == database.file);
            self.connection.execute_batch("DETACH phera_uri")?;
            if same {
                names.push(uri.as_str());
            }
        }
        let name = match names[..] {
            [] => &database.file,
            [name] => name,
            _ => {
                return refuse(format!(
                    "the file of the attached database \"{}\" was attached with several URIs",
                    database.name
                ));
            }
        };
        self.set(format!(
            "ATTACH {} AS {}",
            literal(name),
            identifier(&database.name)
        ))
    }
}

fn databases(connection: &Connection) -> Result<Vec<Attached>, Refusal> {
    let mut statement = connection.prepare("PRAGMA database_list")?;
    let rows = statement.query_map([], |row| {
        Ok(Attached {
            name: row.get(1)?,
            file: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The value of `foreign_keys` or `"other".cache_size`.
fn read(connection: &Connection, pragma: &str) -> Result<Option<Value>, Refusal> {
    let mut statement = connection.prepare(&format!("PRAGMA {pragma}"))?;
    let mut rows = statement.query([])?;
    Ok(match rows.next()? {
        Some(row) => Some(row.get(0)?),
        None => None,
    })
}

fn identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn literal(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

#[cfg(test)]
mod tests;
