//! Live cursors: `$s->execute(); $s->fetch()` steps once per fetch and retains read locks.
//! The statement borrows its connection inside a local task on the database thread.

use crate::paths::Files;
use crate::tokens::first_statement_end;
use crate::{Cell, Description, Error, Execution};
use rusqlite::{Connection, Rows};
use std::cell::Cell as StdCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::{mpsc, oneshot};

/// What the first statement of a text is prepared for. As in PHP, SQLite does
/// not look at the text after it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Start {
    /// `prepare()`.
    Prepare,
    /// PDO's `query()`: a read-only query takes its first step on the same
    /// worker turn.
    Query,
}

type Reply<T> = oneshot::Sender<Result<T, Error>>;

/// A direct query always retains its statement. Only a read-only query
/// can have a first step before the caller finishes setting up the object.
pub struct Query {
    pub statement: Statement,
    pub first: Option<Result<Execution, Error>>,
}

pub(crate) type Prepared = (
    Statement,
    Option<oneshot::Receiver<Result<Execution, Error>>>,
);
pub(crate) type PreparedReply = Reply<Prepared>;

enum Command {
    Execute(Vec<(usize, Cell)>, Reply<Execution>),
    Bind(Vec<(usize, Cell)>, Reply<()>),
    Fetch(Reply<Option<Vec<Cell>>>),
    FetchAll(Reply<Vec<Vec<Cell>>>),
    /// Reads up to `usize` rows in one thread hop; the reply is short when
    /// the cursor is exhausted.
    FetchBatch(usize, Reply<Vec<Vec<Cell>>>),
    Reset(Reply<()>),
    Clear(Reply<()>),
    Sql(Reply<Option<String>>),
    Source(Reply<String>),
}

#[derive(Clone)]
pub struct Statement {
    sender: mpsc::UnboundedSender<Command>,
    pub description: Description,
    busy: Arc<AtomicBool>,
    empty: bool,
    names_files: bool,
    // Keeps the connection actor alive until the last statement handle disappears.
    lifetime: Arc<crate::lifetime::CursorTask>,
}

impl Statement {
    pub fn busy(&self) -> bool {
        self.busy.load(Ordering::Acquire)
    }

    /// Whether the text had no statement, but only spaces, comments and
    /// semicolons. It runs with `Error::no_statement()`.
    pub fn is_empty(&self) -> bool {
        self.empty
    }

    /// Whether this is an `ATTACH` or `VACUUM INTO`, which needs the
    /// request's directory when it runs.
    pub fn names_files(&self) -> bool {
        self.names_files
    }

    /// See `Database::set_directory`.
    pub fn set_directory(&self, directory: Option<&Path>) {
        self.lifetime.database.set_directory(directory);
    }

    pub async fn bind(&self, bindings: Vec<(usize, Cell)>) -> Result<(), Error> {
        self.ask(|reply| Command::Bind(bindings, reply)).await
    }

    /// Runs the statement and returns its first row, if any; the cursor
    /// stays open for `fetch` until the last row.
    pub async fn execute(&self, bindings: Vec<(usize, Cell)>) -> Result<Execution, Error> {
        self.ask(|reply| Command::Execute(bindings, reply)).await
    }

    pub async fn fetch(&self) -> Result<Option<Vec<Cell>>, Error> {
        self.ask(Command::Fetch).await
    }

    /// Drains all remaining rows from the live cursor in a single thread hop.
    pub async fn fetch_all(&self) -> Result<Vec<Vec<Cell>>, Error> {
        self.ask(Command::FetchAll).await
    }

    /// Reads up to `limit` rows from the live cursor in a single thread hop.
    /// A reply shorter than `limit` means the cursor is exhausted.
    pub async fn fetch_batch(&self, limit: usize) -> Result<Vec<Vec<Cell>>, Error> {
        self.ask(|reply| Command::FetchBatch(limit, reply)).await
    }

    pub async fn reset(&self) -> Result<(), Error> {
        self.ask(Command::Reset).await
    }

    pub async fn clear(&self) -> Result<(), Error> {
        self.ask(Command::Clear).await
    }

    pub async fn expanded_sql(&self) -> Result<Option<String>, Error> {
        self.ask(Command::Sql).await
    }

    /// The text of this statement, without what follows it in the SQL it
    /// was prepared from.
    pub async fn source(&self) -> Result<String, Error> {
        self.ask(Command::Source).await
    }

    /// Sends a command to the statement's task on the database thread and
    /// waits for its reply. A closed database answers `Error::closed()`.
    async fn ask<T>(&self, command: impl FnOnce(Reply<T>) -> Command) -> Result<T, Error> {
        let (sender, receiver) = oneshot::channel();
        self.sender
            .send(command(sender))
            .map_err(|_| Error::closed())?;
        receiver.await.map_err(|_| Error::closed())?
    }
}

pub(crate) async fn serve(
    connection: Rc<Connection>,
    lifetime: Arc<crate::lifetime::CursorTask>,
    sql: String,
    start: Start,
    ready: PreparedReply,
    dirty: Rc<StdCell<bool>>,
    files: Arc<Files>,
) {
    let located = files.locate(&connection, &sql, false);
    let prepared = located.and_then(|located| {
        let text = located.as_ref().map_or(&sql, |located| &located.sql);
        Ok((first_statement(&connection, text)?, located))
    });
    let (mut statement, located) = match prepared {
        Ok((Some(statement), located)) => (statement, located),
        Ok((None, _)) => return serve_empty(lifetime, sql, ready).await,
        Err(error) => {
            dirty.set(true);
            let _ = ready.send(Err(error));
            return;
        }
    };
    let expanded = |statement: &rusqlite::Statement<'_>| {
        let text = statement.expanded_sql()?;
        Some(match &located {
            Some(located) => located.expanded(&text),
            None => text,
        })
    };
    let description = Description::read(&statement);
    let read_only = description.readonly && is_read_query(&sql);
    if !read_only {
        dirty.set(true);
    }
    let source = || match &located {
        Some(located) => located.source(&sql).to_owned(),
        None => sql[..first_statement_end(&sql)].to_owned(),
    };
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let busy = Arc::new(AtomicBool::new(false));
    // Parameters belong to the handle. Executions only need result metadata.
    let mut result = Description {
        columns: description.columns.clone(),
        parameters: Vec::new(),
        readonly: description.readonly,
        explain: description.explain,
    };
    let handle = Statement {
        busy: busy.clone(),
        empty: false,
        names_files: located.is_some(),
        sender,
        description,
        lifetime,
    };
    let mut pending = None;
    let first = (start == Start::Query && read_only).then(|| {
        let (reply, result) = oneshot::channel();
        pending = Some(Command::Execute(Vec::new(), reply));
        result
    });
    if ready.send(Ok((handle, first))).is_err() {
        return;
    }
    loop {
        let command = match pending.take() {
            Some(command) => command,
            None => match receiver.recv().await {
                Some(command) => command,
                None => break,
            },
        };
        busy.store(false, Ordering::Release);
        match command {
            Command::Execute(bindings, reply) => {
                let bound = bindings
                    .into_iter()
                    .try_for_each(|(index, value)| statement.raw_bind_parameter(index, value));
                if let Err(error) = bound {
                    let _ = reply.send(Err(error.into()));
                    continue;
                }
                let mut rows = statement.raw_query();
                match read(&mut rows) {
                    Ok(Some(first)) => {
                        busy.store(true, Ordering::Release);
                        let _ = reply.send(Ok(Execution {
                            description: result.after_step(rows.as_ref().expect("live cursor")),
                            first: Some(first),
                            changes: 0,
                        }));
                    }
                    Ok(None) => {
                        drop(rows);
                        let _ = reply.send(Ok(Execution {
                            description: result.after_step(&statement),
                            first: None,
                            changes: connection.changes(),
                        }));
                        continue;
                    }
                    Err(error) => {
                        let error = match &located {
                            Some(_) => files.restore(error),
                            None => error,
                        };
                        let _ = reply.send(Err(error));
                        continue;
                    }
                }
                // Dropping Rows resets SQLite. Keep it alive between fetch commands.
                while let Some(command) = receiver.recv().await {
                    match command {
                        Command::Fetch(reply) => {
                            let result = read(&mut rows);
                            let finished = !matches!(&result, Ok(Some(_)));
                            busy.store(!finished, Ordering::Release);
                            let _ = reply.send(result);
                            if finished {
                                break;
                            }
                        }
                        Command::FetchAll(reply) => {
                            let result = read_all(&mut rows);
                            busy.store(false, Ordering::Release);
                            let _ = reply.send(result);
                            break;
                        }
                        Command::FetchBatch(limit, reply) => {
                            let result = read_batch(&mut rows, limit);
                            let exhausted = matches!(&result, Ok(batch) if batch.len() < limit);
                            busy.store(!exhausted, Ordering::Release);
                            let _ = reply.send(result);
                            if exhausted {
                                break;
                            }
                        }
                        Command::Sql(reply) => {
                            let _ = reply.send(Ok(rows.as_ref().and_then(expanded)));
                        }
                        Command::Source(reply) => {
                            let _ = reply.send(Ok(source()));
                        }
                        command => {
                            pending = Some(command);
                            break;
                        }
                    }
                }
            }
            Command::Bind(bindings, reply) => {
                let result = bindings
                    .into_iter()
                    .try_for_each(|(index, value)| statement.raw_bind_parameter(index, value))
                    .map_err(Error::from);
                let _ = reply.send(result);
            }
            Command::Fetch(reply) => {
                let _ = reply.send(Ok(None));
            }
            Command::FetchAll(reply) => {
                let _ = reply.send(Ok(Vec::new()));
            }
            Command::FetchBatch(_, reply) => {
                let _ = reply.send(Ok(Vec::new()));
            }
            Command::Reset(reply) => {
                let _ = reply.send(Ok(()));
            }
            Command::Clear(reply) => {
                statement.clear_bindings();
                let _ = reply.send(Ok(()));
            }
            Command::Sql(reply) => {
                let _ = reply.send(Ok(expanded(&statement)));
            }
            Command::Source(reply) => {
                let _ = reply.send(Ok(source()));
            }
        }
    }
}

/// `prepare('-- later')` gives a statement that does nothing.
async fn serve_empty(
    lifetime: Arc<crate::lifetime::CursorTask>,
    sql: String,
    ready: PreparedReply,
) {
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let handle = Statement {
        busy: Arc::new(AtomicBool::new(false)),
        empty: true,
        names_files: false,
        sender,
        description: Description::empty(),
        lifetime,
    };
    if ready.send(Ok((handle, None))).is_err() {
        return;
    }
    while let Some(command) = receiver.recv().await {
        match command {
            Command::Execute(_, reply) => {
                let _ = reply.send(Err(Error::no_statement()));
            }
            Command::Fetch(reply) => {
                let _ = reply.send(Ok(None));
            }
            Command::FetchAll(reply) | Command::FetchBatch(_, reply) => {
                let _ = reply.send(Ok(Vec::new()));
            }
            Command::Bind(_, reply) | Command::Reset(reply) | Command::Clear(reply) => {
                let _ = reply.send(Ok(()));
            }
            Command::Sql(reply) => {
                let _ = reply.send(Ok(None));
            }
            Command::Source(reply) => {
                let _ = reply.send(Ok(sql.clone()));
            }
        }
    }
}

/// The first statement of `sql`, if it has one. `Connection::prepare` would
/// refuse a text with more statements, or with anything but a comment after
/// the first.
fn first_statement<'c>(
    connection: &'c Connection,
    sql: &str,
) -> rusqlite::Result<Option<rusqlite::Statement<'c>>> {
    use rusqlite::fallible_iterator::FallibleIterator;
    rusqlite::Batch::new(connection, sql).next()
}

fn read(rows: &mut Rows<'_>) -> Result<Option<Vec<Cell>>, Error> {
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let count = row.as_ref().column_count();
    let mut values = Vec::with_capacity(count);
    for index in 0..count {
        values.push(Cell::from_ref(row.get_ref(index)?));
    }
    Ok(Some(values))
}

fn read_all(rows: &mut Rows<'_>) -> Result<Vec<Vec<Cell>>, Error> {
    let mut batch = Vec::new();
    while let Some(row) = read(rows)? {
        batch.push(row);
    }
    Ok(batch)
}

/// Reads up to `limit` rows; a short batch means the cursor is exhausted.
fn read_batch(rows: &mut Rows<'_>, limit: usize) -> Result<Vec<Vec<Cell>>, Error> {
    let mut batch = Vec::with_capacity(limit.min(4096));
    while batch.len() < limit {
        match read(rows)? {
            Some(row) => batch.push(row),
            None => break,
        }
    }
    Ok(batch)
}

/// SQLite also labels ATTACH, transaction control and many pragmas
/// read-only. Only admit query forms, even after leading empty statements,
/// comments or a byte order mark (unrecognized prefixes just forgo reuse).
fn is_read_query(sql: &str) -> bool {
    let keyword = sql
        .trim_start()
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or_default();
    keyword.eq_ignore_ascii_case("SELECT")
        || keyword.eq_ignore_ascii_case("WITH")
        || keyword.eq_ignore_ascii_case("VALUES")
}
