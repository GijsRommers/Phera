//! `$s = $pdo->prepare($sql)`. A statement that is not running holds nothing
//! of SQLite: its text finds the compiled one again, and its values are here.

use std::cell::{Cell as StdCell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use phera_extension_api::{Context, Object};
use rusqlite::Connection;

use crate::compiled::{Compiled, Held};
use crate::connection::{Closing, Local, next_number};
use crate::engine::{Answer, Op, Tried};
use crate::tokens::{Kind, tokens};
use crate::walk::{Bound, Outcome, Walked, Want};
use crate::{Batch, Cell, CellRef, Description, Error, Execution, Values};

/// How long a program that is not PHP waits for the cursor of a statement that
/// went away. Only the commit of `INSERT ... RETURNING` can take longer.
const PATIENCE: Duration = Duration::from_secs(1);

#[derive(Clone)]
pub struct Statement {
    pub description: Arc<Description>,
    inner: Rc<Inner>,
}

struct Inner {
    /// Keeps the connection open.
    local: Rc<Local>,
    compiled: Arc<Compiled>,
    key: u64,
    bound: RefCell<Bound>,
    /// The buffers of earlier values, for the next ones.
    spare: RefCell<Batch>,
    /// The columns of the last result, which are others after `ALTER TABLE`.
    result: RefCell<Arc<Description>>,
    busy: StdCell<bool>,
    /// Whether an error ended the cursor after its first row.
    broken: StdCell<bool>,
}

/// What `start` and `next` found. The rows are in their batch.
#[derive(Clone, Copy, Debug)]
pub struct Progress {
    /// Whether there can be more rows.
    pub paused: bool,
    /// `sqlite3_changes()` after the first step.
    pub changes: u64,
}

impl Statement {
    pub(crate) fn new(local: Rc<Local>, compiled: Arc<Compiled>) -> Self {
        Self {
            description: compiled.description.clone(),
            inner: Rc::new(Inner {
                local,
                key: next_number(),
                bound: RefCell::default(),
                spare: RefCell::default(),
                result: RefCell::new(compiled.description.clone()),
                busy: StdCell::new(false),
                broken: StdCell::new(false),
                compiled,
            }),
        }
    }

    /// See `Database::work_for`.
    #[inline]
    pub fn work_for(&self, context: &mut dyn Context, object: &Object) {
        self.inner.local.work_for(context, object);
    }

    pub fn busy(&self) -> bool {
        self.inner.busy.get()
    }

    /// Whether an error ended the cursor after its first row. SQLite starts
    /// such a statement again if someone asks for its next row.
    pub fn is_broken(&self) -> bool {
        self.inner.broken.get()
    }

    /// Whether the text had no statement, but only spaces, comments and
    /// semicolons. It runs with `Error::no_statement()`.
    pub fn is_empty(&self) -> bool {
        self.inner.compiled.empty
    }

    /// Whether this is an `ATTACH` or `VACUUM INTO`, which needs the
    /// request's directory when it runs.
    pub fn names_files(&self) -> bool {
        self.inner.compiled.located.is_some()
    }

    /// See `Database::set_directory`.
    pub fn set_directory(&self, directory: Option<&Path>) {
        self.inner.local.files().set_directory(directory);
    }

    /// The columns of the last execution.
    pub fn result(&self) -> Arc<Description> {
        self.inner.result.borrow().clone()
    }

    /// Room for the values of the next execution.
    pub fn values(&self) -> Values {
        Values::new(self.description.parameters.len(), self.inner.spare.take())
    }

    fn listed(&self, bindings: &[(usize, Cell)]) -> Result<Values, Error> {
        let mut values = self.values();
        for (number, value) in bindings {
            let index = number.checked_sub(1).ok_or_else(Error::out_of_range)?;
            values.set(index, value.as_ref())?;
        }
        Ok(values)
    }

    fn set(&self, values: Values) -> Result<(), Error> {
        if values.is_empty() {
            self.inner.spare.replace(values.into_batch());
            return Ok(());
        }
        let mut bound = self.inner.bound.borrow_mut();
        let new = values.over(&bound)?;
        match Arc::get_mut(&mut bound) {
            Some(bound) => {
                let mut old = std::mem::replace(bound, new);
                old.clear();
                self.inner.spare.replace(old);
            }
            None => *bound = Arc::new(new),
        }
        Ok(())
    }

    fn run(&self, batch: Batch) -> Op {
        Op::Run {
            key: self.inner.key,
            compiled: self.inner.compiled.clone(),
            bound: self.inner.bound.borrow().clone(),
            want: Want::Rows(1),
            batch,
        }
    }

    /// Runs the statement up to its first row, on this thread if it can.
    /// `None` if it has to be `start`ed, with `batch` as it was.
    pub fn try_start(&self, values: Values, batch: &mut Batch) -> Result<Option<Progress>, Error> {
        self.stop_first();
        self.set(values)?;
        if self.is_empty() {
            return Err(Error::no_statement());
        }
        batch.clear();
        match self.inner.local.at_once(self.run(std::mem::take(batch))) {
            Tried::Done(answer) => self.took(answer, batch).map(Some),
            Tried::Refused(op) => {
                *batch = op.into_batch();
                Ok(None)
            }
        }
    }

    /// Runs the statement up to its first row. The cursor stays open for
    /// `next` until the last row.
    pub async fn start(&self, values: Values, batch: &mut Batch) -> Result<Progress, Error> {
        self.stop_first();
        self.set(values)?;
        if self.is_empty() {
            return Err(Error::no_statement());
        }
        batch.clear();
        let op = self.run(std::mem::take(batch));
        // Until the answer: whoever is cancelled meanwhile leaves a cursor.
        self.inner.busy.set(true);
        let answer = self.inner.local.ask(op).await?;
        self.took(answer, batch)
    }

    /// Adds the next rows to `batch`: at most `limit`, or if there is none,
    /// as many as take a short time. `None` if it has to wait for them.
    pub fn try_next(
        &self,
        limit: Option<u64>,
        batch: &mut Batch,
    ) -> Result<Option<Progress>, Error> {
        if !self.busy() {
            return Ok(Some(Progress::OVER));
        }
        self.try_walk(limit.map_or(Want::All, Want::Rows), batch)
    }

    /// Like `try_next` without a limit, but only with the cells of one
    /// column, which is counted from 0.
    pub fn try_column(&self, column: usize, batch: &mut Batch) -> Result<Option<Progress>, Error> {
        if !self.busy() {
            return Ok(Some(Progress::OVER));
        }
        self.try_walk(Want::Column(column), batch)
    }

    fn try_walk(&self, want: Want, batch: &mut Batch) -> Result<Option<Progress>, Error> {
        let op = self.walk(want, std::mem::take(batch));
        match self.inner.local.at_once(op) {
            Tried::Done(answer) => self.walked(answer, batch).map(Some),
            Tried::Refused(op) => {
                *batch = op.into_batch();
                Ok(None)
            }
        }
    }

    /// Adds the next rows to `batch`, like `try_next`.
    pub async fn next(&self, limit: Option<u64>, batch: &mut Batch) -> Result<Progress, Error> {
        if !self.busy() {
            return Ok(Progress::OVER);
        }
        let want = limit.map_or(Want::All, Want::Rows);
        let op = self.walk(want, std::mem::take(batch));
        let answer = self.inner.local.ask(op).await?;
        self.walked(answer, batch)
    }

    fn walked(&self, answer: Answer, batch: &mut Batch) -> Result<Progress, Error> {
        let progress = self.took(answer, batch);
        self.inner.broken.set(progress.is_err());
        progress
    }

    fn walk(&self, want: Want, batch: Batch) -> Op {
        Op::Walk {
            key: self.inner.key,
            want,
            batch,
        }
    }

    fn took(&self, answer: Answer, batch: &mut Batch) -> Result<Progress, Error> {
        let Answer::Walked(walked) = answer else {
            return Err(Error::closed());
        };
        let Walked {
            outcome,
            batch: rows,
            description,
            changes,
            ..
        } = walked;
        *batch = rows;
        if let Some(description) = description {
            self.inner.result.replace(description);
        }
        let paused = matches!(outcome, Outcome::Paused);
        self.inner.busy.set(paused);
        match outcome {
            Outcome::Failed(error) => Err(error),
            Outcome::Paused | Outcome::Done => Ok(Progress { paused, changes }),
        }
    }

    /// Ends the cursor before the next operation of this connection.
    fn stop_first(&self) -> Option<Closing> {
        self.inner.broken.set(false);
        if !self.inner.busy.replace(false) {
            return None;
        }
        self.inner.local.close_cursor(self.inner.key)
    }

    /// Ends the cursor and waits until it gave up its lock.
    pub async fn stop(&self) {
        if let Some(closing) = self.stop_first() {
            closing.trip.over().await;
        }
    }

    /// Like `stop`, or `false` if it has to wait for a thread.
    pub fn try_stop(&self) -> bool {
        if self.inner.busy.get() && !self.inner.local.try_close_cursor(self.inner.key) {
            return false;
        }
        self.inner.broken.set(false);
        self.inner.busy.set(false);
        true
    }

    /// Runs the statement and returns its first row, if any; the cursor
    /// stays open for `fetch` until the last row.
    pub async fn execute(&self, bindings: Vec<(usize, Cell)>) -> Result<Execution, Error> {
        let mut batch = Batch::default();
        let progress = self.start(self.listed(&bindings)?, &mut batch).await?;
        let first = batch.owned_rows().pop();
        Ok(Execution {
            description: self.result(),
            changes: if first.is_some() { 0 } else { progress.changes },
            first,
        })
    }

    pub async fn fetch(&self) -> Result<Option<Vec<Cell>>, Error> {
        Ok(self.fetch_batch(1).await?.pop())
    }

    /// Reads all remaining rows.
    pub async fn fetch_all(&self) -> Result<Vec<Vec<Cell>>, Error> {
        let mut rows = Vec::new();
        let mut batch = Batch::default();
        while self.next(None, &mut batch).await?.paused {
            rows.append(&mut batch.owned_rows());
            batch.clear();
            // Other requests of the worker go first.
            tokio::task::yield_now().await;
        }
        rows.append(&mut batch.owned_rows());
        Ok(rows)
    }

    /// Reads up to `limit` rows. Fewer means that there are no more.
    pub async fn fetch_batch(&self, limit: usize) -> Result<Vec<Vec<Cell>>, Error> {
        let mut rows = Vec::new();
        let mut batch = Batch::default();
        while rows.len() < limit {
            let rest = (limit - rows.len()) as u64;
            let paused = self.next(Some(rest), &mut batch).await?.paused;
            rows.append(&mut batch.owned_rows());
            batch.clear();
            if !paused {
                break;
            }
        }
        Ok(rows)
    }

    pub async fn bind(&self, bindings: Vec<(usize, Cell)>) -> Result<(), Error> {
        self.stop().await;
        self.set(self.listed(&bindings)?)
    }

    pub async fn reset(&self) -> Result<(), Error> {
        self.stop().await;
        Ok(())
    }

    pub async fn clear(&self) -> Result<(), Error> {
        self.stop().await;
        self.inner.bound.take();
        Ok(())
    }

    /// The text of this statement, without what follows it in the SQL it
    /// was prepared from.
    pub async fn source(&self) -> Result<String, Error> {
        Ok(self.inner.compiled.source().to_owned())
    }

    pub async fn expanded_sql(&self) -> Result<Option<String>, Error> {
        if self.is_empty() {
            return Ok(None);
        }
        let compiled = self.inner.compiled.clone();
        if compiled.description.parameters.is_empty() {
            return Ok(Some(compiled.source().to_owned()));
        }
        let bound = self.inner.bound.borrow().clone();
        self.inner
            .local
            .look(move |engine, _| {
                let mut statement = match Held::of(engine.connection(), &compiled) {
                    Ok(Some(statement)) => statement,
                    Ok(None) => return Ok(None),
                    // Its table can be gone by now.
                    Err(_) => return Ok(Some(expand(engine.connection(), &compiled, &bound)?)),
                };
                for (index, value) in bound.cells().enumerate() {
                    statement.raw_bind_parameter(index + 1, value)?;
                }
                Ok(statement
                    .expanded_sql()
                    .map(|text| match &compiled.located {
                        Some(located) => located.expanded(&text),
                        None => text,
                    }))
            })
            .await?
    }
}

/// The text with its values, as SQLite writes them.
fn expand(connection: &Connection, compiled: &Compiled, bound: &Batch) -> Result<String, Error> {
    let source = compiled.source();
    let names = &compiled.description.parameters;
    let mut text = String::with_capacity(source.len());
    let mut copied = 0;
    let mut last = 0;
    for token in tokens(source).filter(|token| token.kind == Kind::Parameter) {
        let name = &source[token.start..token.end];
        let number = match name.strip_prefix('?') {
            Some("") => last + 1,
            Some(number) => number.parse().unwrap_or(0),
            None => names
                .iter()
                .position(|other| other.as_deref() == Some(name))
                .map_or(0, |index| index + 1),
        };
        last = last.max(number);
        text.push_str(&source[copied..token.start]);
        copied = token.end;
        let value = bound.cells().nth(number.wrapping_sub(1));
        match value.unwrap_or(CellRef::Null) {
            CellRef::Null => text.push_str("NULL"),
            CellRef::Integer(value) => text.push_str(&value.to_string()),
            CellRef::Real(value) => {
                let value: String =
                    connection
                        .query_row("SELECT printf('%!.15g', ?)", [value], |row| row.get(0))?;
                text.push_str(&value);
            }
            CellRef::Text(value) => {
                let end = value.iter().position(|byte| *byte == 0);
                let value = String::from_utf8_lossy(&value[..end.unwrap_or(value.len())]);
                text.push('\'');
                text.push_str(&value.replace('\'', "''"));
                text.push('\'');
            }
            CellRef::Blob(value) => {
                text.push_str("x'");
                for byte in value {
                    text.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
                    text.push(char::from_digit(u32::from(byte & 15), 16).unwrap_or('0'));
                }
                text.push('\'');
            }
        }
    }
    text.push_str(&source[copied..]);
    Ok(text)
}

impl Progress {
    const OVER: Self = Self {
        paused: false,
        changes: 0,
    };
}

impl Drop for Inner {
    fn drop(&mut self) {
        if self.busy.get()
            && let Some(closing) = self.local.close_cursor(self.key)
            && closing.is_next
        {
            let end = Instant::now() + PATIENCE;
            self.local.wait_for(closing.trip, Some(end));
        }
    }
}
