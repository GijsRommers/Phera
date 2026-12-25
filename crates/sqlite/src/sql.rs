//! What a text asks of its connection, which decides where it can run:
//!
//! ```sql
//! SELECT name FROM users WHERE id = ?   -- on the PHP worker, within a budget
//! PRAGMA foreign_keys = 1               -- on the PHP worker, once per connection
//! ALTER TABLE users ADD COLUMN age      -- on a thread
//! ```

use crate::tokens::{Kind, first_statement_end, tokens};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    /// Only reads tables.
    Read,
    /// `INSERT`, `REPLACE`, `UPDATE` or `DELETE`.
    Write,
    Begin,
    /// `COMMIT`, `ROLLBACK` and savepoints: cheap until something was written.
    End,
    /// A pragma that changes this connection and nothing else.
    Setting(Setting),
    /// `PRAGMA busy_timeout`, which the worker keeps for itself.
    Timeout,
    /// `PRAGMA journal_mode = wal`, cheap if the file has it already.
    Journal(String),
    /// A pragma that only reads.
    Inspect,
    /// Another pragma. SQLite runs some of them while it compiles them.
    Pragma,
    /// Schema changes, `ATTACH`, `VACUUM` and what is not recognised.
    Other,
}

impl Class {
    /// Whether SQLite surely needs the schema to compile such a statement.
    pub fn reads_schema(&self) -> bool {
        match self {
            Self::Setting(setting) => matches!(setting.name, "synchronous" | "cache_size"),
            Self::Begin | Self::End | Self::Timeout | Self::Pragma => false,
            Self::Read | Self::Write | Self::Journal(_) | Self::Inspect | Self::Other => true,
        }
    }
}

/// Whether `BEGIN` leaves the file alone until the next statement.
pub(crate) fn begins_later(sql: &str) -> bool {
    !tokens(sql).any(|token| token.is_word(sql, "immediate") || token.is_word(sql, "exclusive"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Setting {
    pub name: &'static str,
    pub value: String,
}

/// The settings that SQLite applies while it compiles them, without a row.
pub(crate) const APPLIED: &[&str] = &[
    "foreign_keys",
    "recursive_triggers",
    "synchronous",
    "cache_size",
    "temp_store",
];

/// The pragmas that read a table of the schema or one number.
const INSPECTING: &[&str] = &[
    "application_id",
    "cache_size",
    "encoding",
    "foreign_key_list",
    "foreign_keys",
    "index_info",
    "index_list",
    "index_xinfo",
    "journal_mode",
    "page_count",
    "page_size",
    "recursive_triggers",
    "schema_version",
    "synchronous",
    "table_info",
    "table_list",
    "table_xinfo",
    "user_version",
];

/// Those that take the name of a table or index.
const DESCRIBING: &[&str] = &[
    "foreign_key_list",
    "index_info",
    "index_list",
    "index_xinfo",
    "table_info",
    "table_xinfo",
];

/// What the text tells before SQLite compiled it.
#[derive(Debug)]
pub(crate) struct Text {
    /// Of the first statement.
    pub class: Class,
    /// Whether nothing but spaces and semicolons follows that statement.
    pub whole: bool,
    /// Whether one step can be long without SQLite counting instructions:
    /// `count(*)` visits every page of a table.
    pub counts: bool,
    /// Whether it can give other rows when it runs again: `random()`, or
    /// asks how many rows the last statement changed: `changes()`.
    pub unsteady: bool,
    pub has_from: bool,
}

pub(crate) fn read(sql: &str) -> Text {
    let bytes = sql.as_bytes();
    let whole = match bytes.iter().position(|byte| *byte == b';') {
        None => true,
        Some(place) if place + 1 == bytes.len() => true,
        Some(_) => sql[first_statement_end(sql)..]
            .bytes()
            .all(|byte| byte == b';' || byte.is_ascii_whitespace()),
    };
    // Few texts start with a comment or a semicolon.
    let start = match bytes.first() {
        Some(byte) if byte.is_ascii_alphabetic() => 0,
        _ => tokens(sql)
            .find(|token| token.kind != Kind::Semicolon)
            .map_or(sql.len(), |token| token.start),
    };
    let mut text = Text {
        class: class(&sql[start..]),
        whole: whole && !sql[..start].contains(';'),
        counts: false,
        unsteady: false,
        has_from: false,
    };
    if matches!(text.class, Class::Read | Class::Write) {
        for (place, byte) in bytes.iter().enumerate() {
            let starts = |word: &str| {
                bytes
                    .get(place..place + word.len())
                    .is_some_and(|part| part.eq_ignore_ascii_case(word.as_bytes()))
            };
            match byte | 0x20 {
                b'c' => {
                    text.unsteady |= starts("changes");
                    text.counts |= starts("count")
                        && !bytes.get(place + 5).is_some_and(u8::is_ascii_alphanumeric);
                }
                b'd' => text.unsteady |= starts("dbstat"),
                b'f' => text.has_from |= starts("from"),
                b'p' => text.unsteady |= starts("pragma_"),
                b'r' => text.unsteady |= starts("random"),
                _ => {}
            }
        }
    }
    text
}

fn class(sql: &str) -> Class {
    let length = sql
        .bytes()
        .position(|byte| !byte.is_ascii_alphabetic())
        .unwrap_or(sql.len());
    let first = &sql[..length];
    let is = |words: &[&str]| words.iter().any(|word| first.eq_ignore_ascii_case(word));
    if is(&["SELECT", "WITH", "VALUES"]) {
        Class::Read
    } else if is(&["INSERT", "UPDATE", "DELETE", "REPLACE"]) {
        Class::Write
    } else if is(&["BEGIN"]) {
        Class::Begin
    } else if is(&["COMMIT", "END", "ROLLBACK", "SAVEPOINT", "RELEASE"]) {
        Class::End
    } else if is(&["PRAGMA"]) {
        pragma(sql).unwrap_or(Class::Pragma)
    } else {
        Class::Other
    }
}

/// `PRAGMA name`, `PRAGMA name = value`, `PRAGMA name(value)`, of the main
/// database.
fn pragma(sql: &str) -> Option<Class> {
    let mut rest = tokens(sql).skip(1);
    let name = rest.next().filter(|token| token.kind == Kind::Word)?;
    let known = |names: &'static [&'static str]| {
        names.iter().copied().find(|known| name.is_word(sql, known))
    };
    let is_timeout = name.is_word(sql, "busy_timeout");
    let Some(next) = rest.next().filter(|token| token.kind != Kind::Semicolon) else {
        return if is_timeout {
            Some(Class::Timeout)
        } else {
            known(INSPECTING).map(|_| Class::Inspect)
        };
    };
    let assigns = &sql[next.start..next.end] == "=";
    if !assigns && next.kind != Kind::Open {
        return None;
    }
    if !assigns && known(DESCRIBING).is_some() {
        return Some(Class::Inspect);
    }
    let after = sql[next.end..].trim_end_matches(';').trim();
    let value = if assigns {
        after
    } else {
        after.strip_suffix(')')?.trim()
    };
    // One word or number: anything else is for SQLite to read.
    let plain = !value.is_empty()
        && value
            .bytes()
            .enumerate()
            .all(|(place, byte)| byte.is_ascii_alphanumeric() || place == 0 && byte == b'-');
    let value = plain.then(|| value.to_ascii_lowercase())?;
    if is_timeout {
        Some(Class::Timeout)
    } else if name.is_word(sql, "journal_mode") {
        Some(Class::Journal(value))
    } else {
        known(APPLIED).map(|name| Class::Setting(Setting { name, value }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_classified_by_its_first_word() {
        let setting = |name, value: &str| {
            Class::Setting(Setting {
                name,
                value: value.into(),
            })
        };
        for (sql, class) in [
            ("select 1", Class::Read),
            ("SELECT 1;", Class::Read),
            ("\n  SELECT 1\n", Class::Read),
            ("/* a */ WITH a AS (SELECT 1) SELECT * FROM a", Class::Read),
            ("INSERT INTO t VALUES (';')", Class::Write),
            ("\n  INSERT INTO t VALUES (1)\n", Class::Write),
            ("INSERT INTO t VALUES (1)", Class::Write),
            ("begin immediate", Class::Begin),
            ("ROLLBACK TO a", Class::End),
            ("PRAGMA foreign_keys = ON;", setting("foreign_keys", "on")),
            ("pragma busy_timeout(5000)", Class::Timeout),
            ("PRAGMA journal_mode = WAL", Class::Journal("wal".into())),
            ("PRAGMA cache_size=-2000", setting("cache_size", "-2000")),
            ("PRAGMA foreign_keys", Class::Inspect),
            ("PRAGMA table_info(\"users\")", Class::Inspect),
            ("PRAGMA user_version = 3", Class::Pragma),
            ("PRAGMA main.foreign_keys = 1", Class::Pragma),
            ("PRAGMA foreign_keys = 'a b'", Class::Pragma),
            ("PRAGMA wal_checkpoint", Class::Pragma),
            ("CREATE TABLE t(a)", Class::Other),
            ("SELECTED", Class::Other),
            ("", Class::Other),
        ] {
            assert_eq!(read(sql).class, class, "{sql}");
        }
    }

    #[test]
    fn a_plain_begin_leaves_the_file_alone() {
        assert!(begins_later("BEGIN"));
        assert!(begins_later("begin deferred transaction -- immediate"));
        assert!(!begins_later("BEGIN IMMEDIATE"));
        assert!(!begins_later("begin /* now */ exclusive transaction"));
    }

    #[test]
    fn a_read_tells_what_it_uses() {
        let text = read("SELECT COUNT(*) FROM t ORDER BY Random()");
        assert!(text.counts && text.unsteady && text.has_from && text.whole);
        let text = read("SELECT name AS country");
        assert!(!text.counts && !text.unsteady && !text.has_from);
        for (sql, whole) in [
            ("SELECT 1", true),
            ("SELECT ';' ; \n", true),
            ("SELECT 1; SELECT 2", false),
            ("SELECT 1; -- done", false),
        ] {
            assert_eq!(read(sql).whole, whole, "{sql}");
        }
    }
}
