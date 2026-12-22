//! The server statements of a connection, kept for the next `prepare()` of
//! the same SQL.
//!
//! PHP prepares a statement on the server for each `prepare()` and closes it
//! with its object. A server statement remembers the types of the parameters
//! it ran with, the database and the SQL mode it was prepared in. One that is
//! used again has to be one PHP code cannot tell from a new one, so each
//! belongs to a single PHP statement at a time.

use std::mem::take;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use mysql_async::prelude::Queryable;
use mysql_async::{Column, Value};

use super::{Mysql, error};
use crate::errors::DbError;

/// The server statements a connection keeps without a PHP statement.
const IDLE: usize = 32;

type Shared = Arc<Mutex<Shelf>>;
type Types = Box<[Kind]>;

/// What a server statement remembers of a parameter it ran with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Null,
    Bytes,
    /// Text for a number, whose type MySQL takes from its digits: `'7'`
    /// makes an integer of the parameter, `'2.5'` and `'-3'` a decimal.
    WholeText,
    DecimalText,
    /// Any other text for a number, never the same as another.
    OddText,
    Int,
    UInt,
    Float,
    Double,
    Time,
}

impl Kind {
    fn new(value: &Value, parameter: Option<&Column>) -> Self {
        match value {
            Value::NULL => Self::Null,
            Value::Bytes(text)
                if parameter.is_some_and(|column| column.column_type().is_numeric_type()) =>
            {
                Self::number(text)
            }
            Value::Bytes(_) => Self::Bytes,
            Value::Int(_) => Self::Int,
            Value::UInt(_) => Self::UInt,
            Value::Float(_) => Self::Float,
            Value::Double(_) => Self::Double,
            Value::Date(..) | Value::Time(..) => Self::Time,
        }
    }

    fn number(text: &[u8]) -> Self {
        let digits = text.strip_prefix(b"-").unwrap_or(text);
        // Eighteen digits always fit in an integer.
        if digits.len() > 18 || !digits.iter().any(|b| matches!(b, b'1'..=b'9')) {
            return if text == b"0" {
                Self::WholeText
            } else {
                Self::OddText
            };
        }
        let mut parts = digits.split(|&b| b == b'.');
        let whole = |part: &[u8]| !part.is_empty() && part.iter().all(u8::is_ascii_digit);
        match (parts.next(), parts.next(), parts.next()) {
            (Some(part), None, None) if whole(part) => {
                if digits.len() == text.len() {
                    Self::WholeText
                } else {
                    Self::DecimalText
                }
            }
            (Some(part), Some(fraction), None) if whole(part) && whole(fraction) => {
                Self::DecimalText
            }
            _ => Self::OddText,
        }
    }
}

#[derive(Default)]
pub(super) struct Shelf {
    /// The one that was given back last is at the end.
    idle: Vec<Kept>,
    /// Closed on the server before the next `prepare()`.
    closing: Vec<mysql_async::Statement>,
    /// PHP statements that got a server statement with a past and may not have
    /// run yet; see [`Mysql::change_reading`].
    reused: Vec<Weak<Owned>>,
    now: Moment,
}

/// Which session of the connection a statement was prepared in, and how often
/// that one had changed how it reads SQL.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Moment {
    session: u32,
    reading: u32,
}

struct Kept {
    sql: Arc<[u8]>,
    server: mysql_async::Statement,
    /// The types of the parameters it ran with; `None` if it never ran.
    types: Option<Types>,
}

/// What `$pdo->prepare()` and `$mysqli->prepare()` return holds this.
#[derive(Clone)]
pub struct Statement(Arc<Owned>);

struct Owned {
    shelf: Weak<Mutex<Shelf>>,
    held: Mutex<Held>,
}

struct Held {
    kept: Kept,
    prepared: Moment,
    /// The types this PHP statement ran with; `None` before `execute()`.
    ran: Option<Types>,
    /// It ran with several lists of types, so that no other PHP statement can
    /// have it.
    mixed: bool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Kept {
    fn kinds<'a>(&'a self, values: &'a [Value]) -> impl Iterator<Item = Kind> + 'a {
        let parameters = self.server.params();
        let kind = |(i, value)| Kind::new(value, parameters.get(i));
        values.iter().enumerate().map(kind)
    }

    /// Whether a new statement would answer these values in the same way.
    fn fits(&self, values: &[Value]) -> bool {
        self.allows(self.types.as_deref(), values)
    }

    /// Whether a statement that ran with `types` is as good as a new one.
    fn allows(&self, types: Option<&[Kind]>, values: &[Value]) -> bool {
        // MySQL forgets a NULL, but its type shows in the columns of a result.
        let any = self.server.num_columns() == 0;
        types.is_none_or(|types| {
            types.iter().zip(self.kinds(values)).all(|(&old, new)| {
                old == new && new != Kind::OddText
                    || any && (old == Kind::Null || new == Kind::Null)
            })
        })
    }
}

/// Adds the types of another execution to those of earlier ones.
fn note(types: &mut Option<Types>, new: &[Kind]) {
    let Some(types) = types else {
        *types = Some(new.into());
        return;
    };
    for (old, &new) in types.iter_mut().zip(new) {
        if *old == Kind::Null {
            *old = new;
        }
    }
}

impl Shelf {
    fn take(&mut self, sql: &[u8], values: Option<&[Value]>) -> Option<Kept> {
        let index = self
            .idle
            .iter()
            .rposition(|kept| *kept.sql == *sql && values.is_none_or(|values| kept.fits(values)))?;
        Some(self.idle.remove(index))
    }

    fn put(&mut self, kept: Kept) {
        self.idle.push(kept);
        if self.idle.len() > IDLE {
            self.closing.push(self.idle.remove(0).server);
        }
    }

    /// The session reads SQL in another way from now on.
    fn forget(&mut self) {
        self.now.reading = self.now.reading.wrapping_add(1);
        let idle = self.idle.drain(..).map(|kept| kept.server);
        self.closing.extend(idle);
    }

    /// The server closed all statements with the session.
    pub(super) fn clear(&mut self) {
        self.now.session = self.now.session.wrapping_add(1);
        self.idle.clear();
        self.closing.clear();
        self.reused.clear();
    }
}

impl Statement {
    fn new(shelf: &Shared, kept: Kept) -> Self {
        let has_past = kept.types.is_some();
        let mut shelved = lock(shelf);
        let held = Held {
            kept,
            prepared: shelved.now,
            ran: None,
            mixed: false,
        };
        let owned = Arc::new(Owned {
            shelf: Arc::downgrade(shelf),
            held: Mutex::new(held),
        });
        if has_past {
            let reused = &mut shelved.reused;
            if reused.len() == reused.capacity() {
                reused.retain(|owned| owned.strong_count() > 0);
            }
            reused.push(Arc::downgrade(&owned));
        }
        Self(owned)
    }

    pub fn id(&self) -> u32 {
        lock(&self.0.held).kept.server.id()
    }

    pub fn num_params(&self) -> u16 {
        lock(&self.0.held).kept.server.num_params()
    }

    pub fn columns(&self) -> Arc<[Column]> {
        lock(&self.0.held).kept.server.columns()
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        let Some(shelf) = self.shelf.upgrade() else {
            return;
        };
        let held = self.held.get_mut().unwrap_or_else(PoisonError::into_inner);
        let mut shelf = lock(&shelf);
        if held.prepared.session != shelf.now.session {
            return;
        }
        let server = held.kept.server.clone();
        if held.mixed || held.prepared != shelf.now {
            shelf.closing.push(server);
        } else {
            shelf.put(Kept {
                sql: held.kept.sql.clone(),
                server,
                types: take(&mut held.kept.types),
            });
        }
    }
}

impl Mysql {
    pub(super) fn shelf(&self) -> MutexGuard<'_, Shelf> {
        lock(&self.statements)
    }

    /// Before SQL text runs: whether statements can be kept after it.
    pub(super) async fn note_text(&mut self, sql: &[u8]) {
        if sql.contains(&b';') || !keeps_reading(sql) {
            self.change_reading().await;
        }
    }

    /// Before the session changes how it reads SQL. A statement that was used
    /// before can be exchanged at its first execution only while a new one
    /// would be the same, so those that wait for it get a new one now.
    pub(super) async fn change_reading(&mut self) {
        let reused = take(&mut self.shelf().reused);
        for owned in reused.iter().filter_map(Weak::upgrade) {
            let sql = {
                let held = lock(&owned.held);
                if held.ran.is_some() || held.prepared != self.shelf().now {
                    continue;
                }
                held.kept.sql.clone()
            };
            // Without a new one it keeps what it has.
            if let Ok(kept) = self.prepare_on_server(sql).await {
                let other = std::mem::replace(&mut lock(&owned.held).kept, kept);
                self.shelf().closing.push(other.server);
            }
        }
        self.shelf().forget();
    }

    pub(super) async fn prepare_statement(&mut self, sql: &[u8]) -> Result<Statement, DbError> {
        let kept = self.shelf().take(sql, None);
        let kept = match kept {
            Some(kept) => kept,
            None => self.prepare_on_server(sql.into()).await?,
        };
        Ok(Statement::new(&self.statements, kept))
    }

    async fn prepare_on_server(&mut self, sql: Arc<[u8]>) -> Result<Kept, DbError> {
        let closing = take(&mut self.shelf().closing);
        let connection = self.connection()?;
        for statement in closing {
            connection.close(statement).await.map_err(error)?;
        }
        match connection.prep(&*sql).await {
            Ok(server) => Ok(Kept {
                sql,
                server,
                types: None,
            }),
            Err(cause) => {
                self.session_dirty = true;
                Err(error(cause))
            }
        }
    }

    /// The server statement to run with these values. At `prepare()` their
    /// types are not known yet, so the first execution can exchange the
    /// statement, and so can a later one after nothing but NULLs.
    pub(super) async fn statement_for(
        &mut self,
        statement: &Statement,
        values: &[Value],
    ) -> Result<mysql_async::Statement, DbError> {
        let held = &statement.0.held;
        let sql = lock(held).kept.sql.clone();
        if !keeps_reading(&sql) {
            self.change_reading().await;
        }
        let types: Types = {
            let held = &mut *lock(held);
            if values.len() != usize::from(held.kept.server.num_params()) {
                // An error the client finds itself.
                return Ok(held.kept.server.clone());
            }
            let types = held.kept.kinds(values).collect::<Types>();
            let fits = held.kept.fits(values);
            let exchangeable = !held.mixed
                && held.prepared == self.shelf().now
                && held.kept.allows(held.ran.as_deref(), values);
            if fits || !exchangeable {
                note(&mut held.kept.types, &types);
                note(&mut held.ran, &types);
                held.mixed |= !fits;
                return Ok(held.kept.server.clone());
            }
            types
        };
        let kept = self.shelf().take(&sql, Some(values));
        let kept = match kept {
            Some(kept) => kept,
            None => self.prepare_on_server(sql).await?,
        };
        let held = &mut *lock(held);
        let other = std::mem::replace(&mut held.kept, kept);
        self.shelf().put(other);
        note(&mut held.kept.types, &types);
        note(&mut held.ran, &types);
        Ok(held.kept.server.clone())
    }
}

/// Whether the session reads the same SQL in the same way after this
/// statement: `USE` and `SET` change its database, SQL mode or character set.
fn keeps_reading(sql: &[u8]) -> bool {
    let sql = sql.trim_ascii_start();
    let length = sql.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    let word = &sql[..length];
    [
        "SELECT",
        "INSERT",
        "UPDATE",
        "DELETE",
        "REPLACE",
        "WITH",
        "BEGIN",
        "START",
        "COMMIT",
        "ROLLBACK",
        "SAVEPOINT",
        "RELEASE",
        "SHOW",
    ]
    .iter()
    .any(|kept| word.eq_ignore_ascii_case(kept.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::{Kind, keeps_reading};

    #[test]
    fn text_for_a_number_is_told_apart_by_its_digits() {
        for (text, kind) in [
            ("7", Kind::WholeText),
            ("0", Kind::WholeText),
            ("-12", Kind::DecimalText),
            ("-0", Kind::OddText),
            ("1.2.3", Kind::OddText),
            ("2.5", Kind::DecimalText),
            ("-0.25", Kind::DecimalText),
            ("1e5", Kind::OddText),
            ("1.", Kind::OddText),
            (" 7", Kind::OddText),
            ("12abc", Kind::OddText),
            ("-", Kind::OddText),
            ("", Kind::OddText),
            ("1234567890123456789", Kind::OddText),
        ] {
            assert_eq!(Kind::number(text.as_bytes()), kind, "{text}");
        }
    }

    #[test]
    fn only_known_statements_keep_the_session_as_it_is() {
        for sql in ["select 1", "\n INSERT INTO t VALUES (?)", "COMMIT", "begin"] {
            assert!(keeps_reading(sql.as_bytes()), "{sql}");
        }
        for sql in [
            "USE other",
            "SET sql_mode=''",
            "set names latin1",
            "/* a */ USE other",
            "CALL change()",
            "SELECTED",
            "",
        ] {
            assert!(!keeps_reading(sql.as_bytes()), "{sql}");
        }
    }
}
