//! `fetch()` awaits the next SQLite row; MySQL and PostgreSQL retain their existing paths.

use crate::constants::{FETCH_CLASS, FETCH_PROPS_LATE};
use crate::drivers::Prepared;
use crate::drivers::sqlite::statement::{finish, take_rows};
use crate::fetch_class::Caller;
use crate::statement::{Statement, state};
use crate::stream_fetch::Reader;
use phera_extension_api::Flag;
use phera_extension_api::value::Shared;
use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value,
};
use phera_sqlite::{Batch, Progress};
use std::cell::RefCell;

async fn fill(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    all: bool,
    reader: Reader,
) -> NativeResult {
    let state = state(this)?;
    let handle = match &state.borrow().prepared {
        Prepared::Sqlite(handle) => Some(handle.clone()),
        _ => None,
    };
    let Some(handle) = handle else {
        return crate::stream_fetch::fill(context, &state, all, reader).await;
    };
    if !all && state.borrow().has_row() {
        return Ok(Value::Null);
    }
    let failed = state.borrow_mut().sqlite_failed.take();
    if let Some(error) = failed {
        return match keep(context, &state, Err(error), Batch::default(), all, reader) {
            Err(result) => result,
            Ok(_) => Ok(Value::Null),
        };
    }
    if handle.is_broken() {
        let mut batch = Batch::default();
        let started = handle.start(handle.values(), &mut batch).await;
        let started = match started {
            Ok(_) => finish(context, &state, &handle, started, batch, reader.method())?,
            Err(error) => {
                return reader.fail(context, &state, crate::drivers::sqlite::error(error));
            }
        };
        let failed = matches!(started, Value::Boolean(Flag::False));
        if all && failed {
            return Ok(Value::from(PhpArray::new()));
        }
        if !all {
            return Ok(started);
        }
    }
    if !handle.busy() {
        // `fetchAll()` can still have the first row here.
        if !state.borrow().has_row() {
            state.borrow_mut().sqlite_batch.clear();
        }
        return Ok(Value::Null);
    }
    loop {
        let mut batch = room(&state);
        let read = handle.next((!all).then_some(1), &mut batch).await;
        let more = match keep(context, &state, read, batch, all, reader) {
            Ok(more) => more,
            Err(result) => return result,
        };
        if !more {
            return Ok(Value::Null);
        }
        // Other requests of this worker go first.
        tokio::task::yield_now().await;
    }
}

/// An empty batch for the next rows. The rows that nobody fetched yet stay
/// before it.
fn room(state: &RefCell<Statement>) -> Batch {
    let mut statement = state.borrow_mut();
    take_rows(&mut statement);
    std::mem::take(&mut statement.sqlite_batch)
}

/// Gives the statement the rows that were read. Whether there are more to
/// read, or what the method returns for an error.
pub fn keep(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    read: Result<Progress, phera_sqlite::Error>,
    batch: Batch,
    all: bool,
    reader: Reader,
) -> Result<bool, NativeResult> {
    let progress = match read {
        Ok(progress) => progress,
        Err(error) => {
            if all {
                let mut statement = state.borrow_mut();
                take_rows(&mut statement);
                statement.rows.values.clear();
                statement.cursor = 0;
            }
            return Err(reader.fail(context, state, crate::drivers::sqlite::error(error)));
        }
    };
    let mut statement = state.borrow_mut();
    statement.sqlite_batch = batch;
    statement.sqlite_row = 0;
    Ok(all && progress.paused)
}

pub fn fetch<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        state(this.as_ref())?.borrow_mut().forget_error();
        if matches!(
            fill(
                context,
                this.as_ref(),
                false,
                Reader::Method("PDOStatement::fetch")
            )
            .await?,
            Value::Boolean(Flag::False)
        ) {
            return Ok(Value::Bool(false));
        }
        filled(context, this.as_ref(), &args, Some("PDOStatement->fetch")).await
    })
}

/// The next row in the statement's fetch mode, or `None` after the last one.
/// `fetch()` cannot tell that end from a column that holds `false`.
pub async fn next_row(
    context: &mut dyn Context,
    this: &Shared<Object>,
) -> Result<Option<Value>, NativeError> {
    if matches!(
        fill(context, Some(this), false, Reader::Loop).await?,
        Value::Boolean(Flag::False)
    ) || !state(Some(this))?.borrow().has_row()
    {
        return Ok(None);
    }
    filled(context, Some(this), &[], None).await.map(Some)
}

const FETCH_LATE: i64 = FETCH_CLASS | FETCH_PROPS_LATE;

async fn filled(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    args: &[Value],
    method: Option<&'static str>,
) -> NativeResult {
    let given = phera_extension_api::args::int(args, 0).unwrap_or(0);
    // The class takes this flag, see `with_flags_of`.
    let how = match given {
        FETCH_LATE => FETCH_CLASS,
        how => how,
    };
    let (mode, row_class) = {
        let state = state(this)?;
        let statement = state.borrow();
        (statement.fetch, statement.row_class.clone())
    };
    if matches!(
        crate::fetch::FetchMode::parse(how, mode)?,
        crate::fetch::FetchMode::Class
    ) {
        let row_class = row_class.ok_or_else(|| {
            crate::errors::exception(
                "SQLSTATE[HY000]: General error: No fetch class specified",
                None,
                0,
            )
        })?;
        let caller = Caller::new(method, this, args);
        return row_class.with_flags_of(given).next(context, caller).await;
    }
    crate::fetch::fetch(context, this, args)
}

pub fn column<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        state(this.as_ref())?.borrow_mut().forget_error();
        fill(
            context,
            this.as_ref(),
            false,
            Reader::Method("PDOStatement::fetchColumn"),
        )
        .await?;
        crate::fetch::column(context, this.as_ref(), &args)
    })
}

pub fn object<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        state(this.as_ref())?.borrow_mut().forget_error();
        fill(
            context,
            this.as_ref(),
            false,
            Reader::Method("PDOStatement::fetchObject"),
        )
        .await?;
        crate::fetch_class::RowClass::object(context, this.as_ref(), &args).await
    })
}

pub fn all<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        state(this.as_ref())?.borrow_mut().forget_error();
        let read = fill(context, this.as_ref(), true, Reader::All).await?;
        if matches!(read, Value::Array(_)) {
            return Ok(read);
        }
        let caller = Caller::new(Some("PDOStatement->fetchAll"), this.as_ref(), &args);
        if let Some(class) =
            crate::fetch_class::RowClass::configured(context, &args, 0, "PDOStatement::fetchAll")
                .await?
        {
            return class.all(context, caller).await;
        }
        if phera_extension_api::args::int(&args, 0).unwrap_or(0) == 0 {
            let class = {
                let state = state(this.as_ref())?;
                let statement = state.borrow();
                match statement.fetch {
                    crate::fetch::FetchMode::Class => statement.row_class.clone(),
                    _ => None,
                }
            };
            if let Some(class) = class {
                return class.all(context, caller).await;
            }
        }
        crate::fetch_all::all(context, this.as_ref(), &args)
    })
}

pub fn set_mode<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move { crate::fetch::set_mode(context, this.as_ref(), &arguments).await })
}

pub fn close<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = state(this.as_ref())?;
        let handle = match &state.borrow().prepared {
            Prepared::Sqlite(handle) => Some(handle.clone()),
            _ => None,
        };
        if let Some(handle) = handle {
            handle.stop().await;
        }
        crate::stream_fetch::close(context, &state).await?;
        crate::statement::close(context, this.as_ref(), &args)
    })
}
