//! Shared SQLite engine: `new PDO('sqlite::memory:')` and `new SQLite3(':memory:')`.
//! A connection is on its PHP worker. What can wait for the disk or a lock, and a query that
//! takes too long, goes to a thread together with the connection.

mod backup;
mod budget;
mod compiled;
mod connection;
mod data;
mod engine;
mod idle;
mod paths;
mod script;
mod session;
mod shape;
mod sql;
mod statement;
mod tokens;
mod trip;
mod turn;
mod walk;

pub use connection::{Database, Opening};
pub use data::{
    Batch, Cell, CellRef, Column, Description, Error, Execution, Row, Taken, TakenRow, Values, kind,
};
pub use paths::{absolute, names_files};
pub use rusqlite::{version, version_number};
pub use script::Connections;
pub use statement::{Progress, Statement};

/// Even version queries cross the blocking boundary when called by a PHP worker.
pub async fn version_info() -> Result<(String, i32), Error> {
    tokio::task::spawn_blocking(|| (version().to_owned(), version_number()))
        .await
        .map_err(|_| Error::closed())
}
