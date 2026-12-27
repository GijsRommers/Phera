//! `mysqli_query($db, $sql, MYSQLI_USE_RESULT)` reads rows on demand.

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use phera_db_drivers::drivers::Driver;
use phera_db_drivers::drivers::mysql::StoredRows;
use phera_db_drivers::errors::DbError;
use phera_db_drivers::pool::Lease;
use phera_extension_api::{Context, NativeError, Object};

use super::{closed, handle};
use crate::connection;

/// The number of rows after an error, which PHP shows as -1.
pub const UNKNOWN: u64 = u64::MAX;

#[derive(Clone)]
pub struct Stream {
    pub connection: Weak<RefCell<connection::Connection>>,
    lease: Lease,
    pub owner: Arc<()>,
}

impl Stream {
    pub fn new(connection: &connection::Handle, lease: Lease) -> Self {
        Self {
            connection: Rc::downgrade(connection),
            lease,
            owner: Arc::new(()),
        }
    }

    /// The next row or `all` of them in the place of those in `rows`, how many
    /// came, and whether that was the end. An error is the error of the
    /// connection too.
    pub async fn read(
        &self,
        all: bool,
        rows: StoredRows,
    ) -> (StoredRows, usize, Result<bool, DbError>) {
        // `$result = (new mysqli(...))->query($sql, MYSQLI_USE_RESULT)` closes
        // the connection.
        let connection = self.connection.upgrade();
        let Some(connection) = connection.filter(|state| state.borrow().connected()) else {
            return (rows, 0, Err(crate::errors::out_of_sync()));
        };
        let owner = self.owner.clone();
        let read = connection::run(&self.lease, move |driver| {
            Box::pin(async move { Ok(driver.read_stored(&owner, all, rows).await) })
        });
        let read = read.await;
        let (rows, came, end) = read.unwrap_or_else(|error| (StoredRows::default(), 0, Err(error)));
        if let Err(error) = &end {
            connection.borrow_mut().error = Some(error.clone());
        }
        (rows, came, end)
    }

    /// Takes the next row in the place of those in `rows`, if the connection
    /// has it already. False has done nothing.
    pub fn read_arrived(&self, rows: &mut StoredRows) -> bool {
        let connection = self.connection.upgrade();
        let connected =
            connection.is_some_and(|state| state.try_borrow().is_ok_and(|state| state.connected()));
        let read = |driver: &mut Driver| match driver {
            Driver::Mysql(mysql) => mysql.read_arrived(&self.owner, rows),
            _ => false,
        };
        connected && self.lease.try_run(read) == Some(true)
    }

    pub fn complete(&self, affected: u64) {
        if let Some(connection) = self.connection.upgrade() {
            let mut state = connection.borrow_mut();
            let matches = state
                .pending_stream
                .as_ref()
                .is_some_and(|pending| pending.ptr_eq(&Arc::downgrade(&self.owner)));
            if matches {
                state.pending_stream = None;
                state.reply.affected = affected;
            }
        }
    }

    /// Skips the rows that are left. An error between them is not reported,
    /// but it is the last error of the connection.
    async fn close(self) -> Result<(), DbError> {
        let owner = self.owner.clone();
        let skipped = connection::run(&self.lease, move |driver| {
            Box::pin(async move { Ok(driver.close_stream(&owner).await) })
        })
        .await?;
        match skipped {
            Ok(()) => self.complete(0),
            Err(error) => {
                self.complete(UNKNOWN);
                connection::remember(&self.connection, error);
            }
        }
        Ok(())
    }
}

/// Reads the next row, or `all` that are left, from the server if it still has
/// to send them. The error is one that was reported, but not thrown.
pub async fn load(
    context: &mut dyn Context,
    object: &Object,
    all: bool,
    call: &str,
) -> Result<Option<DbError>, NativeError> {
    let handle = handle(object)?;
    let (stream, rows) = {
        let mut state = handle.borrow_mut();
        let result = state.as_mut().ok_or_else(closed)?;
        // `has_arrived` took it, and the row turned out to need this way.
        if !all && result.has_next() {
            return Ok(None);
        }
        let Some(stream) = result.stream.clone() else {
            return Ok(None);
        };
        let columns = result.rows.columns.clone();
        let rows = std::mem::replace(&mut result.rows, StoredRows::of(columns));
        (stream, rows)
    };
    let (rows, came, end) = stream.read(all, rows).await;
    let mut state = handle.borrow_mut();
    let result = state.as_mut().ok_or_else(closed)?;
    let valid = result
        .stream
        .as_ref()
        .is_some_and(|current| Arc::ptr_eq(&stream.owner, &current.owner));
    if !valid {
        return Err(NativeError::error(
            "mysqli_result cursor changed during fetch",
        ));
    }
    if let Some(count) = &mut result.stream_count {
        *count += came;
    }
    result.position = 0;
    if came == 0 {
        // The last row stays, for `lengths`.
        result.position = rows.len();
    }
    result.rows = rows;
    // Without a connection each fetch says so.
    let over = match &end {
        Ok(done) => *done,
        Err(error) => error.code != Some(2014),
    };
    if over {
        stream.complete(if end.is_ok() { 0 } else { UNKNOWN });
        result.stream = None;
    }
    drop(state);
    let Err(error) = end else {
        return Ok(None);
    };
    if let Err(thrown) = crate::errors::report(context, &error, call, false) {
        // Nobody gets the rows that `fetch_all()` read before the error.
        if let Some(result) = handle.borrow_mut().as_mut() {
            result.position = result.rows.len();
            result.last = result.position.checked_sub(1);
        }
        return Err(thrown);
    }
    Ok(Some(error))
}

pub async fn free(object: &Object) -> Result<(), NativeError> {
    let result = handle(object)?.borrow_mut().take().ok_or_else(closed)?;
    if let Some(stream) = result.stream {
        stream
            .close()
            .await
            .map_err(|error| NativeError::error(error.detail))?;
    }
    Ok(())
}

/// Validate arguments before consuming any row on the wire.
pub async fn execute<const OP: usize>(
    context: &mut dyn phera_extension_api::Context,
    object: &Object,
    arguments: &[phera_extension_api::Value],
    call: &str,
) -> phera_extension_api::NativeResult {
    use super::{ALL, ARRAY, COLUMN, FREE, Fetch};
    use phera_extension_api::{Value, args};
    if OP == FREE {
        free(object).await?;
        return Ok(Value::Null);
    }
    let arg = if call.starts_with("mysqli_result::") {
        1
    } else {
        2
    };
    if handle(object)?.borrow().is_none() {
        return Err(closed());
    }
    let index = args::int(arguments, 0).unwrap_or(if OP == ALL { 2 } else { 0 });
    if matches!(OP, ARRAY | ALL) {
        Fetch::parse(
            args::int(arguments, 0).unwrap_or(if OP == ALL { 2 } else { 3 }),
            call,
            arg,
        )?;
    }
    if OP == COLUMN {
        let result = handle(object)?;
        let state = result.borrow();
        let set = state.as_ref().ok_or_else(closed)?;
        set.column(index, call, arg)?;
    }
    let failed = load(context, object, OP == ALL, call).await?;
    if OP != ALL && failed.is_some() {
        return Ok(Value::Bool(false));
    }
    let answer = super::execute::<OP>(context, object, arguments, call);
    if let Some(error) = failed
        && let Some(result) = handle(object)?.borrow().as_ref()
    {
        connection::remember(&result.connection, error);
    }
    answer
}
