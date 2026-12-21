//! Live cursors: `$s->execute(); $s->fetch()` steps once per fetch and retains read locks.
//! The statement borrows its connection inside a local task on the database thread.

use crate::{Cell, Description, Error, Execution};
use rusqlite::{Connection, Rows};
use std::cell::Cell as StdCell;
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::{mpsc, oneshot};

type Reply<T> = oneshot::Sender<Result<T, Error>>;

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
}

#[derive(Clone)]
pub struct Statement {
    sender: mpsc::UnboundedSender<Command>,
    pub description: Description,
    busy: Arc<AtomicBool>,
    // Keeps the connection actor alive until the last statement handle disappears.
    _lifetime: Arc<crate::lifetime::CursorTask>,
}

impl Statement {
    pub fn busy(&self) -> bool {
        self.busy.load(Ordering::Acquire)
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
    ready: Reply<Statement>,
    dirty: Rc<StdCell<bool>>,
) {
    let mut statement = match connection.prepare(&sql) {
        Ok(statement) => statement,
        Err(error) => {
            dirty.set(true);
            let _ = ready.send(Err(error.into()));
            return;
        }
    };
    if !statement.readonly() || is_session_statement(&sql) {
        dirty.set(true);
    }
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let busy = Arc::new(AtomicBool::new(false));
    let description = Description::read(&statement);
    let mut cached_columns = Arc::clone(&description.columns);
    let handle = Statement {
        busy: busy.clone(),
        sender,
        description,
        _lifetime: lifetime,
    };
    if ready.send(Ok(handle)).is_err() {
        return;
    }
    let mut pending = None;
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
                let description = Description::read_columns_cached(&statement, &mut cached_columns);
                let mut rows = statement.raw_query();
                let first = read(&mut rows);
                let active = matches!(&first, Ok(Some(_)));
                busy.store(active, Ordering::Release);
                // `changes` is only read when there is no first row (PDO
                // turns it into `rowCount()`); a SELECT that returned a row
                // never looks at it. Skip the C FFI call for that case.
                let changes = if matches!(&first, Ok(None)) {
                    connection.changes()
                } else {
                    0
                };
                let result = first.map(|first| Execution {
                    description,
                    first,
                    changes,
                });
                let _ = reply.send(result);
                if !active {
                    continue;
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
                            let _ = reply.send(Ok(rows.as_ref().and_then(|s| s.expanded_sql())));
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
                let _ = reply.send(Ok(statement.expanded_sql()));
            }
        }
    }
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

/// Returns true if `sql` starts with a session-altering or transaction SQL
/// keyword (even when SQLite marks the statement read-only, such as `PRAGMA`
/// or `ATTACH`).
fn is_session_statement(sql: &str) -> bool {
    let mut rest = sql.as_bytes();
    loop {
        while let Some(&b) = rest.first() {
            if b.is_ascii_whitespace() {
                rest = &rest[1..];
            } else {
                break;
            }
        }
        if rest.starts_with(b"--") {
            match rest.iter().position(|&b| b == b'\n') {
                Some(nl) => rest = &rest[nl + 1..],
                None => return false,
            }
            continue;
        }
        if rest.starts_with(b"/*") {
            let Some(end) = rest[2..].windows(2).position(|w| w == b"*/") else {
                return true;
            };
            rest = &rest[2 + end + 2..];
            continue;
        }
        break;
    }
    let word_len = rest
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
        .count();
    let keyword = &rest[..word_len];
    matches!(
        keyword.to_ascii_uppercase().as_slice(),
        b"PRAGMA"
            | b"ATTACH"
            | b"DETACH"
            | b"VACUUM"
            | b"BEGIN"
            | b"COMMIT"
            | b"END"
            | b"ROLLBACK"
            | b"SAVEPOINT"
            | b"RELEASE"
            | b"ANALYZE"
            | b"REINDEX"
    )
}
