//! PDO's SQLite methods, for `new PDO('sqlite:app.db')`.

pub mod bindings;
pub mod fetch;
pub mod methods;
pub mod now;
pub mod statement;

pub use phera_db_drivers::drivers::sqlite::{cannot_open, error, normalize, quote};
