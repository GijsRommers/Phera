//! What is known about a text that SQLite compiled. SQLite's own statement
//! stays in the connection's cache, so a second `prepare()` of the same text
//! needs no compilation:
//!
//! ```php
//! $pdo->prepare('SELECT * FROM users WHERE id = ?'); // compiles
//! $pdo->prepare('SELECT * FROM users WHERE id = ?'); // finds it
//! ```

use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rusqlite::{CachedStatement, Connection};

use crate::Description;
use crate::engine::is_kept;
use crate::paths::Located;
use crate::shape::Shape;
use crate::sql::{Class, Text};
use crate::tokens::first_statement_end;

pub(crate) struct Compiled {
    pub sql: Arc<str>,
    pub description: Arc<Description>,
    pub class: Class,
    /// See `sql::Text`.
    pub whole: bool,
    pub counts: bool,
    pub lists: bool,
    pub asks_changes: bool,
    pub calls: bool,
    pub has_from: bool,
    /// Whether the text had no statement at all.
    pub empty: bool,
    /// The text with completed file names, of `ATTACH` and `VACUUM INTO`.
    pub located: Option<Located>,
    /// Whether it took too long on a PHP worker.
    slow: AtomicBool,
    /// Whether it gave a row on a PHP worker before.
    used: AtomicBool,
    /// Of a setting that did not run yet: `Book::expired` when it was made.
    made: AtomicU64,
    /// The number of the schema that `description` belongs to.
    schema: u64,
    /// What a later schema made of it.
    later: Mutex<Later>,
}

#[derive(Default)]
struct Later {
    description: Option<(u64, Arc<Description>)>,
    shape: Option<(u64, Shape)>,
}

impl Compiled {
    /// `description` is `None` of a text without a statement, and of a
    /// setting, which was made already.
    pub fn new(
        sql: Arc<str>,
        description: Option<Description>,
        text: Text,
        located: Option<Located>,
        schema: u64,
    ) -> Self {
        let empty = description.is_none() && !matches!(text.class, Class::Setting(_));
        let description = description.unwrap_or_else(Description::empty);
        Self {
            sql,
            class: match text.class {
                // `WITH a AS (...) DELETE FROM t`
                Class::Read if !description.readonly => Class::Write,
                class => class,
            },
            description: Arc::new(description),
            whole: text.whole,
            counts: text.counts,
            lists: text.lists,
            asks_changes: text.asks_changes,
            calls: text.calls,
            has_from: text.has_from,
            empty,
            located,
            slow: AtomicBool::new(false),
            used: AtomicBool::new(false),
            made: AtomicU64::new(u64::MAX),
            schema,
            later: Mutex::default(),
        }
    }

    /// Whether SQLite's statement goes back to the connection's cache.
    pub fn is_kept(&self) -> bool {
        self.whole && !self.empty && is_kept(&self.class)
    }

    /// The text to compile.
    fn text(&self) -> &str {
        self.located
            .as_ref()
            .map_or(&*self.sql, |located| located.sql.as_str())
    }

    /// The text of this statement, without what follows it.
    pub fn source(&self) -> &str {
        match &self.located {
            _ if self.empty => &self.sql,
            Some(located) => located.source(&self.sql),
            None => &self.sql[..first_statement_end(&self.sql)],
        }
    }

    pub fn is_slow(&self) -> bool {
        self.slow.load(Ordering::Relaxed)
    }

    pub fn set_slow(&self) {
        self.slow.store(true, Ordering::Relaxed);
    }

    /// Whether SQLite would still have the setting's statement as it compiled
    /// it, and not make the setting again.
    pub fn is_made(&self, expired: u64) -> bool {
        self.made.load(Ordering::Relaxed) == expired
    }

    pub fn set_made(&self, expired: Option<u64>) {
        self.made
            .store(expired.unwrap_or(u64::MAX), Ordering::Relaxed);
    }

    /// Whether the rest of a query is a bounded amount of work, like that of
    /// `SELECT * FROM users WHERE id = ?`. SQLite is asked at the second use.
    pub fn ends_soon(&self, connection: &Connection, schema: u64) -> bool {
        if let Some(shape) = self.known_shape(schema) {
            return shape.bounded;
        }
        self.used.swap(true, Ordering::Relaxed) && self.shape(connection, schema).bounded
    }

    /// The columns in the schema with this number, if they are known.
    pub fn described(&self, schema: u64) -> Option<Arc<Description>> {
        if schema == self.schema {
            return Some(self.description.clone());
        }
        match &self.later().description {
            Some((number, description)) if *number == schema => Some(description.clone()),
            _ => None,
        }
    }

    pub fn describe(&self, schema: u64, description: Description) -> Arc<Description> {
        let description = Arc::new(description);
        self.later().description = Some((schema, description.clone()));
        description
    }

    /// Not bounded if SQLite cannot tell. For a statement that writes, the
    /// question makes SQLite forget how many rows the last one changed.
    pub fn shape(&self, connection: &Connection, schema: u64) -> Shape {
        if let Some(shape) = self.known_shape(schema) {
            return shape;
        }
        let shape = if self.is_kept() {
            Shape::of(connection, &self.sql).unwrap_or_default()
        } else {
            Shape::default()
        };
        self.later().shape = Some((schema, shape));
        shape
    }

    pub fn known_shape(&self, schema: u64) -> Option<Shape> {
        match self.later().shape {
            Some((number, shape)) if number == schema => Some(shape),
            _ => None,
        }
    }

    fn later(&self) -> MutexGuard<'_, Later> {
        self.later.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A statement of SQLite, borrowed from the connection's cache or not.
pub(crate) enum Held<'c> {
    Kept(CachedStatement<'c>),
    Own(rusqlite::Statement<'c>),
}

impl<'c> Held<'c> {
    /// The first statement of a text, if it has one. `Connection::prepare`
    /// would refuse a text with more statements, or with anything but a
    /// comment after the first.
    pub fn first(
        connection: &'c Connection,
        sql: &str,
        keep: bool,
    ) -> rusqlite::Result<Option<Self>> {
        use rusqlite::fallible_iterator::FallibleIterator;
        if keep {
            return connection.prepare_cached(sql).map(Self::Kept).map(Some);
        }
        Ok(rusqlite::Batch::new(connection, sql).next()?.map(Self::Own))
    }

    pub fn of(connection: &'c Connection, compiled: &Compiled) -> rusqlite::Result<Option<Self>> {
        Self::first(connection, compiled.text(), compiled.is_kept())
    }
}

impl<'c> Deref for Held<'c> {
    type Target = rusqlite::Statement<'c>;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Kept(statement) => statement,
            Self::Own(statement) => statement,
        }
    }
}

impl DerefMut for Held<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Kept(statement) => statement,
            Self::Own(statement) => statement,
        }
    }
}
