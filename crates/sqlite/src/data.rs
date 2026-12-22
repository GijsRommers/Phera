//! SQLite values preserve bytes: `SELECT X'00FF', 9223372036854775807, NULL`.

use std::sync::Arc;

use rusqlite::types::{Assign, ToSql, ValueRef};

#[derive(Clone, Debug)]
pub enum Cell {
    Null,
    Integer(i64),
    Real(f64),
    Text(Vec<u8>),
    Blob(Vec<u8>),
}

/// SQLite's fundamental type codes, which PHP shows as `SQLITE3_INTEGER`
/// to `SQLITE3_NULL` and uses for `getColumnMeta()`'s types.
pub mod kind {
    pub const INTEGER: i64 = 1;
    pub const FLOAT: i64 = 2;
    pub const TEXT: i64 = 3;
    pub const BLOB: i64 = 4;
    pub const NULL: i64 = 5;
}

/// SQLite result codes the crate produces itself.
pub const SQLITE_ERROR: i32 = 1;
pub const SQLITE_LOCKED: i32 = 6;
pub const SQLITE_CANTOPEN: i32 = 14;
pub const SQLITE_MISUSE: i32 = 21;
pub const SQLITE_RANGE: i32 = 25;

impl Cell {
    /// The value's fundamental type code, one of `kind`.
    pub fn kind(&self) -> i64 {
        match self {
            Self::Integer(_) => kind::INTEGER,
            Self::Real(_) => kind::FLOAT,
            Self::Text(_) => kind::TEXT,
            Self::Blob(_) => kind::BLOB,
            Self::Null => kind::NULL,
        }
    }

    pub fn from_ref(value: ValueRef<'_>) -> Self {
        match value {
            ValueRef::Null => Self::Null,
            ValueRef::Integer(value) => Self::Integer(value),
            ValueRef::Real(value) => Self::Real(value),
            ValueRef::Text(value) => Self::Text(value.to_vec()),
            ValueRef::Blob(value) => Self::Blob(value.to_vec()),
        }
    }
}

impl ToSql for Cell {
    fn to_sql(&self, target: Assign<'_>) -> rusqlite::Result<()> {
        match self {
            Self::Null => ValueRef::Null,
            Self::Integer(value) => ValueRef::Integer(*value),
            Self::Real(value) => ValueRef::Real(*value),
            Self::Text(value) => ValueRef::Text(value),
            Self::Blob(value) => ValueRef::Blob(value),
        }
        .to_sql(target)
    }
}

#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    pub declared: Option<String>,
    pub table: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Description {
    pub columns: Arc<[Column]>,
    pub parameters: Vec<Option<String>>,
    pub readonly: bool,
    pub explain: i32,
}

impl Description {
    /// Of a text without a statement.
    pub(crate) fn empty() -> Self {
        Self {
            columns: Arc::new([]),
            parameters: Vec::new(),
            readonly: true,
            explain: 0,
        }
    }

    pub(crate) fn read(statement: &rusqlite::Statement<'_>) -> Self {
        Self {
            columns: read_columns(statement),
            parameters: (1..=statement.parameter_count())
                .map(|index| statement.parameter_name(index).map(str::to_owned))
                .collect(),
            readonly: statement.readonly(),
            explain: statement.is_explain(),
        }
    }

    /// SQLite may compile a new program inside the first step, including
    /// when a SELECT returns no rows. Only that event can change our columns.
    pub(crate) fn after_step(&mut self, statement: &rusqlite::Statement<'_>) -> Self {
        if statement.reset_status(rusqlite::StatementStatus::RePrepare) != 0 {
            self.columns = read_columns(statement);
            self.readonly = statement.readonly();
            self.explain = statement.is_explain();
        }
        self.clone()
    }
}

fn read_columns(statement: &rusqlite::Statement<'_>) -> Arc<[Column]> {
    statement
        .columns()
        .zip(statement.columns_with_metadata())
        .map(|(column, metadata)| Column {
            name: column.name().into(),
            declared: column.decl_type().map(str::to_owned),
            table: metadata.table_name().map(str::to_owned),
        })
        .collect::<Vec<_>>()
        .into()
}

#[derive(Debug)]
pub struct Execution {
    pub description: Description,
    pub first: Option<Vec<Cell>>,
    pub changes: u64,
}

#[derive(Clone, Debug)]
pub struct Error {
    pub code: i32,
    pub message: String,
}

impl Error {
    /// What SQLite tells after it was asked to run no statement at all.
    pub fn no_statement() -> Self {
        Self {
            code: 0,
            message: "not an error".into(),
        }
    }

    /// SQLite's answer to a call at the wrong moment.
    pub fn misuse() -> Self {
        Self {
            code: SQLITE_MISUSE,
            message: "bad parameter or other API misuse".into(),
        }
    }

    pub fn closed() -> Self {
        Self {
            code: SQLITE_MISUSE,
            message: "database connection is closed".into(),
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        match error {
            rusqlite::Error::SqliteFailure(code, message) => Self {
                code: code.extended_code.get(),
                message: message.unwrap_or_else(|| code.to_string()),
            },
            rusqlite::Error::SqlInputError { error, msg, .. } => Self {
                code: error.extended_code.get(),
                message: msg,
            },
            rusqlite::Error::InvalidParameterName(_)
            | rusqlite::Error::InvalidParameterCount(..) => Self {
                code: SQLITE_RANGE,
                message: "column index out of range".into(),
            },
            other => Self {
                code: SQLITE_ERROR,
                message: other.to_string(),
            },
        }
    }
}
