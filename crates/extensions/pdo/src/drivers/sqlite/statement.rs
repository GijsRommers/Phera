//! SQLite owns parameter numbering: `prepare('SELECT ?2, :name, @other')`.

use crate::drivers::sqlite::bindings::{set, set_execute_value};
use crate::drivers::{Column, Prepared, RowBuffer, Rows};
use crate::errors::{DbError, ErrorState};
use crate::metadata::{Metadata, SqliteColumn};
use crate::parameters::{Binding, Bindings, Key};
use crate::statement::Statement;
use phera_extension_api::{
    ArrayKey, Context, NativeError, NativeResult, PhpArray, Value, WorkingDirectory,
};
use phera_sqlite::{Batch, CellRef, Taken, Values, kind};

use crate::constants::{PARAM_INT, PARAM_NULL, PARAM_STR};
use std::cell::RefCell;
use std::sync::Arc;

pub async fn execute(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    arguments: &[Value],
    method: &str,
) -> NativeResult {
    if let Some(params) = arguments.first().filter(|v| !v.is_null())
        && !crate::registering::register_all(context, state, params).await?
    {
        state.borrow_mut().bindings = match Bindings::packed(params) {
            Some(packed) => packed,
            None => Bindings::from_execute(params)?,
        };
    }
    crate::registering::keep_converted(context, state, Binding::runs_php).await?;
    let (handle, values) = {
        let statement = state.borrow();
        let Prepared::Sqlite(handle) = &statement.prepared else {
            return Err(phera_extension_api::NativeError::error(
                "this statement is not a SQLite statement",
            ));
        };
        if handle.is_empty() {
            drop(statement);
            // Not an error: SQLite has nothing to report.
            state.borrow_mut().error = ErrorState::Success;
            return Ok(Value::Bool(false));
        }
        if handle.names_files() {
            handle.set_directory(context.state().get_or_default::<WorkingDirectory>().path());
        }
        match values(context, &statement, handle)? {
            Some(values) => (handle.clone(), values),
            None => {
                drop(statement);
                return out_of_range(context, state, method);
            }
        }
    };
    let mut batch = std::mem::take(&mut state.borrow_mut().sqlite_batch);
    let started = handle.start(values, &mut batch).await;
    finish(context, state, &handle, started, batch, method)
}

/// The statement's values, or `None` if it has no such parameter.
pub fn values(
    context: &mut dyn Context,
    statement: &Statement,
    handle: &phera_sqlite::Statement,
) -> Result<Option<Values>, NativeError> {
    let names = &handle.description.parameters;
    let mut values = handle.values();
    match &statement.bindings {
        Bindings::Packed(array) => {
            if array.len() > names.len() {
                return Ok(None);
            }
            for (index, (_, value)) in array.iter().enumerate() {
                set_execute_value(context, &mut values, index, value)?;
            }
        }
        Bindings::Keyed(parameters) => {
            for (key, binding) in parameters {
                let index = key.index().or_else(|| {
                    let Key::Name(key) = key else { return None };
                    names.iter().position(|name| {
                        name.as_deref()
                            .and_then(|name| name.strip_prefix(':'))
                            .is_some_and(|name| *name == **key)
                    })
                });
                let Some(index) = index.filter(|index| *index < names.len()) else {
                    return Ok(None);
                };
                set(context, &mut values, index, binding)?;
            }
        }
    }
    Ok(Some(values))
}

pub fn out_of_range(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    method: &str,
) -> NativeResult {
    let error = DbError {
        state: "HY000".into(),
        code: Some(25),
        detail: "column index out of range".into(),
    };
    crate::statement_execute::fail(state, context, error, method)
}

pub fn finish(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    handle: &phera_sqlite::Statement,
    started: Result<phera_sqlite::Progress, phera_sqlite::Error>,
    batch: Batch,
    method: &str,
) -> NativeResult {
    let progress = match started {
        Ok(progress) => progress,
        // fail() applies ATTR_EXTENDED_RESULT_CODES to the driver error.
        Err(error) => {
            return crate::statement_execute::fail(
                state,
                context,
                crate::drivers::sqlite::error(error),
                method,
            );
        }
    };
    let mut statement = state.borrow_mut();
    let result = handle.result();
    let columns = &result.columns;
    if statement.rows.columns.len() != columns.len()
        || !columns.is_empty()
            && !statement
                .sqlite_columns
                .as_ref()
                .is_some_and(|previous| Arc::ptr_eq(previous, columns))
    {
        describe(&mut statement, columns.clone());
    }
    statement.rows.values.reset_for_execute();
    statement.cursor = 0;
    if batch.is_empty() {
        statement.rows.affected = progress.changes;
    }
    statement.sqlite_batch = batch;
    statement.sqlite_row = 0;
    statement.sqlite_executed = true;
    statement.error = ErrorState::Success;
    Ok(Value::Bool(true))
}

/// Moves the rows of the batch to those before it, to make room for others.
pub fn take_rows(statement: &mut Statement) {
    let mut batch = std::mem::take(&mut statement.sqlite_batch);
    if statement.cursor >= statement.rows.values.len() {
        statement.rows.values.clear();
        statement.cursor = 0;
    }
    for row in statement.sqlite_row..batch.len() {
        statement.rows.values.push(batch.take_row(row).map(value));
    }
    statement.sqlite_batch = batch;
    statement.sqlite_batch.clear();
    statement.sqlite_row = 0;
}

/// PDO describes names once per result width. SQLite can recompile during
/// step; keep the PHP keys on a same-width rename but take declared types
/// and table names from the new program.
fn describe(statement: &mut Statement, columns: Arc<[phera_sqlite::Column]>) {
    if statement.rows.columns.len() == columns.len() {
        for column in Arc::make_mut(&mut statement.rows.columns) {
            if let Metadata::Sqlite(sqlite) = &mut column.metadata {
                sqlite.columns = columns.clone();
            }
        }
    } else {
        statement.set_rows(Rows {
            columns: columns
                .iter()
                .enumerate()
                .map(|(index, column)| Column {
                    name: column.name.clone(),
                    metadata: Metadata::Sqlite(SqliteColumn {
                        columns: columns.clone(),
                        index,
                    }),
                })
                .collect(),
            values: RowBuffer::with_capacity(columns.len(), 1),
            affected: statement.rows.affected,
            has_pending_rows: false,
        });
    }
    statement.sqlite_columns = Some(columns);
}

#[inline]
pub fn value(cell: Taken<'_>) -> Value {
    match cell {
        Taken::Cell(cell) => match cell {
            CellRef::Null => Value::Null,
            CellRef::Integer(value) => Value::Int(value),
            CellRef::Real(value) => Value::Float(value),
            CellRef::Text(value) | CellRef::Blob(value) => Value::from(value),
        },
        Taken::Long(value) => Value::from(value),
    }
}

/// `getColumnMeta()` for SQLite, with the name that PHP knows the column by.
/// `type_code` is the type of the value in the current row.
pub fn metadata(name: &str, sqlite: &SqliteColumn, type_code: i64) -> PhpArray {
    let column = sqlite.columns.get(sqlite.index);
    let mut result = PhpArray::new();
    let (native, pdo) = match type_code {
        kind::INTEGER => ("integer", PARAM_INT),
        kind::FLOAT => ("double", PARAM_STR),
        kind::TEXT | kind::BLOB => ("string", PARAM_STR),
        _ => ("null", PARAM_NULL),
    };
    for (key, value) in [
        ("native_type", Value::from(native)),
        ("pdo_type", Value::Int(pdo)),
    ] {
        result.insert(ArrayKey::str(key), value);
    }
    if let Some(declared) = column.and_then(|column| column.declared.as_ref()) {
        result.insert(
            ArrayKey::str("sqlite:decl_type"),
            Value::from(declared.clone()),
        );
    }
    if let Some(table) = column.and_then(|column| column.table.as_ref()) {
        result.insert(ArrayKey::str("table"), Value::from(table.clone()));
    }
    let mut flags = PhpArray::new();
    if type_code == kind::BLOB {
        flags.insert(ArrayKey::Int(0), Value::from("blob"));
    }
    for (key, value) in [
        ("flags", Value::from(flags)),
        ("name", Value::from(name)),
        ("len", Value::Int(-1)),
        ("precision", Value::Int(0)),
    ] {
        result.insert(ArrayKey::str(key), value);
    }
    result
}
