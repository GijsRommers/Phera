//! What a text asks of its connection, which decides where it can run:
//!
//! ```sql
//! SELECT name FROM users WHERE id = ?   -- on the PHP worker, within a budget
//! PRAGMA foreign_keys = 1               -- on the PHP worker, if it changes something
//! ALTER TABLE users ADD COLUMN age      -- on a thread
//! ```

use crate::shape::PURE;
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
    /// A pragma that tells a setting as it was when SQLite compiled it, or
    /// does not look whether the schema is still the one that SQLite knows.
    Told,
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
    /// Whether SQLite does the work of such a statement, or a part of it,
    /// when it compiles it:
    ///
    /// ```php
    /// $s = $pdo->prepare('PRAGMA cache_size = 77'); // it is 77 now
    /// $pdo->exec('PRAGMA cache_size = 88');
    /// $s->execute();                                // it stays 88
    /// $pdo->exec('ANALYZE');                        // $s is compiled again
    /// $s->execute();                                // it is 77
    /// ```
    ///
    /// Only the statement that `prepare()` compiled can do the same.
    pub fn works_early(&self) -> bool {
        matches!(
            self,
            Self::Setting(_) | Self::Timeout | Self::Told | Self::Pragma
        )
    }

    /// Whether SQLite surely needs the schema to compile such a statement.
    pub fn reads_schema(&self) -> bool {
        match self {
            Self::Setting(setting) => matches!(setting.name, "synchronous" | "cache_size"),
            Self::Begin | Self::End | Self::Timeout | Self::Told | Self::Pragma => false,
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

impl Setting {
    /// Whether SQLite compiles every statement again after it.
    pub fn expires(&self) -> bool {
        matches!(self.name, "foreign_keys" | "recursive_triggers")
    }

    /// What SQLite answers when it is asked for the setting afterwards, if
    /// that is certain.
    pub fn number(&self) -> Option<i64> {
        let value = self.value.as_str();
        match (self.name, value) {
            ("cache_size", _) => value.parse::<i32>().ok().map(i64::from),
            ("temp_store", "file") => Some(1),
            ("temp_store", "memory") => Some(2),
            ("temp_store", "0" | "1" | "2") => value.parse().ok(),
            ("temp_store", _) => None,
            (_, "0" | "off" | "no" | "false") => Some(0),
            (_, "1" | "on" | "yes" | "true") => Some(1),
            ("synchronous", "2" | "full") => Some(2),
            ("synchronous", "3" | "extra") => Some(3),
            ("synchronous", "normal") => Some(1),
            _ => None,
        }
    }
}

/// The settings that SQLite applies while it compiles them, without a row.
pub(crate) const APPLIED: &[&str] = &[
    "foreign_keys",
    "recursive_triggers",
    "synchronous",
    "cache_size",
    "temp_store",
];

/// The pragmas that tell what they found when they were compiled, and those
/// that read a number of the file without a look at its schema. While such a
/// cursor is open, SQLite keeps an old schema, and other statements fail. A
/// cursor that moves to a thread would end that.
const TOLD: &[&str] = &[
    "application_id",
    "cache_size",
    "foreign_keys",
    "journal_mode",
    "page_size",
    "recursive_triggers",
    "schema_version",
    "synchronous",
    "user_version",
];

/// The other pragmas that read a table of the schema or one number.
const INSPECTING: &[&str] = &[
    "encoding",
    "foreign_key_list",
    "index_info",
    "index_list",
    "index_xinfo",
    "page_count",
    "table_info",
    "table_list",
    "table_xinfo",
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
    /// The same for the pages of a file and the lists of a pragma.
    pub lists: bool,
    /// Whether it can ask how many rows the last statement changed.
    pub asks_changes: bool,
    /// Whether it can call a function that is not in `shape::PURE`. One in a
    /// view does not show here.
    pub calls: bool,
    pub has_from: bool,
}

/// The words that can stand before a parenthesis without a call.
const BEFORE_LIST: &[&str] = &[
    "all",
    "and",
    "as",
    "between",
    "by",
    "case",
    "distinct",
    "else",
    "except",
    "exists",
    "from",
    "having",
    "in",
    "intersect",
    "is",
    "join",
    "limit",
    "not",
    "offset",
    "on",
    "or",
    "over",
    "select",
    "then",
    "union",
    "using",
    "values",
    "when",
    "where",
];

/// Whether what stands before a parenthesis can be the name of a function
/// that depends on more than its arguments. After a quote or a comment it can.
fn calls(before: &[u8]) -> bool {
    let before = before.trim_ascii_end();
    let length = before
        .iter()
        .rev()
        .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_')
        .count();
    let word = &before[before.len() - length..];
    if word.is_empty() {
        return !matches!(
            before.last(),
            None | Some(b'(' | b',' | b'=' | b'<' | b'>' | b'+' | b'-' | b'*' | b'|' | b'%')
        );
    }
    let mut lower = [0; 24];
    let Some(lower) = lower.get_mut(..word.len()) else {
        return true;
    };
    lower.copy_from_slice(word);
    lower.make_ascii_lowercase();
    let known = |names: &[&str]| {
        names
            .binary_search_by(|name| name.as_bytes().cmp(lower))
            .is_ok()
    };
    !known(BEFORE_LIST) && !known(PURE)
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
        lists: false,
        asks_changes: false,
        calls: false,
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
                b'(' => text.calls = text.calls || calls(&bytes[..place]),
                // The end of a comment can look like a keyword.
                b'-' => text.calls |= starts("--"),
                b'c' => {
                    text.calls |= starts("current_");
                    text.asks_changes |= starts("changes");
                    text.counts |= starts("count")
                        && !bytes.get(place + 5).is_some_and(u8::is_ascii_alphanumeric);
                }
                b'd' => text.lists |= starts("dbstat"),
                b'f' => text.has_from |= starts("from"),
                b'p' => text.lists |= starts("pragma_"),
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
        } else if known(TOLD).is_some() {
            Some(Class::Told)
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
            ("PRAGMA foreign_keys", Class::Told),
            ("PRAGMA table_list", Class::Inspect),
            ("PRAGMA cache_size;", Class::Told),
            ("PRAGMA user_version", Class::Told),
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
        let text = read("SELECT COUNT(*) FROM dbstat WHERE Changes() > 0");
        assert!(text.counts && text.lists && text.asks_changes && text.has_from && text.whole);
        let text = read("SELECT name AS country");
        assert!(!text.counts && !text.lists && !text.asks_changes && !text.has_from);
        for (sql, calls) in [
            (
                "SELECT * FROM t WHERE a = (1) AND b IN (1, 2) OR (c) = - (2)",
                false,
            ),
            (
                "SELECT COUNT(*), max (a) FROM t WHERE name LIKE 'a%'",
                false,
            ),
            ("VALUES (1), (2)", false),
            ("SELECT Random () FROM t", true),
            ("SELECT \"random\"() FROM t", true),
            ("SELECT [random] () FROM t", true),
            ("SELECT random/* in */() FROM t", true),
            ("SELECT random -- in\n () FROM t", true),
            ("SELECT date(a) FROM t", true),
            ("SELECT current_time FROM t", true),
            ("SELECT a_name_that_is_longer_than_that(a) FROM t", true),
        ] {
            assert_eq!(read(sql).calls, calls, "{sql}");
        }
        assert!(BEFORE_LIST.is_sorted());
        for (sql, whole) in [
            ("SELECT 1", true),
            ("SELECT ';' ; \n", true),
            ("SELECT 1; SELECT 2", false),
            ("SELECT 1; -- done", false),
        ] {
            assert_eq!(read(sql).whole, whole, "{sql}");
        }
    }

    #[test]
    fn a_setting_is_known_as_sqlite_reads_it() {
        let connection = rusqlite::Connection::open_in_memory().unwrap();
        for name in APPLIED.iter().copied() {
            for value in [
                "0", "1", "2", "3", "7", "256", "-1", "-2000", "on", "off", "yes", "no", "true",
                "false", "normal", "full", "extra", "memory", "file", "default", "other",
            ] {
                let setting = Setting {
                    name,
                    value: value.into(),
                };
                let Some(number) = setting.number() else {
                    continue;
                };
                connection
                    .execute_batch(&format!("PRAGMA {name} = {value}"))
                    .unwrap();
                let now: i64 = connection
                    .query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
                    .unwrap();
                assert_eq!(number, now, "{name} = {value}");
            }
        }
    }
}
