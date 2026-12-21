//! `fetch()` awaits the next SQLite row; MySQL and PostgreSQL retain their existing paths.

use crate::drivers::Prepared;
use crate::statement::{Statement, state};
use phera_extension_api::{Context, LocalFuture, NativeResult, Object, Value};
use std::rc::Rc;

/// Number of rows fetched per thread hop when the PDO row buffer runs dry.
/// Batching amortises the channel round-trip across many `fetch()` calls.
const FETCH_BATCH: usize = 64;

async fn fill(context: &mut dyn Context, this: Option<&Rc<Object>>, all: bool) -> NativeResult {
    let state = state(this)?;
    let handle = match &state.borrow().prepared {
        Prepared::Sqlite(handle) => Some(handle.clone()),
        _ => None,
    };
    let Some(handle) = handle else {
        return crate::stream_fetch::fill(context, &state, all).await;
    };
    if all {
        if !handle.busy() {
            return Ok(Value::Null);
        }
        match handle.fetch_all().await {
            Ok(rows) => {
                let mut statement = state.borrow_mut();
                if statement.cursor == statement.rows.values.len() {
                    statement.rows.values.clear();
                    statement.sqlite_kinds.clear();
                    statement.cursor = 0;
                }
                for row in rows {
                    statement
                        .sqlite_kinds
                        .extend(row.iter().map(phera_sqlite::Cell::kind));
                    statement.rows.values.push(
                        row.into_iter()
                            .map(crate::drivers::sqlite::statement::value),
                    );
                }
                for column in &mut statement.rows.columns {
                    if let crate::metadata::Metadata::Sqlite(_, kind) = &mut column.metadata {
                        *kind = 5;
                    }
                }
                return Ok(Value::Null);
            }
            Err(error) => {
                return crate::statement_execute::fail(
                    &state,
                    context,
                    crate::drivers::sqlite::error(error),
                    "PDOStatement::fetch",
                );
            }
        }
    }
    loop {
        if state.borrow().cursor < state.borrow().rows.values.len() {
            break;
        }
        match handle.fetch_batch(FETCH_BATCH).await {
            Ok(rows) if rows.is_empty() => {
                for column in &mut state.borrow_mut().rows.columns {
                    if let crate::metadata::Metadata::Sqlite(_, kind) = &mut column.metadata {
                        *kind = 5;
                    }
                }
                break;
            }
            Ok(rows) => {
                let mut statement = state.borrow_mut();
                if statement.cursor == statement.rows.values.len() {
                    statement.rows.values.clear();
                    statement.sqlite_kinds.clear();
                    statement.cursor = 0;
                }
                for row in rows {
                    statement
                        .sqlite_kinds
                        .extend(row.iter().map(phera_sqlite::Cell::kind));
                    statement.rows.values.push(
                        row.into_iter()
                            .map(crate::drivers::sqlite::statement::value),
                    );
                }
            }
            Err(error) => {
                return crate::statement_execute::fail(
                    &state,
                    context,
                    crate::drivers::sqlite::error(error),
                    "PDOStatement::fetch",
                );
            }
        }
    }
    // Reflect the row at the cursor in the column kind metadata, so
    // `getColumnMeta()` reports the current row's types regardless of how
    // many rows were batch-fetched ahead of it.
    {
        let mut statement = state.borrow_mut();
        let cursor = statement.cursor;
        let Statement {
            rows, sqlite_kinds, ..
        } = &mut *statement;
        let width = rows.columns.len();
        if width > 0 && cursor < rows.values.len() {
            let base = cursor * width;
            if base + width <= sqlite_kinds.len() {
                for (index, column) in rows.columns.iter_mut().enumerate() {
                    if let crate::metadata::Metadata::Sqlite(_, kind) = &mut column.metadata {
                        *kind = sqlite_kinds[base + index];
                    }
                }
            }
        }
    }
    Ok(Value::Null)
}

pub fn fetch<'a>(
    context: &'a mut dyn Context,
    this: Option<Rc<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        if matches!(
            fill(context, this.as_ref(), false).await?,
            Value::Bool(false)
        ) {
            return Ok(Value::Bool(false));
        }
        let (mode, row_class) = {
            let state = state(this.as_ref())?;
            let statement = state.borrow();
            (statement.fetch, statement.row_class.clone())
        };
        if matches!(
            crate::fetch::FetchMode::parse(
                phera_extension_api::args::int(&args, 0).unwrap_or(0),
                mode
            )?,
            crate::fetch::FetchMode::Class
        ) {
            let row_class = row_class.ok_or_else(|| {
                crate::errors::exception(
                    "SQLSTATE[HY000]: General error: No fetch class specified",
                    None,
                    0,
                )
            })?;
            return row_class.next(context, this.as_ref()).await;
        }
        crate::fetch::fetch(context, this.as_ref(), &args)
    })
}

pub fn column<'a>(
    context: &'a mut dyn Context,
    this: Option<Rc<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        fill(context, this.as_ref(), false).await?;
        crate::fetch::column(context, this.as_ref(), &args)
    })
}

pub fn object<'a>(
    context: &'a mut dyn Context,
    this: Option<Rc<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        fill(context, this.as_ref(), false).await?;
        crate::fetch_class::RowClass::object(context, this.as_ref(), &args).await
    })
}

pub fn all<'a>(
    context: &'a mut dyn Context,
    this: Option<Rc<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        fill(context, this.as_ref(), true).await?;
        if let Some(class) =
            crate::fetch_class::RowClass::configured(context, &args, 0, "PDOStatement::fetchAll")
                .await?
        {
            return class.all(context, this.as_ref()).await;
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
                return class.all(context, this.as_ref()).await;
            }
        }
        crate::fetch_all::all(context, this.as_ref(), &args)
    })
}

pub fn set_mode<'a>(
    context: &'a mut dyn Context,
    this: Option<Rc<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move { crate::fetch::set_mode(context, this.as_ref(), &arguments).await })
}

pub fn close<'a>(
    context: &'a mut dyn Context,
    this: Option<Rc<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = state(this.as_ref())?;
        let handle = match &state.borrow().prepared {
            Prepared::Sqlite(handle) => Some(handle.clone()),
            _ => None,
        };
        if let Some(handle) = handle {
            handle.reset().await.map_err(|error| {
                crate::errors::exception(error.message, None, i64::from(error.code))
            })?;
        }
        crate::stream_fetch::close(context, &state).await?;
        crate::statement::close(context, this.as_ref(), &args)
    })
}
