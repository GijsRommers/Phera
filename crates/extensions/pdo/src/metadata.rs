//! `$statement->getColumnMeta(0)` exposes the driver's result-column description.

use phera_extension_api::value::Shared;

use phera_extension_api::{
    ArrayKey, Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value, args,
};

use phera_db_drivers::drivers::mysql::columns::{MysqlColumn, flag, kind};
use postgres_types::Type;

use crate::constants::{PARAM_BOOL, PARAM_INT, PARAM_LOB, PARAM_STR};

use crate::statement::state;

pub use phera_db_drivers::metadata::{Metadata, PostgresColumn, SqliteColumn};

pub fn get<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let index = usize::try_from(args::int(&arguments, 0).unwrap_or(0)).map_err(|_| {
            NativeError::value_error(
                "PDOStatement::getColumnMeta(): Argument #1 ($column) \
                 must be greater than or equal to 0",
            )
        })?;
        let statement = state(this.as_ref())?;
        statement.borrow_mut().forget_error();
        if matches!(
            statement.borrow().prepared,
            crate::drivers::Prepared::Sqlite(_)
        ) && !statement.borrow().sqlite_executed
        {
            return Ok(Value::Bool(false));
        }
        let (connection, column) = {
            let statement = statement.borrow();
            (
                statement.connection.clone(),
                statement.rows.columns.get(index).cloned(),
            )
        };
        if let Some(column) = &column
            && let Metadata::Sqlite(sqlite) = &column.metadata
        {
            // The last batch is empty after the last row.
            let statement = statement.borrow();
            let kind = statement.sqlite_batch.row(0).nth(index);
            let kind = kind.map_or(phera_sqlite::kind::NULL, phera_sqlite::CellRef::kind);
            let values = crate::drivers::sqlite::statement::metadata(&column.name, sqlite, kind);
            return Ok(Value::from(values));
        }
        let Some(column) = column else {
            if connection.name == crate::dsn::DriverName::Sqlite {
                let active = match &statement.borrow().prepared {
                    crate::drivers::Prepared::Sqlite(handle) => handle.busy(),
                    _ => false,
                };
                return connection.fail(
                    context,
                    crate::errors::DbError {
                        state: "HY000".into(),
                        code: Some(if active { 100 } else { 25 }),
                        detail: if active {
                            "another row available"
                        } else {
                            "column index out of range"
                        }
                        .into(),
                    },
                    "PDOStatement::getColumnMeta",
                );
            }
            return Ok(Value::Bool(false));
        };
        let result = connection.driver.metadata(&column).await;
        match result {
            Ok(values) => Ok(Value::from(values)),
            Err(error) => connection.fail(context, error, "PDOStatement::getColumnMeta"),
        }
    })
}

pub fn mysql(column: &MysqlColumn) -> PhpArray {
    let pdo_type = match column.kind {
        kind::TINY
        | kind::SHORT
        | kind::LONG
        | kind::LONGLONG
        | kind::INT24
        | kind::YEAR
        | kind::BIT => PARAM_INT,
        _ => PARAM_STR,
    };
    let mut values = PhpArray::new();
    if let Some(name) = column.type_name() {
        insert(&mut values, "native_type", Value::from(name));
    }
    insert(&mut values, "pdo_type", Value::Int(pdo_type));
    let mut flags = PhpArray::new();
    for (flag, name) in [
        (flag::NOT_NULL, "not_null"),
        (flag::PRIMARY_KEY, "primary_key"),
        (flag::UNIQUE_KEY, "unique_key"),
        (flag::MULTIPLE_KEY, "multiple_key"),
        (flag::BLOB, "blob"),
    ] {
        if column.flags & flag != 0 {
            flags.insert(ArrayKey::Int(flags.len() as i64), Value::from(name));
        }
    }
    insert(&mut values, "flags", Value::from(flags));
    insert(&mut values, "table", Value::from(column.table()));
    insert(&mut values, "name", Value::from(column.name()));
    insert(&mut values, "len", Value::Int(column.length.into()));
    insert(&mut values, "precision", Value::Int(column.decimals.into()));
    values
}

pub fn insert(array: &mut PhpArray, name: &str, value: Value) {
    array.insert(ArrayKey::str(name), value);
}

/// `getColumnMeta()` for PostgreSQL, with the type length and table name
/// the catalog lookup found.
pub fn postgres_values(
    name: &str,
    column: &PostgresColumn,
    length: i16,
    table: Option<String>,
) -> PhpArray {
    let PostgresColumn {
        oid,
        table_oid,
        modifier,
        native_type,
    } = column;
    let mut values = PhpArray::new();
    insert(&mut values, "pgsql:oid", Value::Int(i64::from(*oid)));
    insert(
        &mut values,
        "pgsql:table_oid",
        Value::Int(i64::from(*table_oid)),
    );
    if let Some(table) = table {
        insert(&mut values, "table", Value::from(table));
    }
    insert(&mut values, "native_type", Value::from(native_type.clone()));
    let pdo_type = match Type::from_oid(*oid) {
        Some(Type::BOOL) => PARAM_BOOL,
        Some(Type::INT8 | Type::INT2 | Type::INT4 | Type::OID) => PARAM_INT,
        Some(Type::BYTEA) => PARAM_LOB,
        _ => PARAM_STR,
    };
    insert(&mut values, "pdo_type", Value::Int(pdo_type));
    insert(&mut values, "name", Value::from(name));
    insert(&mut values, "len", Value::Int(i64::from(length)));
    insert(&mut values, "precision", Value::Int(i64::from(*modifier)));
    values
}
