//! `chdir('/srv/app'); $db->exec("ATTACH 'other.db' AS other")` attaches
//! `/srv/app/other.db`.
//!
//! `chdir()` changes the request's own directory, while SQLite completes a
//! relative name with the process's. The names in `ATTACH` and `VACUUM INTO`
//! are expressions (`ATTACH ? AS other`), so this puts a function around
//! them, which completes the name when the statement runs:
//!
//! ```sql
//! ATTACH phera_attach('other.db'/*phera*/) AS other
//! ```

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use rusqlite::functions::FunctionFlags;
use rusqlite::types::{Value, ValueRef};

use crate::Error;
use crate::tokens::{Kind, Token, tokens};

/// Stands before the closing parenthesis that `locate` adds.
const MARK: &str = "/*phera*/)";

/// The name to give SQLite for a file name from PHP. Temporary and in-memory
/// databases, which have no path, keep theirs. `uri` tells whether SQLite
/// reads `file:app.db?mode=ro` as a URI. `None` if the name is relative and
/// there is no directory to complete it with.
pub fn absolute(name: &str, directory: Option<&Path>, uri: bool) -> Option<String> {
    if name.is_empty() || name == ":memory:" {
        return Some(name.to_owned());
    }
    // SQLite only knows the scheme in lower case.
    let Some(location) = name.strip_prefix("file:").filter(|_| uri) else {
        if Path::new(name).is_absolute() {
            return Some(name.to_owned());
        }
        return Some(directory?.join(name).to_string_lossy().into_owned());
    };
    let resource = location.split('#').next().unwrap_or_default();
    let (path, query) = resource.split_once('?').unwrap_or((resource, ""));
    let in_memory = path == ":memory:" || query.split('&').any(|option| option == "mode=memory");
    let is_absolute =
        path.starts_with('/') || path.get(..3).is_some_and(|c| c.eq_ignore_ascii_case("%2f"));
    if path.is_empty() || in_memory || is_absolute {
        return Some(name.to_owned());
    }
    let mut absolute = String::from("file:");
    for &byte in directory?.as_os_str().as_encoded_bytes() {
        match byte {
            b'/' | b'.' | b'-' | b'_' => absolute.push(char::from(byte)),
            _ if byte.is_ascii_alphanumeric() => absolute.push(char::from(byte)),
            _ => absolute.push_str(&format!("%{byte:02X}")),
        }
    }
    absolute.push('/');
    absolute.push_str(location);
    Some(absolute)
}

/// Whether `sql` may name a file, so that its database needs the request's
/// directory. Every query asks this, so the usual text, one statement that
/// starts with another letter, needs no tokens.
pub fn names_files(sql: &str) -> bool {
    let other_statement = sql
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_alphabetic() && !matches!(byte | 0x20, b'a' | b'v'));
    let first = !other_statement
        && tokens(sql)
            .find(|token| token.kind != Kind::Semicolon)
            .is_some_and(|token| Word::of(sql, token).is_some());
    first
        || sql
            .split_once(';')
            .is_some_and(|(_, rest)| !rest.trim_ascii().is_empty())
            && sql.as_bytes().windows(6).any(|word| {
                word.eq_ignore_ascii_case(b"ATTACH") || word.eq_ignore_ascii_case(b"VACUUM")
            })
}

/// The two statements that name a file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    Attach,
    Vacuum,
}

impl Word {
    fn of(sql: &str, token: Token) -> Option<Self> {
        let is = |word| token.is_word(sql, word);
        match () {
            () if is("ATTACH") => Some(Self::Attach),
            () if is("VACUUM") => Some(Self::Vacuum),
            () => None,
        }
    }

    fn function(self) -> &'static str {
        match self {
            Self::Attach => "phera_attach",
            Self::Vacuum => "phera_vacuum",
        }
    }
}

/// Text in which `locate` completed the file names.
pub(crate) struct Located {
    pub sql: String,
    /// The first of them.
    first: Name,
}

struct Name {
    word: Word,
    /// Where the expression starts, and what it was, both in PHP's text.
    start: usize,
    expression: String,
    /// The end of the statement in PHP's text, with its semicolon.
    end: usize,
    parameters: bool,
}

impl Located {
    /// `sqlite3_expanded_sql()`'s text of the first statement as PHP wrote
    /// it.
    pub fn expanded(&self, text: &str) -> String {
        let name = &self.first;
        let opening = name.start + name.word.function().len() + 1;
        let (Some(before), Some(inside)) = (text.get(..name.start), text.get(opening..)) else {
            return text.to_owned();
        };
        let Some((expression, after)) = inside.split_once(MARK) else {
            return text.to_owned();
        };
        let expression = if name.parameters {
            expression
        } else {
            &name.expression
        };
        format!("{before}{expression}{after}")
    }

    /// The first statement of PHP's text.
    pub fn source<'s>(&self, sql: &'s str) -> &'s str {
        &sql[..self.first.end]
    }
}

/// Puts `phera_attach()` or `phera_vacuum()` around the file names in `sql`:
/// in its first statement, or in all of them. `None` if there is none, or if
/// SQLite is going to refuse the statement anyway.
fn locate(sql: &str, all: bool) -> Option<Located> {
    let mut text = String::new();
    let mut copied = 0;
    let mut first = None;
    let mut rest = tokens(sql).peekable();
    while let Some(token) = rest.next() {
        if token.kind == Kind::Semicolon {
            continue;
        }
        // One statement, up to its semicolon. A trigger's body has more of
        // them, but no statement in it can start with these words.
        let word = Word::of(sql, token);
        let mut end = token.end;
        let mut statement = Vec::new();
        for token in rest.by_ref() {
            end = token.end;
            if token.kind == Kind::Semicolon {
                break;
            }
            if word.is_some() {
                statement.push(token);
            }
        }
        if let Some(word) = word
            && let Some(expression) = file_expression(sql, word, &statement)
            && let (Some(from), Some(to)) = (expression.first(), expression.last())
        {
            let original = &sql[from.start..to.end];
            text.push_str(&sql[copied..from.start]);
            text.push_str(word.function());
            text.push('(');
            // `ATTACH other AS o` attaches a file with that name: a lone
            // name is a text here, and a column inside a function.
            match (word, expression) {
                (Word::Attach, [token])
                    if let Some(name) = token.identifier(sql)
                        && !token.is_value(sql) =>
                {
                    text.push('\'');
                    text.push_str(&name.replace('\'', "''"));
                    text.push('\'');
                }
                _ => text.push_str(original),
            }
            text.push_str(MARK);
            copied = to.end;
            first.get_or_insert_with(|| Name {
                word,
                start: from.start,
                expression: original.to_owned(),
                end,
                parameters: expression.iter().any(|t| t.kind == Kind::Parameter),
            });
        }
        if !all {
            break;
        }
    }
    let first = first?;
    text.push_str(&sql[copied..]);
    Some(Located { sql: text, first })
}

/// The file name in `ATTACH [DATABASE] expr AS name [KEY key]` or
/// `VACUUM [name] INTO expr`, given what follows the first word.
fn file_expression<'t>(sql: &str, word: Word, statement: &'t [Token]) -> Option<&'t [Token]> {
    let mut depth = 0_usize;
    let mut find = |tokens: &[Token], word| {
        tokens.iter().position(|token| {
            match token.kind {
                Kind::Open => depth += 1,
                Kind::Close => depth = depth.saturating_sub(1),
                _ => {}
            }
            depth == 0 && token.is_word(sql, word)
        })
    };
    let expression = match word {
        Word::Attach => {
            let skipped = usize::from(statement.first()?.is_word(sql, "DATABASE"));
            let statement = &statement[skipped..];
            &statement[..find(statement, "AS")?]
        }
        Word::Vacuum => &statement[find(statement, "INTO")? + 1..],
    };
    (!expression.is_empty()).then_some(expression)
}

/// What a connection needs to complete names while its statements run.
pub(crate) struct Files {
    uri: bool,
    directory: Mutex<Option<PathBuf>>,
    /// The last name completed, and what it was: SQLite's error tells it.
    last: Mutex<Option<(String, String)>>,
    /// The URIs with options that were attached, each once: SQLite tells
    /// only the path of an attached database.
    uris: Mutex<Vec<String>>,
    registered: AtomicBool,
}

impl Files {
    pub fn new(uri: bool) -> Self {
        Self {
            uri,
            directory: Mutex::new(None),
            last: Mutex::new(None),
            uris: Mutex::new(Vec::new()),
            registered: AtomicBool::new(false),
        }
    }

    pub fn set_directory(&self, directory: Option<&Path>) {
        *lock(&self.directory) = directory.map(Path::to_owned);
    }

    pub fn attached_uris(&self) -> Vec<String> {
        lock(&self.uris).clone()
    }

    /// `sql` with its file names completed when it runs, if it has any.
    pub fn locate(
        self: &std::sync::Arc<Self>,
        connection: &rusqlite::Connection,
        sql: &str,
        all: bool,
    ) -> Result<Option<Located>, Error> {
        if !names_files(sql) {
            return Ok(None);
        }
        let Some(located) = locate(sql, all) else {
            return Ok(None);
        };
        if !self.registered.swap(true, Ordering::Relaxed) {
            for word in [Word::Attach, Word::Vacuum] {
                let files = self.clone();
                connection.create_scalar_function(
                    word.function(),
                    1,
                    FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
                    move |context| Ok(files.complete(word, context.get_raw(0))),
                )?;
            }
        }
        Ok(Some(located))
    }

    fn complete(&self, word: Word, name: ValueRef<'_>) -> Value {
        let name = match (word, name) {
            (_, ValueRef::Text(name)) | (Word::Attach, ValueRef::Blob(name)) => {
                String::from_utf8_lossy(name).into_owned()
            }
            (Word::Attach, ValueRef::Integer(name)) => name.to_string(),
            // VACUUM INTO refuses a name that is no text.
            (_, name) => return Value::try_from(name).unwrap_or(Value::Null),
        };
        let completed = absolute(&name, lock(&self.directory).as_deref(), self.uri);
        if word == Word::Attach && self.uri && name.starts_with("file:") && name.contains('?') {
            let uri = completed.as_ref().unwrap_or(&name);
            let mut uris = lock(&self.uris);
            if !uris.contains(uri) {
                uris.push(uri.clone());
            }
        }
        match completed {
            Some(completed) if completed != name => {
                *lock(&self.last) = Some((completed.clone(), name));
                Value::Text(completed)
            }
            _ => Value::Text(name),
        }
    }

    /// An error of a located statement with the name PHP gave.
    pub fn restore(&self, mut error: Error) -> Error {
        if let Some((completed, name)) = &*lock(&self.last) {
            error.message = error.message.replace(completed, name);
        }
        error
    }
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_attach_and_vacuum_name_files() {
        for (sql, expected) in [
            ("ATTACH 'a.db' AS a", true),
            ("  vacuum INTO 'a.db';", true),
            ("/* copy */ Vacuum INTO 'a.db'", true),
            ("\u{feff};; attach 'a.db' AS a", true),
            ("SELECT 1; ATTACH 'a.db' AS a", true),
            ("", false),
            (";", false),
            ("SELECT 1", false),
            ("ALTER TABLE vacuums ADD attach", false),
            ("SELECT attach FROM vacuum; \n", false),
            ("SELECT 1; SELECT 2", false),
        ] {
            assert_eq!(names_files(sql), expected, "{sql}");
        }
    }

    #[test]
    fn relative_names_follow_the_requests_directory() {
        let directory = Some(Path::new("/srv/a b%"));
        for (name, expected) in [
            ("app.db", "/srv/a b%/app.db"),
            ("../app.db", "/srv/a b%/../app.db"),
            ("/data/app.db", "/data/app.db"),
            ("FILE:app.db", "/srv/a b%/FILE:app.db"),
            ("file:app.db", "file:/srv/a%20b%25/app.db"),
            (
                "file:app.db?mode=ro#x",
                "file:/srv/a%20b%25/app.db?mode=ro#x",
            ),
            ("file:/data/app.db", "file:/data/app.db"),
            ("file:///data/app.db", "file:///data/app.db"),
            ("file:%2Fdata/app.db", "file:%2Fdata/app.db"),
            ("", ""),
            (":memory:", ":memory:"),
            ("file:", "file:"),
            ("file::memory:?cache=shared", "file::memory:?cache=shared"),
            ("file:shared?mode=memory", "file:shared?mode=memory"),
        ] {
            let completed = absolute(name, directory, true);
            assert_eq!(completed.as_deref(), Some(expected), "{name}");
        }
        assert_eq!(
            absolute("file:app.db", directory, false).as_deref(),
            Some("/srv/a b%/file:app.db")
        );
        assert_eq!(absolute("app.db", None, true), None);
        assert_eq!(absolute("/app.db", None, true).as_deref(), Some("/app.db"));
    }

    #[test]
    fn only_file_names_are_wrapped() {
        for (sql, expected) in [
            (
                "ATTACH 'a.db' AS o",
                "ATTACH phera_attach('a.db'/*phera*/) AS o",
            ),
            (
                " ; attach database \"a'b\" as o; SELECT 1",
                " ; attach database phera_attach('a''b'/*phera*/) as o; SELECT 1",
            ),
            (
                "ATTACH CAST(? AS TEXT) AS o",
                "ATTACH phera_attach(CAST(? AS TEXT)/*phera*/) AS o",
            ),
            (
                "SELECT 'x;'; VACUUM main INTO 'b' /* ; */ ;",
                "SELECT 'x;'; VACUUM main INTO phera_vacuum('b'/*phera*/) /* ; */ ;",
            ),
        ] {
            let located = locate(sql, true).unwrap();
            assert_eq!(located.sql, expected);
        }
        for sql in [
            "SELECT 1",
            "VACUUM",
            "ATTACH",
            "ATTACH 'a.db'",
            "SELECT 'ATTACH x AS y'",
            "EXPLAIN ATTACH 'a' AS b",
            "-- ATTACH 'a' AS b",
            "SELECT 1; SELECT ATTACH FROM t",
        ] {
            assert!(locate(sql, true).is_none(), "{sql}");
        }
        assert!(locate("SELECT 1; ATTACH 'a' AS b", false).is_none());
    }

    #[test]
    fn the_original_text_can_be_restored() {
        let sql = "ATTACH ?1 AS ?2; SELECT 1";
        let located = locate(sql, false).unwrap();
        assert_eq!(located.source(sql), "ATTACH ?1 AS ?2;");
        assert_eq!(
            located.expanded("ATTACH phera_attach('é'/*phera*/) AS 'x';"),
            "ATTACH 'é' AS 'x';"
        );
        let located = locate("ATTACH [a] AS ?", false).unwrap();
        assert_eq!(
            located.expanded("ATTACH phera_attach('a'/*phera*/) AS 'x'"),
            "ATTACH [a] AS 'x'"
        );
    }
}
