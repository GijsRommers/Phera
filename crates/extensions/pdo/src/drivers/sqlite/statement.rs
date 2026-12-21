//! SQLite owns parameter numbering: `prepare('SELECT ?2, :name, @other')`.

use crate::drivers::{Column, Prepared, RowBuffer, Rows};
use crate::errors::{DbError, ErrorState};
use crate::metadata::Metadata;
use crate::parameters::Bindings;
use crate::statement::Statement;
use phera_extension_api::{ArrayKey, Context, NativeResult, PhpArray, Value};
use phera_sqlite::{Cell, kind};

use crate::constants::{PARAM_INT, PARAM_NULL, PARAM_STR};
use std::cell::RefCell;
use std::sync::Arc;

pub async fn execute(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    arguments: &[Value],
    method: &str,
) -> NativeResult {
    if let Some(params) = arguments.first().filter(|v| !v.is_null()) {
        state.borrow_mut().bindings = match Bindings::packed(params) {
            Some(packed) => packed,
            None => Bindings::from_execute(params)?,
        };
    }
    let (handle, bindings, extended) = {
        let statement = state.borrow();
        let Prepared::Sqlite(handle) = &statement.prepared else {
            return Err(phera_extension_api::NativeError::error(
                "this statement is not a SQLite statement",
            ));
        };
        let mut bindings;
        match &statement.bindings {
            Bindings::Packed(array) => {
                if array.len() > handle.description.parameters.len() {
                    drop(statement);
                    return crate::statement_execute::fail(
                        state,
                        context,
                        DbError {
                            state: "HY000".into(),
                            code: Some(25),
                            detail: "column index out of range".into(),
                        },
                        method,
                    );
                }
                bindings = Vec::with_capacity(array.len());
                for (index, (_, value)) in array.iter().enumerate() {
                    bindings.push((
                        index + 1,
                        crate::drivers::sqlite::bindings::read_execute_value(context, value)?,
                    ));
                }
            }
            Bindings::Keyed(parameters) => {
                bindings = Vec::with_capacity(parameters.len());
                for (key, binding) in parameters {
                    let index = key.parse::<usize>().ok().map(|i| i + 1).or_else(|| {
                        handle
                            .description
                            .parameters
                            .iter()
                            .position(|name| {
                                name.as_deref()
                                    .and_then(|name| name.strip_prefix(':'))
                                    .is_some_and(|stripped| stripped == key)
                            })
                            .map(|i| i + 1)
                    });
                    let Some(index) = index.filter(|i| *i <= handle.description.parameters.len())
                    else {
                        drop(statement);
                        return crate::statement_execute::fail(
                            state,
                            context,
                            DbError {
                                state: "HY000".into(),
                                code: Some(25),
                                detail: "column index out of range".into(),
                            },
                            method,
                        );
                    };
                    bindings.push((
                        index,
                        crate::drivers::sqlite::bindings::read(context, binding)?,
                    ));
                }
            }
        }
        (
            handle.clone(),
            bindings,
            statement.connection.attributes.borrow().extended,
        )
    };
    match handle.execute(bindings).await {
        Ok(execution) => {
            let mut statement = state.borrow_mut();
            // SQLite may reprepare SELECT * after a schema change. Reuse
            // metadata only when the complete column descriptions still match.
            // When the description's column `Arc` is the same allocation as
            // the last execute's, the columns are known unchanged without
            // comparing every name; the full comparison only runs when the
            // cursor re-read its column metadata.
            let columns = &execution.description.columns;
            let same_arc = statement
                .sqlite_columns
                .as_ref()
                .is_some_and(|previous| Arc::ptr_eq(previous, columns));
            if same_arc {
                statement.rows.values.reset_for_execute();
                statement.sqlite_kinds.clear();
                statement.cursor = 0;
            } else {
                let previous = &statement.rows.columns;
                if previous.len() != columns.len()
                    || !previous.iter().zip(columns.iter()).all(|(old, new)| {
                        matches!(&old.metadata, Metadata::Sqlite(col, _) if col.name == new.name
                        && col.declared == new.declared && col.table == new.table)
                    })
                {
                    let affected = statement.rows.affected;
                    statement.set_rows(Rows {
                        columns: columns
                            .iter()
                            .map(|column| Column {
                                name: column.name.clone(),
                                metadata: Metadata::Sqlite(column.clone(), kind::NULL),
                            })
                            .collect(),
                        values: RowBuffer::with_capacity(columns.len(), 1),
                        affected,
                        has_pending_rows: false,
                    });
                } else {
                    statement.rows.values.reset_for_execute();
                    statement.sqlite_kinds.clear();
                    statement.cursor = 0;
                }
                statement.sqlite_columns = Some(Arc::clone(columns));
            }
            for (index, column) in statement.rows.columns.iter_mut().enumerate() {
                if let Metadata::Sqlite(_, kind) = &mut column.metadata {
                    *kind = execution
                        .first
                        .as_ref()
                        .and_then(|row| row.get(index))
                        .map_or(kind::NULL, Cell::kind);
                }
            }
            if let Some(row) = execution.first {
                // Record the per-cell kinds before the cells become PHP
                // values, so `getColumnMeta()` can report the current row's
                // types even when rows are batch-fetched.
                statement.sqlite_kinds.extend(row.iter().map(Cell::kind));
                statement.rows.values.push(row.into_iter().map(value));
            } else {
                statement.rows.affected = execution.changes;
            }
            statement.sqlite_executed = true;
            statement.error = ErrorState::Success;
            Ok(Value::Bool(true))
        }
        Err(error) => {
            let code = error.code;
            let mut error = crate::drivers::sqlite::error(error);
            if extended {
                error.code = Some(i64::from(code));
            }
            crate::statement_execute::fail(state, context, error, method)
        }
    }
}

pub fn value(cell: Cell) -> Value {
    match cell {
        Cell::Null => Value::Null,
        Cell::Integer(value) => Value::Int(value),
        Cell::Real(value) => Value::Float(value),
        Cell::Text(value) | Cell::Blob(value) => Value::from(value),
    }
}

/// `getColumnMeta()` for SQLite; `type_code` is the type of the value in
/// the current row, as pdo_sqlite reports it.
pub fn metadata(column: &phera_sqlite::Column, type_code: i64) -> PhpArray {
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
    if let Some(declared) = &column.declared {
        result.insert(
            ArrayKey::str("sqlite:decl_type"),
            Value::from(declared.clone()),
        );
    }
    if let Some(table) = &column.table {
        result.insert(ArrayKey::str("table"), Value::from(table.clone()));
    }
    let mut flags = PhpArray::new();
    if type_code == kind::BLOB {
        flags.insert(ArrayKey::Int(0), Value::from("blob"));
    }
    for (key, value) in [
        ("flags", Value::from(flags)),
        ("name", Value::from(column.name.clone())),
        ("len", Value::Int(-1)),
        ("precision", Value::Int(0)),
    ] {
        result.insert(ArrayKey::str(key), value);
    }
    result
}
