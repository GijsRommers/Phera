//! A walk over the rows of one execution, which stops between two rows:
//! `$s->execute(); $s->fetch()` steps once per fetch and keeps the read lock.
//! After the last row it keeps SQLite's statement for the next execution.
//!
//! SQLite's rows borrow their statement and that borrows the connection. A
//! future can hold all three across calls. It waits only for the next call
//! and never for a waker, so it is polled directly.

use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use rusqlite::{Connection, StatementStatus};

use crate::budget::Budget;
use crate::compiled::Held;
use crate::{Batch, Description, Error};

/// The values of a statement's parameters in one row. It is empty if none was
/// ever set, and SQLite takes them as NULL.
pub(crate) type Bound = Arc<Batch>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Want {
    /// At most so many rows.
    Rows(u64),
    /// Every row, with a pause when the budget or the batch is used up.
    All,
    /// The same with only the cells of this column.
    Column(usize),
    /// To pass so many rows without reading them.
    Skip(u64),
    /// To pass every row, for `exec('SELECT ...')`.
    Drain,
    /// To end before the last row.
    Stop,
}

pub(crate) enum Outcome {
    /// It stopped at a row; there may be more.
    Paused,
    Done,
    Failed(Error),
}

pub(crate) struct Walked {
    pub outcome: Outcome,
    /// How many rows it passed in this call.
    pub rows: u64,
    pub batch: Batch,
    /// The columns, if the first step showed other ones than the caller
    /// knows. SQLite can compile a statement again in that step, also if it
    /// returns no row.
    pub recompiled: Option<Description>,
    /// The columns of the result, after a first step.
    pub description: Option<Arc<Description>>,
    /// The number of rows that the last writing statement changed.
    pub changes: u64,
}

impl Walked {
    fn new(outcome: Outcome, batch: Batch) -> Self {
        Self {
            outcome,
            rows: 0,
            batch,
            recompiled: None,
            description: None,
            changes: 0,
        }
    }

    pub fn done(batch: Batch) -> Self {
        Self::new(Outcome::Done, batch)
    }

    pub fn failed(error: Error, batch: Batch) -> Self {
        Self::new(Outcome::Failed(error), batch)
    }
}

#[derive(Default)]
struct Port {
    /// The values of the next execution.
    bound: Cell<Option<Bound>>,
    /// Whether the caller does not know the columns.
    unknown: Cell<bool>,
    want: Cell<Option<Want>>,
    /// Whether the execution is over.
    over: Cell<bool>,
    rows: Cell<u64>,
    batch: RefCell<Batch>,
    recompiled: Cell<Option<Description>>,
}

pub(crate) struct Walk {
    task: Pin<Box<dyn Future<Output = Error>>>,
    port: Rc<Port>,
    /// Whether the statement, as it is compiled now, may stay at a row on the
    /// worker. The engine finds that out once.
    pub stays: bool,
}

impl Walk {
    /// `keep` is for `Held::first`.
    pub fn new(connection: Rc<Connection>, budget: Arc<Budget>, sql: Arc<str>, keep: bool) -> Self {
        let port = Rc::<Port>::default();
        let task = Box::pin(walk(connection, budget, sql, keep, port.clone()));
        Self {
            task,
            port,
            stays: false,
        }
    }

    /// Compiles the statement before its first execution, which `start` does
    /// otherwise.
    pub fn compile(&mut self) -> Result<Description, Error> {
        self.port.unknown.set(true);
        match self.poll() {
            Poll::Ready(error) => Err(error),
            Poll::Pending => Ok(self
                .port
                .recompiled
                .take()
                .unwrap_or_else(Description::empty)),
        }
    }

    /// Starts an execution and walks. The last one has to be over.
    pub fn start(&mut self, bound: Bound, unknown: bool, want: Want, batch: Batch) -> Walked {
        self.port.bound.set(Some(bound));
        self.port.unknown.set(unknown);
        self.port.over.set(false);
        self.resume(want, batch)
    }

    /// Walks on, and adds the rows to `batch`. Not to call again after an
    /// outcome other than `Paused`; after `Done` it can `start` again.
    pub fn resume(&mut self, want: Want, batch: Batch) -> Walked {
        self.port.want.set(Some(want));
        self.port.rows.set(0);
        self.port.batch.replace(batch);
        let polled = self.poll();
        Walked {
            outcome: match polled {
                Poll::Pending if self.port.over.get() => Outcome::Done,
                Poll::Pending => Outcome::Paused,
                Poll::Ready(error) => Outcome::Failed(error),
            },
            rows: self.port.rows.get(),
            batch: self.port.batch.take(),
            recompiled: self.port.recompiled.take(),
            description: None,
            changes: 0,
        }
    }

    fn poll(&mut self) -> Poll<Error> {
        self.task
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
    }
}

impl Port {
    async fn next(&self) -> Want {
        poll_fn(|_| self.want.take().map_or(Poll::Pending, Poll::Ready)).await
    }

    async fn bound(&self) -> Bound {
        poll_fn(|_| self.bound.take().map_or(Poll::Pending, Poll::Ready)).await
    }

    fn look(&self, statement: &rusqlite::Statement<'_>) {
        if statement.reset_status(StatementStatus::RePrepare) != 0 || self.unknown.get() {
            self.recompiled.set(Some(Description::read(statement)));
        }
    }
}

/// Runs a statement again and again, until it fails.
async fn walk(
    connection: Rc<Connection>,
    budget: Arc<Budget>,
    sql: Arc<str>,
    keep: bool,
    port: Rc<Port>,
) -> Error {
    let mut statement = match Held::first(&connection, &sql, keep) {
        Ok(Some(statement)) => statement,
        Ok(None) => return Error::no_statement(),
        Err(error) => return error.into(),
    };
    if port.unknown.get() {
        port.recompiled.set(Some(Description::read(&statement)));
    }
    let mut bound = port.bound().await;
    loop {
        if let Err(error) = execute(&mut statement, bound, &budget, &port).await {
            return error;
        }
        port.over.set(true);
        bound = port.bound().await;
    }
}

async fn execute(
    statement: &mut rusqlite::Statement<'_>,
    bound: Bound,
    budget: &Budget,
    port: &Port,
) -> Result<(), Error> {
    if bound.is_empty() {
        statement.clear_bindings();
    }
    for (index, value) in bound.cells().enumerate() {
        statement.raw_bind_parameter(index + 1, value)?;
    }
    // The next execution can fill it again.
    drop(bound);
    let mut want = port.next().await;
    let width = statement.column_count();
    let mut first = true;
    let mut rows = statement.raw_query();
    loop {
        let row = rows.next();
        if first {
            first = false;
            // After the last row the statement is no longer part of `rows`.
            if let Ok(Some(row)) = &row {
                port.look(row.as_ref());
            }
        }
        let Some(row) = row? else {
            break;
        };
        port.rows.set(port.rows.get() + 1);
        let rest = match want {
            Want::Drain => continue,
            Want::Stop => return Ok(()),
            Want::Skip(count) => {
                let rest = count.saturating_sub(1);
                want = Want::Skip(rest);
                rest
            }
            Want::Rows(_) | Want::All | Want::Column(_) => {
                // A statement that was compiled again can have other columns.
                let width = if width == 0 {
                    0
                } else {
                    row.as_ref().column_count()
                };
                let mut batch = port.batch.borrow_mut();
                match want {
                    Want::Column(index) if index < width => {
                        batch.start_row(1);
                        batch.push(row.get_ref(index)?);
                    }
                    _ => {
                        batch.start_row(width);
                        for index in 0..width {
                            batch.push(row.get_ref(index)?);
                        }
                    }
                }
                match &mut want {
                    Want::Rows(count) => {
                        *count = count.saturating_sub(1);
                        *count
                    }
                    _ => u64::from(!budget.should_pause()),
                }
                .min(u64::from(!batch.is_full()))
            }
        };
        if rest == 0 {
            want = port.next().await;
            if want == Want::Stop {
                return Ok(());
            }
        }
    }
    drop(rows);
    if port.rows.get() == 0 {
        port.look(statement);
    }
    Ok(())
}
