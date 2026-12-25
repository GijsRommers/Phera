//! A connection with its live cursors, on the thread where it is now. That is
//! the PHP worker, unless something could make the worker wait:
//!
//! ```php
//! $s = $pdo->query('SELECT * FROM users WHERE id = 1'); // on the worker
//! $pdo->query('SELECT * FROM log ORDER BY text');       // stopped after 1 ms,
//!                                                       // again on a thread
//! $pdo->exec('DELETE FROM log');                        // on a thread
//! ```
//!
//! `at_home` does what cannot take long and gives everything else back, with
//! the connection as it was. `away` does all of it and waits.
//!
//! SQLite's cursors cannot move to another thread, so they start again there
//! and pass the rows they had. They find the same rows: a transaction around
//! the move keeps SQLite's view of the file, nothing writes on the worker
//! while a cursor is open, and only a cursor whose program repeats itself
//! (`shape`) stays open there. Any other one, like that of a view with
//! `random()`, runs on a thread from its first row and never moves.
//!
//! The script and other connections must not see any of this. What the engine
//! asks SQLite for itself takes no lock, and no view of the file, that the
//! script's own statements did not take. The transaction around a move is over
//! before the script goes on, so `PRAGMA temp_store` does not find it.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use rusqlite::{Connection, StatementStatus, TransactionState};

use crate::budget::{Budget, Limit};
use crate::compiled::{Compiled, Held};
use crate::data::{SQLITE_BUSY, SQLITE_ERROR, SQLITE_LOCKED};
use crate::idle::Origin;
use crate::paths::Files;
use crate::shape::Shape;
use crate::sql::{self, Class, Setting};
use crate::walk::{Bound, Outcome, Walk, Walked, Want};
use crate::{Batch, Description, Error};

/// How many compiled statements a connection keeps.
const STATEMENTS: usize = 64;

/// The number of pages that `count(*)` may visit on the worker.
const COUNTED_PAGES: i64 = 1000;

/// SQLite's default page size, and the most that one small write changes at
/// each place.
const PAGE: usize = 4096;

/// How many statements stay ready to run again.
const RESTING: usize = 8;

/// The longest text of `exec()` that is remembered.
const REMEMBERED: usize = 512;

/// The cursor of a statement that has no handle.
const NOBODY: u64 = 0;

pub(crate) enum Op {
    Prepare(String),
    Run {
        key: u64,
        compiled: Arc<Compiled>,
        bound: Bound,
        want: Want,
        batch: Batch,
    },
    Walk {
        key: u64,
        want: Want,
        batch: Batch,
    },
    /// All statements of a text, for the number of changed rows.
    Exec(String),
    /// For what needs the connection itself. It answers on its own.
    Call(Box<dyn FnOnce(&mut Engine) + Send>),
    /// Ends every cursor, so that the connection can come home.
    Leave,
}

impl Op {
    /// The rows that an operation gives back.
    pub fn into_batch(self) -> Batch {
        match self {
            Self::Run { batch, .. } | Self::Walk { batch, .. } => batch,
            _ => Batch::default(),
        }
    }
}

/// What became of an operation that must not take long.
pub(crate) enum Tried {
    Done(Answer),
    /// It could take long, and nothing of it was done.
    Refused(Op),
}

pub(crate) enum Answer {
    Prepared(Result<Arc<Compiled>, Error>),
    Walked(Walked),
    Changed(Result<u64, Error>),
    Called,
}

/// What is known about the connection beside SQLite's own state. It goes with
/// the connection to another thread.
pub(crate) struct Book {
    pub budget: Arc<Budget>,
    pub files: Arc<Files>,
    /// In milliseconds. On the worker SQLite itself has none.
    pub timeout: u64,
    /// Whether the database is in memory, or a file that no one else has.
    pub private: bool,
    compiled: HashMap<Arc<str>, Arc<Compiled>, foldhash::fast::FixedState>,
    /// Whether the file's schema was never read. The disk can make that
    /// slow, so it happens on a thread.
    pub unread: bool,
    /// Another number for each schema that was seen.
    schema: u64,
    /// SQLite's number of the main file's schema that the rest is about.
    version: Option<i64>,
    /// Whether the schema has neither views, which can call a function, nor
    /// virtual tables, whose code does not count SQLite's instructions. Once
    /// that is known.
    is_plain: Option<bool>,
    /// Whether something in the schema can ask for `changes()`.
    asks_changes: Option<bool>,
    /// Whether another database was attached.
    has_attached: bool,
    written: Written,
    pub settings: Settings,
    /// Whether the session left no trace, so that another can have it.
    pub clean: bool,
    /// The file it was opened with, if it can be kept for another session.
    pub origin: Option<Origin>,
}

/// What the open transaction wrote.
#[derive(Default)]
struct Written {
    any: bool,
    /// Whether it changed the schema, which `ROLLBACK` changes back.
    schema: bool,
    /// The first statement and the bytes of its values, until its shape is
    /// known.
    first: Option<(Arc<Compiled>, usize)>,
    /// Whether a thread did some of it, of any size.
    away: bool,
    /// The bytes that the file grew, when that was last asked.
    grown: usize,
    /// The bytes of the values since then, which take less than twice as much
    /// in new pages.
    values: usize,
    /// The bytes of older pages that changed, some perhaps more than once.
    scattered: usize,
    /// Whether SQLite wrote pages to the file before the end.
    spilled: bool,
    /// The bytes that SQLite may change before it does, once that is known.
    room: Option<Room>,
}

#[derive(Clone, Copy)]
struct Room {
    /// Whether SQLite waits for the disk when it needs more than that.
    waits: bool,
    page: usize,
    /// The size of SQLite's page cache.
    cache: usize,
    /// The size of the file before the first of the changes.
    file: usize,
}

impl Room {
    /// The most that the changed pages may take on the worker.
    fn limit(self) -> usize {
        self.cache / 4 * 3
    }
}

impl Written {
    /// The bytes of the changed pages, at most.
    fn most(&self, room: Room) -> usize {
        self.grown
            .saturating_add(self.values.saturating_mul(2))
            .saturating_add(self.scattered.min(room.file))
    }

    /// Takes a bounded statement into account.
    fn add(&mut self, shape: Shape, values: usize) {
        self.values = self.values.saturating_add(values);
        if shape.scattered > 0 {
            // Its values can also take pages that it freed.
            let places = PAGE * shape.scattered as usize + values * 2;
            self.scattered = self.scattered.saturating_add(places);
        }
    }

    /// Takes a statement into account of which nothing is known.
    fn add_unknown(&mut self) {
        self.any = true;
        self.away = true;
        self.grown = 0;
        self.values = 0;
        self.scattered = usize::MAX;
        self.room = None;
    }
}

/// The settings that a session changed, with what they were before it. What
/// they are now is for SQLite to say: any other text can change them too.
#[derive(Default)]
pub(crate) struct Settings {
    made: Vec<(&'static str, i64)>,
    /// Made by the session before, and not by this one yet.
    inherited: Vec<(&'static str, i64)>,
}

struct Live {
    key: u64,
    compiled: Arc<Compiled>,
    bound: Bound,
    /// The number of rows that it gave.
    passed: u64,
    /// `None` after it was stopped on the worker.
    walk: Option<Walk>,
}

/// A connection on its way to another thread.
pub(crate) struct Luggage {
    pub connection: Connection,
    pub book: Book,
    cursors: Vec<Moved>,
    /// Whether the open transaction is there for the cursors, and not the
    /// script's.
    is_guarded: bool,
}

struct Moved {
    key: u64,
    compiled: Arc<Compiled>,
    bound: Bound,
    passed: u64,
}

pub(crate) struct Engine {
    connection: Rc<Connection>,
    live: Vec<Live>,
    /// Statements that ended, the last one at the end. They hold no lock.
    resting: Vec<(Arc<Compiled>, Walk)>,
    /// The prepared statements of `Class::works_early`, while they do not
    /// run. They keep the connection on its thread.
    pinned: Vec<(Arc<Compiled>, Walk)>,
    /// See `hold`.
    anchor: Option<Walk>,
    is_anchored: bool,
    pub book: Book,
}

impl Luggage {
    /// A connection that was just opened, with its timeout set.
    pub fn new(mut connection: Connection, files: Arc<Files>, timeout: u64) -> Result<Self, Error> {
        let budget = Budget::watch(&mut connection)?;
        connection.set_prepared_statement_cache_capacity(STATEMENTS);
        let private = connection.path().is_none_or(str::is_empty);
        Ok(Self {
            connection,
            book: Book {
                budget,
                files,
                timeout,
                private,
                compiled: HashMap::default(),
                unread: !private,
                schema: 0,
                version: None,
                is_plain: None,
                asks_changes: None,
                has_attached: false,
                written: Written::default(),
                settings: Settings::default(),
                clean: true,
                origin: None,
            },
            cursors: Vec::new(),
            is_guarded: false,
        })
    }

    /// Reads the schema if it is another one than the connection knows.
    /// Whether that was possible without waiting for a lock.
    pub fn read_schema(&mut self) -> bool {
        let read = || {
            self.connection.busy_timeout(Duration::ZERO)?;
            let mut statement = self
                .connection
                .prepare_cached("SELECT 1 FROM sqlite_schema LIMIT 0")?;
            statement.query([])?.next()?;
            Ok::<_, rusqlite::Error>(statement.reset_status(StatementStatus::RePrepare))
        };
        self.book.budget.begin(Limit::None);
        let Ok(compiled_again) = read() else {
            return false;
        };
        if compiled_again != 0 {
            self.book.forget(&self.connection);
        }
        true
    }
}

impl Book {
    /// Forgets the compiled statements, as the schema may have changed.
    fn forget(&mut self, connection: &Connection) {
        connection.flush_prepared_statement_cache();
        self.forget_schema();
    }

    fn forget_schema(&mut self) {
        self.compiled.clear();
        self.schema += 1;
        self.version = None;
        self.is_plain = None;
        self.asks_changes = None;
    }
}

impl Engine {
    /// Takes the connection to this thread, `home` if that is the worker.
    pub fn arrive(luggage: Luggage, home: bool) -> Result<Self, Error> {
        let Luggage {
            connection,
            book,
            cursors,
            is_guarded,
        } = luggage;
        let mut engine = Self {
            connection: Rc::new(connection),
            live: Vec::with_capacity(cursors.len()),
            resting: Vec::new(),
            pinned: Vec::new(),
            anchor: None,
            is_anchored: false,
            book,
        };
        let timeout = if home { 0 } else { engine.book.timeout };
        engine
            .connection
            .busy_timeout(Duration::from_millis(timeout))?;
        for cursor in cursors {
            let Moved {
                key,
                compiled,
                bound,
                passed,
            } = cursor;
            let mut walk = engine.walk(&compiled);
            engine.book.budget.begin(Limit::None);
            let want = Want::Skip(passed);
            let skipped = walk.start(bound.clone(), false, want, Batch::default());
            engine.live.push(Live {
                key,
                compiled,
                bound,
                passed,
                walk: matches!(skipped.outcome, Outcome::Paused).then_some(walk),
            });
        }
        if is_guarded {
            // The cursors keep the view for themselves.
            let ended = engine.connection.execute_batch("COMMIT");
            if ended.is_err() {
                let _ = engine.connection.execute_batch("ROLLBACK");
            }
        }
        Ok(engine)
    }

    /// Ends the cursors here. They start again where the luggage arrives.
    pub fn depart(mut self) -> Result<Luggage, Error> {
        // Without a transaction they start at the file as it is then.
        let is_guarded = !self.live.is_empty()
            && self.connection.is_autocommit()
            && self.connection.execute_batch("BEGIN").is_ok();
        self.anchor = None;
        self.resting.clear();
        self.pinned.clear();
        let cursors = std::mem::take(&mut self.live)
            .into_iter()
            .map(|live| Moved {
                key: live.key,
                compiled: live.compiled,
                bound: live.bound,
                passed: live.passed,
            })
            .collect();
        Ok(Luggage {
            // Only a live cursor has another.
            connection: Rc::try_unwrap(self.connection).map_err(|_| Error::closed())?,
            book: self.book,
            cursors,
            is_guarded,
        })
    }

    /// Whether nothing keeps the connection on this thread.
    pub fn is_idle(&mut self) -> bool {
        // Those whose handle is gone.
        self.pinned
            .retain(|(compiled, _)| Arc::strong_count(compiled) > 1);
        self.live.is_empty() && self.pinned.is_empty()
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// `None` while a cursor is open.
    pub fn connection_mut(&mut self) -> Option<&mut Connection> {
        self.resting.clear();
        self.pinned.clear();
        if !self.is_anchored {
            self.anchor = None;
        }
        Rc::get_mut(&mut self.connection)
    }

    /// Whether the script has a transaction.
    pub fn in_transaction(&self) -> bool {
        !self.connection.is_autocommit()
    }

    /// Ends a statement's cursor, which gives up its lock.
    pub fn close(&mut self, key: u64) {
        if let Some(place) = self.live.iter().position(|live| live.key == key) {
            let live = self.live.swap_remove(place);
            if let Some(mut walk) = live.walk {
                let stopped = walk.resume(Want::Stop, Batch::default());
                self.rest(live.compiled, walk, &stopped.outcome);
            }
            self.settle();
        }
    }

    /// Keeps a statement that ended for its next execution.
    fn rest(&mut self, compiled: Arc<Compiled>, walk: Walk, outcome: &Outcome) {
        if !matches!(outcome, Outcome::Done) {
            return;
        }
        if compiled.class.works_early() {
            self.pinned.push((compiled, walk));
            return;
        }
        if !compiled.is_kept() {
            return;
        }
        if self.resting.len() >= RESTING {
            self.resting.remove(0);
        }
        self.resting.push((compiled, walk));
    }

    pub fn close_all(&mut self) {
        self.live.clear();
        self.pinned.clear();
        self.settle();
    }

    /// Does `op` if that cannot take long, or gives it back.
    pub fn at_home(&mut self, op: Op) -> Tried {
        self.run(op, true)
    }

    /// Does `op`, however long it takes.
    pub fn away(&mut self, op: Op) -> Answer {
        match self.run(op, false) {
            Tried::Done(answer) => answer,
            // Only `at_home` refuses something.
            Tried::Refused(_) => Answer::Called,
        }
    }

    fn run(&mut self, op: Op, home: bool) -> Tried {
        match op {
            Op::Prepare(sql) => match self.prepare(&sql, home, true) {
                Some(compiled) => Tried::Done(Answer::Prepared(compiled)),
                None => Tried::Refused(Op::Prepare(sql)),
            },
            Op::Run {
                key,
                compiled,
                bound,
                want,
                batch,
            } => {
                self.close(key);
                match self.start(key, &compiled, &bound, want, batch, home) {
                    Ok(walked) => Tried::Done(Answer::Walked(walked)),
                    Err(batch) => Tried::Refused(Op::Run {
                        key,
                        compiled,
                        bound,
                        want,
                        batch,
                    }),
                }
            }
            Op::Walk { key, want, batch } => match self.step(key, want, batch, home) {
                Ok(walked) => Tried::Done(Answer::Walked(walked)),
                Err(batch) => Tried::Refused(Op::Walk { key, want, batch }),
            },
            Op::Exec(sql) => {
                let result = if home {
                    self.exec_one(&sql)
                } else {
                    Some(self.exec_all(&sql))
                };
                match result {
                    Some(result) => Tried::Done(Answer::Changed(result)),
                    None => Tried::Refused(Op::Exec(sql)),
                }
            }
            Op::Call(_) | Op::Leave if home => Tried::Refused(op),
            Op::Call(call) => {
                self.call(call, false);
                Tried::Done(Answer::Called)
            }
            Op::Leave => {
                self.close_all();
                Tried::Done(Answer::Called)
            }
        }
    }

    /// Lends the connection as the script knows it.
    pub fn call(&mut self, call: impl FnOnce(&mut Self), home: bool) {
        self.undo_settings();
        self.show_timeout();
        self.book.clean = false;
        self.book.budget.begin(Limit::None);
        call(self);
        self.forget();
        self.hide_timeout(home);
        self.settle();
    }

    /// `None` if it could take long.
    pub fn prepare(
        &mut self,
        sql: &str,
        home: bool,
        keep: bool,
    ) -> Option<Result<Arc<Compiled>, Error>> {
        if let Some(compiled) = self.book.compiled.get(sql) {
            return Some(Ok(compiled.clone()));
        }
        let text = sql::read(sql);
        if home && (text.class.works_early() || crate::names_files(sql)) {
            return None;
        }
        let first = self.book.unread && text.class.reads_schema();
        if home && first {
            return None;
        }
        let compiled = if text.class.works_early() {
            self.pin(sql, text)
        } else {
            self.undo_settings();
            self.compile(sql, text)
        };
        match &compiled {
            Err(error) if home && self.must_wait(error) => return None,
            // SQLite looks at the schema again before it gives an error.
            Err(_) => {
                self.book.clean = false;
                self.forget();
            }
            Ok(_) if first => self.book.unread = false,
            Ok(_) => {}
        }
        match &compiled {
            Ok(compiled) if keep && compiled.is_kept() => {
                if self.book.compiled.len() >= 4 * STATEMENTS {
                    self.book.compiled.clear();
                }
                self.book
                    .compiled
                    .insert(compiled.sql.clone(), compiled.clone());
            }
            Ok(compiled) if compiled.class == Class::Pragma => {
                self.book.clean = false;
                self.forget();
                self.read_timeout();
            }
            Ok(compiled) if compiled.class == Class::Timeout => self.read_timeout(),
            _ => {}
        }
        Some(compiled)
    }

    /// Compiles a statement of `Class::works_early`, and keeps it for as long
    /// as the script does.
    fn pin(&mut self, sql: &str, text: sql::Text) -> Result<Arc<Compiled>, Error> {
        let setting = match &text.class {
            Class::Setting(setting) => Some(setting.name),
            _ => {
                self.undo_settings();
                None
            }
        };
        let before = setting.and_then(|name| self.read_setting(name));
        self.book.budget.begin(Limit::None);
        let mut walk = Walk::new(
            self.connection.clone(),
            self.book.budget.clone(),
            sql.into(),
            false,
        );
        let description = walk.compile()?;
        if let Some(name) = setting {
            self.remember(name, before);
            if self.read_setting(name) != before {
                self.book.written.room = None;
                self.forget();
            }
        }
        let schema = self.book.schema;
        let compiled = Compiled::new(sql.into(), Some(description), text, None, schema);
        let compiled = Arc::new(compiled);
        self.pinned.push((compiled.clone(), walk));
        Ok(compiled)
    }

    fn compile(&mut self, sql: &str, text: sql::Text) -> Result<Arc<Compiled>, Error> {
        let located = self.book.files.locate(&self.connection, sql, false)?;
        self.book.budget.begin(Limit::None);
        let held = Held::first(
            &self.connection,
            located.as_ref().map_or(sql, |located| &located.sql),
            text.whole && located.is_none() && is_kept(&text.class),
        )?;
        let description = held.map(|statement| Description::read(&statement));
        Ok(Arc::new(Compiled::new(
            sql.into(),
            description,
            text,
            located,
            self.book.schema,
        )))
    }

    /// The first step of a statement. The batch comes back if it could take
    /// long.
    fn start(
        &mut self,
        key: u64,
        compiled: &Arc<Compiled>,
        bound: &Bound,
        want: Want,
        batch: Batch,
        home: bool,
    ) -> Result<Walked, Batch> {
        if let Class::Setting(setting) = &compiled.class {
            if home {
                return Err(batch);
            }
            if self.changes_nothing(setting, compiled) {
                let mut walked = Walked::done(batch);
                walked.changes = self.connection.changes();
                return Ok(walked);
            }
        } else {
            self.undo_settings();
        }
        // Its cursor cannot move, for the reason that `sql::TOLD` gives.
        let stays_open = matches!(compiled.class, Class::Journal(_)) && want != Want::Drain;
        if home && (stays_open || !self.may_start(compiled, bound)) {
            return Err(batch);
        }
        let limit = match compiled.class {
            Class::Read | Class::Inspect if home => Limit::Stop,
            _ => Limit::None,
        };
        let started = compiled.counts.then(std::time::Instant::now);
        let description = compiled.described(self.book.schema);
        let mut walk = self.walk(compiled);
        self.book.budget.begin(limit);
        let mut walked = walk.start(bound.clone(), description.is_none(), want, batch);
        walked.changes = self.connection.changes();
        if started.is_some_and(|started| started.elapsed() >= crate::budget::STOP) {
            compiled.set_slow();
        }
        if home && let Outcome::Failed(error) = &walked.outcome {
            let stopped = self.book.budget.stopped();
            if stopped {
                compiled.set_slow();
            }
            if stopped || self.must_wait(error) {
                walked.batch.clear();
                return Err(walked.batch);
            }
        }
        let mut is_known = false;
        walk.stays &= walked.recompiled.is_none();
        if home
            && compiled.class == Class::Read
            && matches!(walked.outcome, Outcome::Paused)
            && !walk.stays
        {
            // Another process may have put a view in the place of a table.
            is_known = self.is_reading() && self.look_at_schema();
            if !self.can_stay(compiled) {
                // Nobody saw its first row, so a thread can take another one.
                compiled.set_slow();
                walked.batch.clear();
                return Err(walked.batch);
            }
            walk.stays = true;
        }
        if let Outcome::Failed(error) = &mut walked.outcome
            && compiled.located.is_some()
        {
            *error = self.book.files.restore(error.clone());
        }
        let paused = matches!(walked.outcome, Outcome::Paused);
        let walk = if paused {
            Some(walk)
        } else {
            self.rest(compiled.clone(), walk, &walked.outcome);
            None
        };
        self.note(compiled, bound, home);
        match &walked.outcome {
            // SQLite looked at the schema again, and did not find a table.
            Outcome::Failed(error) if error.primary() == SQLITE_ERROR => self.forget(),
            _ if walked.recompiled.is_some() && description.is_some() && !is_known => self.forget(),
            _ => {}
        }
        walked.description = match walked.recompiled.take() {
            Some(new) => Some(compiled.describe(self.book.schema, new)),
            None => description,
        };
        if paused {
            self.live.push(Live {
                key,
                compiled: compiled.clone(),
                bound: bound.clone(),
                passed: walked.rows,
                walk,
            });
        } else {
            self.settle();
        }
        Ok(walked)
    }

    /// Whether a query that stopped at a row can stay on the worker: a
    /// thread that needs the connection has to find its other rows again.
    fn can_stay(&mut self, compiled: &Compiled) -> bool {
        // Without a function there is nothing to ask SQLite.
        if !compiled.calls && self.book.is_plain == Some(true) {
            return true;
        }
        self.book.budget.begin(Limit::None);
        compiled.shape(&self.connection, self.book.schema).repeats
    }

    /// Whether SQLite reads the main file already. Then the engine can too:
    /// that takes no lock, and finds what the script's statements find.
    fn is_reading(&self) -> bool {
        matches!(
            self.connection.transaction_state(Some(c"main")),
            Ok(TransactionState::Read | TransactionState::Write)
        )
    }

    /// Forgets what is no longer true of the main file's schema, and learns
    /// whether there are views. Only while SQLite is reading that file, or if
    /// the script's statement does so next. A statement that does not read it
    /// names nothing in it.
    fn look_at_schema(&mut self) -> bool {
        // `may_be_long` keeps statements for other files from the worker.
        if self.book.has_attached {
            return false;
        }
        let version = self.number("PRAGMA schema_version");
        if version.is_none() || version != self.book.version {
            self.book.forget_schema();
            self.book.version = version;
        }
        if self.book.is_plain.is_none() {
            // A look at the temporary schema could keep a lock on that file.
            let has_temporary = self.connection.is_readonly("temp").is_ok();
            let hidden = "max(type = 'view' OR type = 'table' AND rootpage = 0)";
            self.book.is_plain = Some(!has_temporary && !self.has("sqlite_schema", hidden));
        }
        true
    }

    /// The next steps of a statement. The rows until then come back if the
    /// next one could take long.
    fn step(&mut self, key: u64, want: Want, batch: Batch, home: bool) -> Result<Walked, Batch> {
        let Some(place) = self.live.iter().position(|live| live.key == key) else {
            return Ok(Walked::done(batch));
        };
        let live = &self.live[place];
        if home && live.walk.is_none() {
            return Err(batch);
        }
        self.book.budget.begin(Limit::None);
        let limit = if !home || live.compiled.ends_soon(&self.connection, self.book.schema) {
            Limit::None
        } else if self.hold() {
            Limit::Stop
        } else {
            return Err(batch);
        };
        self.book.budget.begin(limit);
        let live = &mut self.live[place];
        let Some(walk) = &mut live.walk else {
            self.live.swap_remove(place);
            self.settle();
            return Ok(Walked::failed(Error::interrupted(), batch));
        };
        let mut walked = walk.resume(want, batch);
        live.passed += walked.rows;
        match &walked.outcome {
            Outcome::Paused => return Ok(walked),
            Outcome::Failed(_) if home && self.book.budget.stopped() => {
                live.compiled.set_slow();
                live.walk = None;
                if walked.rows == 0 {
                    return Err(walked.batch);
                }
                walked.outcome = Outcome::Paused;
                return Ok(walked);
            }
            Outcome::Done | Outcome::Failed(_) => {}
        }
        let live = self.live.swap_remove(place);
        if let Some(walk) = live.walk {
            self.rest(live.compiled, walk, &walked.outcome);
        }
        self.settle();
        Ok(walked)
    }

    fn walk(&mut self, compiled: &Arc<Compiled>) -> Walk {
        let statements = if compiled.class.works_early() {
            &mut self.pinned
        } else {
            &mut self.resting
        };
        let place = statements
            .iter()
            .rposition(|(other, _)| Arc::ptr_eq(other, compiled));
        if let Some(place) = place {
            return statements.remove(place).1;
        }
        Walk::new(
            self.connection.clone(),
            self.book.budget.clone(),
            compiled.text.clone(),
            compiled.is_kept(),
        )
    }

    /// Whether another connection has the lock, and this one has to wait.
    fn must_wait(&self, error: &Error) -> bool {
        self.book.timeout > 0 && error.primary() == SQLITE_BUSY
    }

    fn may_start(&mut self, compiled: &Compiled, bound: &Bound) -> bool {
        let quiet = self.live.is_empty();
        match compiled.class {
            Class::Read => {
                !compiled.is_slow()
                    && !compiled.lists
                    && !(compiled.has_from && self.may_be_long(compiled))
            }
            Class::Inspect => true,
            Class::Begin => !self.book.unread || crate::sql::begins_later(&compiled.sql),
            Class::Journal(ref mode) => {
                quiet
                    && self
                        .text("PRAGMA journal_mode")
                        .is_some_and(|now| now == *mode)
            }
            Class::End => {
                quiet && !self.book.written.away && (self.book.private || !self.book.written.any)
            }
            Class::Write => {
                quiet
                    && !self.book.has_attached
                    && (self.book.private || !self.connection.is_autocommit())
                    && compiled.description.columns.is_empty()
                    && !compiled.asks_changes
                    && self.is_small(compiled, bound)
            }
            Class::Setting(_) | Class::Timeout | Class::Told | Class::Pragma | Class::Other => {
                false
            }
        }
    }

    /// Whether a query can work for long without counting instructions.
    fn may_be_long(&mut self, compiled: &Compiled) -> bool {
        if self.book.has_attached {
            return true;
        }
        if !compiled.counts && self.book.is_plain == Some(true) {
            return false;
        }
        self.book.budget.begin(Limit::None);
        let shape = compiled.shape(&self.connection, self.book.schema);
        if shape.reads && self.book.is_plain.is_none() {
            self.look_at_schema();
        }
        shape.long || shape.counts && self.has_many_pages()
    }

    /// Whether this is true of the tables and views, or SQLite cannot tell.
    fn has(&self, table: &str, what: &str) -> bool {
        self.number(&format!("SELECT coalesce({what}, 0) FROM {table}")) != Some(0)
    }

    /// Whether a view, a trigger or a default value can ask how many rows the
    /// last statement changed. A question for the shape of a statement that
    /// writes would change the answer. The function has no other name.
    fn schema_asks_changes(&mut self) -> bool {
        if let Some(known) = self.book.asks_changes {
            return known;
        }
        let asks = "max(instr(lower(sql), 'changes') > 0)";
        // Reading it would open the temporary database.
        let has_temporary = self.connection.is_readonly("temp").is_ok();
        let known = self.has("sqlite_schema", asks)
            || has_temporary && self.has("sqlite_temp_schema", asks);
        self.book.asks_changes = Some(known);
        known
    }

    /// Whether a statement changes a few places, and has room for them.
    fn is_small(&mut self, compiled: &Compiled, bound: &Bound) -> bool {
        let shape = match compiled.known_shape(self.book.schema) {
            Some(shape) => shape,
            // The first statement of a transaction tells on a thread.
            None if !self.book.private && !self.is_reading() => return false,
            None if self.schema_asks_changes() => return false,
            None => compiled.shape(&self.connection, self.book.schema),
        };
        shape.bounded && (self.book.private || self.has_room(compiled, bound))
    }

    fn has_many_pages(&self) -> bool {
        self.number("PRAGMA page_count")
            .is_none_or(|pages| pages > COUNTED_PAGES)
    }

    fn number(&self, sql: &str) -> Option<i64> {
        self.book.budget.begin(Limit::None);
        self.connection
            .prepare_cached(sql)
            .and_then(|mut statement| statement.query_row([], |row| row.get(0)))
            .ok()
    }

    fn text(&self, sql: &str) -> Option<String> {
        self.book.budget.begin(Limit::None);
        self.connection
            .prepare_cached(sql)
            .and_then(|mut statement| statement.query_row([], |row| row.get(0)))
            .ok()
    }

    /// Whether SQLite can keep the places that a small statement changes in
    /// memory until the end of the transaction. What it writes before that
    /// waits for the disk.
    fn has_room(&mut self, compiled: &Compiled, bound: &Bound) -> bool {
        if !self.is_reading() {
            // Nothing is changed yet.
            return true;
        }
        if let Some((first, values)) = self.book.written.first.take() {
            let shape = first.shape(&self.connection, self.book.schema);
            if shape.bounded {
                self.book.written.add(shape, values);
            } else {
                self.book.written.add_unknown();
            }
        }
        let room = match self.book.written.room {
            Some(room) => room,
            None => {
                let room = self.room();
                self.book.written.room = Some(room);
                // SQLite takes these before the file grows.
                let free = self.number("PRAGMA freelist_count").unwrap_or(i64::MAX);
                let free = usize::try_from(free).unwrap_or(usize::MAX);
                let written = &mut self.book.written;
                written.scattered = written
                    .scattered
                    .saturating_add(free.saturating_mul(room.page));
                room
            }
        };
        if !room.waits {
            return true;
        }
        let more = compiled.sql.len() + bound.size() * 2;
        if self.book.written.most(room) + more < room.limit() {
            return true;
        }
        // Not for every statement, as a transaction can be really full.
        self.book.written.values >= room.cache / 16 && {
            self.measure(room);
            self.book.written.most(room) + more < room.limit()
        }
    }

    fn room(&self) -> Room {
        let page = self.number("PRAGMA page_size").unwrap_or(0);
        let pages = self.number("PRAGMA page_count").unwrap_or(i64::MAX);
        let cache = self.number("PRAGMA cache_size").unwrap_or(0);
        let cache = if cache < 0 {
            cache.saturating_neg().saturating_mul(1024)
        } else {
            cache.saturating_mul(page)
        };
        // The log of WAL is only synchronized at a commit or a checkpoint.
        let waits = self
            .text("PRAGMA journal_mode")
            .is_none_or(|mode| mode != "wal")
            && self.number("PRAGMA synchronous") != Some(0);
        let bytes = |count: i64| usize::try_from(count).unwrap_or(0);
        let grown = self.book.written.values.saturating_mul(2);
        Room {
            waits,
            page: bytes(page),
            cache: bytes(cache),
            file: bytes(pages.saturating_mul(page)).saturating_sub(grown),
        }
    }

    /// Asks how much the file grew.
    fn measure(&mut self, room: Room) {
        if let Some(pages) = self.number("PRAGMA page_count") {
            let size = usize::try_from(pages).unwrap_or(0) * room.page;
            self.book.written.grown = size.saturating_sub(room.file);
            self.book.written.values = 0;
        }
    }

    /// Takes a statement that ran into account.
    fn note(&mut self, compiled: &Arc<Compiled>, bound: &Bound, home: bool) {
        match compiled.class {
            Class::Read | Class::Inspect | Class::Told | Class::Begin => {}
            Class::End if self.book.written.schema => self.forget(),
            Class::End => {}
            Class::Journal(_) if home => {}
            Class::Timeout => self.read_timeout(),
            Class::Setting(ref setting) => {
                self.book.written.room = None;
                if setting.expires() {
                    self.forget();
                }
            }
            Class::Write => {
                self.book.clean = false;
                let shape = compiled.known_shape(self.book.schema);
                let written = &mut self.book.written;
                match shape {
                    Some(shape) if shape.bounded => {
                        written.any = true;
                        written.away |= !home;
                        written.add(shape, compiled.sql.len() + bound.size());
                    }
                    // A thread runs it without asking for its shape.
                    None if !written.any => {
                        let values = compiled.sql.len() + bound.size();
                        written.any = true;
                        written.away = true;
                        written.first = Some((compiled.clone(), values));
                    }
                    _ => written.add_unknown(),
                }
                if !home {
                    self.spill();
                }
            }
            Class::Journal(_) | Class::Pragma | Class::Other => {
                self.book.clean = false;
                self.book.written.add_unknown();
                self.book.written.schema = true;
                self.book.has_attached |= compiled.located.is_some();
                self.forget();
                if compiled.class == Class::Pragma {
                    self.read_timeout();
                }
            }
        }
        if self.connection.is_autocommit() {
            // An error can roll back as well.
            if std::mem::take(&mut self.book.written).schema {
                self.forget();
            }
        }
    }

    /// Writes the changed pages if SQLite did so before now, or had to. Then
    /// there is room on the worker again.
    fn spill(&mut self) {
        let Some(room) = self.book.written.room else {
            return;
        };
        if self.book.written.most(room) < room.limit() {
            return;
        }
        self.measure(room);
        let written = &mut self.book.written;
        if (written.spilled || written.grown >= room.cache)
            && written.most(room) >= room.limit()
            && self.connection.cache_flush().is_ok()
        {
            written.spilled = true;
            written.scattered = 0;
            // The file starts from here.
            let file = room.file + written.grown;
            written.grown = 0;
            written.room = Some(Room { file, ..room });
        }
    }

    /// Runs a text of one statement, if that cannot take long.
    pub fn exec_one(&mut self, sql: &str) -> Option<Result<u64, Error>> {
        let known = self.book.compiled.get(sql).cloned();
        let compiled = match known {
            Some(compiled) => compiled,
            None => {
                let text = sql::read(sql);
                if !text.whole {
                    return None;
                }
                match &text.class {
                    Class::Setting(_) if self.book.unread && text.class.reads_schema() => {
                        return None;
                    }
                    Class::Setting(setting) => {
                        let made = self.apply(setting, sql)?;
                        return Some(made.map(|()| self.connection.changes()));
                    }
                    Class::Timeout => {
                        let set = self.set_own_timeout(sql);
                        return Some(set.map(|()| self.connection.changes()));
                    }
                    Class::Other => return None,
                    _ => {}
                }
                match self.prepare(sql, true, sql.len() <= REMEMBERED)? {
                    Ok(compiled) => compiled,
                    Err(error) => return Some(Err(error)),
                }
            }
        };
        let bound = Bound::default();
        let walked = self
            .start(
                NOBODY,
                &compiled,
                &bound,
                Want::Drain,
                Batch::default(),
                true,
            )
            .ok()?;
        Some(match walked.outcome {
            Outcome::Failed(error) => Err(error),
            Outcome::Done | Outcome::Paused => Ok(walked.changes),
        })
    }

    fn exec_all(&mut self, sql: &str) -> Result<u64, Error> {
        self.undo_settings();
        self.book.clean = false;
        self.book.budget.begin(Limit::None);
        let files = self.book.files.clone();
        let result = match files.locate(&self.connection, sql, true) {
            Ok(Some(located)) => {
                self.book.has_attached = true;
                self.connection
                    .execute_batch(&located.sql)
                    .map_err(|error| files.restore(error.into()))
            }
            Ok(None) => self.connection.execute_batch(sql).map_err(Error::from),
            Err(error) => Err(error),
        };
        self.book.written.add_unknown();
        self.book.written.schema = true;
        if self.connection.is_autocommit() {
            self.book.written = Written::default();
        }
        if result.is_ok() && sql::read(sql).class.reads_schema() {
            self.book.unread = false;
        }
        self.read_timeout();
        self.forget();
        self.settle();
        result.map(|()| self.connection.changes())
    }

    /// Makes a setting on the worker, or gives `None` if it could take long.
    /// SQLite forgets its compiled statements then, so it does nothing if the
    /// setting is like that now.
    fn apply(&mut self, setting: &Setting, sql: &str) -> Option<Result<(), Error>> {
        // SQLite ignores some of them inside a transaction.
        if !self.live.is_empty() || !self.connection.is_autocommit() {
            return None;
        }
        let name = setting.name;
        let now = self.read_setting(name);
        if now.is_some() && now == setting.number() {
            self.remember(name, now);
            return Some(Ok(()));
        }
        self.book.budget.begin(Limit::None);
        let made = self.connection.execute_batch(sql).map_err(Error::from);
        if let Err(error) = &made
            && self.must_wait(error)
        {
            return None;
        }
        self.book.written.room = None;
        self.forget();
        self.remember(name, now);
        Some(made)
    }

    /// Whether nothing can tell that a prepared setting did not run. All that
    /// would do is make SQLite compile every statement again, this one too.
    fn changes_nothing(&mut self, setting: &Setting, compiled: &Arc<Compiled>) -> bool {
        let is_alone = self.live.is_empty()
            && matches!(&self.pinned[..], [(pinned, _)] if Arc::ptr_eq(pinned, compiled));
        let nothing = is_alone
            && setting.expires()
            && self.connection.is_autocommit()
            && setting.number().is_some()
            && self.read_setting(setting.name) == setting.number();
        if nothing {
            self.pinned.clear();
        }
        nothing
    }

    /// Notes what a setting was before this session, and the ones before it
    /// that left theirs.
    fn remember(&mut self, name: &'static str, before: Option<i64>) {
        let settings = &mut self.book.settings;
        if settings.made.iter().any(|(made, _)| *made == name) {
            return;
        }
        let inherited = settings
            .inherited
            .iter()
            .position(|(made, _)| *made == name);
        let before = inherited
            .map(|place| settings.inherited.remove(place).1)
            .or(before);
        match before {
            Some(before) => settings.made.push((name, before)),
            None => self.book.clean = false,
        }
    }

    /// Changes `PDO::ATTR_TIMEOUT`.
    pub fn set_timeout(&mut self, milliseconds: u64, home: bool) -> Result<(), Error> {
        self.book.timeout = milliseconds;
        if !home {
            self.connection
                .busy_timeout(Duration::from_millis(milliseconds))?;
        }
        Ok(())
    }

    /// Runs `PRAGMA busy_timeout` on the worker.
    fn set_own_timeout(&mut self, sql: &str) -> Result<(), Error> {
        self.show_timeout();
        let set = self.connection.execute_batch(sql).map_err(Error::from);
        self.hide_timeout(true);
        set
    }

    /// Gives SQLite the timeout, for `PRAGMA busy_timeout`.
    fn show_timeout(&self) {
        let _ = self
            .connection
            .busy_timeout(Duration::from_millis(self.book.timeout));
    }

    fn hide_timeout(&mut self, home: bool) {
        self.read_timeout();
        if home {
            let _ = self.connection.busy_timeout(Duration::ZERO);
        }
    }

    /// Learns the timeout that a pragma may have set.
    fn read_timeout(&mut self) {
        if let Some(timeout) = self.read_setting("busy_timeout") {
            self.book.timeout = u64::try_from(timeout).unwrap_or(0);
        }
    }

    fn read_setting(&self, name: &str) -> Option<i64> {
        self.connection
            .query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .ok()
    }

    /// Undoes what the session before set and this one did not.
    fn undo_settings(&mut self) {
        while let Some((name, before)) = self.book.settings.inherited.pop() {
            if self.read_setting(name) == Some(before) {
                continue;
            }
            let undone = self
                .connection
                .execute_batch(&format!("PRAGMA {name} = {before}"));
            self.book.clean &= undone.is_ok();
            self.book.written.room = None;
            self.forget();
        }
    }

    fn forget(&mut self) {
        self.resting.clear();
        self.book.forget(&self.connection);
    }

    /// Whether SQLite's view of the file outlives a cursor that is stopped, so
    /// that it can start again. For that another statement stays at a row for
    /// as long as there are cursors that keep the locks anyway.
    fn hold(&mut self) -> bool {
        if self.is_anchored || !self.connection.is_autocommit() || !self.is_reading() {
            return true;
        }
        let anchor = self.anchor.get_or_insert_with(|| {
            Walk::new(
                self.connection.clone(),
                self.book.budget.clone(),
                "SELECT 1 FROM main.sqlite_schema".into(),
                false,
            )
        });
        let held = anchor.start(Bound::default(), false, Want::Rows(1), Batch::default());
        self.is_anchored = matches!(held.outcome, Outcome::Paused);
        if matches!(held.outcome, Outcome::Failed(_)) {
            self.anchor = None;
        }
        self.is_anchored
    }

    /// To call when a cursor ended.
    fn settle(&mut self) {
        if !self.is_anchored {
            return;
        }
        self.book.budget.begin(Limit::None);
        let schema = self.book.schema;
        let mut live = self.live.iter();
        if live.any(|live| live.compiled.shape(&self.connection, schema).locks) {
            return;
        }
        self.is_anchored = false;
        if let Some(anchor) = &mut self.anchor {
            anchor.resume(Want::Stop, Batch::default());
        }
    }
}

impl Settings {
    /// Leaves the settings for the next session.
    pub fn hand_over(&mut self) {
        self.inherited.append(&mut self.made);
    }
}

pub(crate) fn is_kept(class: &Class) -> bool {
    matches!(
        class,
        Class::Read | Class::Write | Class::Begin | Class::End
    )
}

/// Why a backup cannot write to a connection.
pub(crate) fn in_use() -> Error {
    Error {
        code: SQLITE_LOCKED,
        message: "destination has outstanding prepared statements".into(),
    }
}
