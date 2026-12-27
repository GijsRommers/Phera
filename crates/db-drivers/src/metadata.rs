//! Result column information such as the type exposed by pg_field_type().

use std::sync::Arc;

use crate::drivers::mysql::columns::MysqlColumn;

#[derive(Clone, Debug)]
pub enum Metadata {
    Postgres(PostgresColumn),
    Mysql(MysqlColumn),
    Sqlite(SqliteColumn),
}

/// Which column of a SQLite result it is.
#[derive(Clone, Debug)]
pub struct SqliteColumn {
    pub columns: Arc<[phera_sqlite::Column]>,
    pub index: usize,
}

/// What PostgreSQL tells about a result column.
#[derive(Clone, Debug)]
pub struct PostgresColumn {
    pub oid: u32,
    pub table_oid: u32,
    pub modifier: i32,
    pub native_type: String,
}
