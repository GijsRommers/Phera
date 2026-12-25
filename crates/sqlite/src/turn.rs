//! How much a PHP worker does for SQLite before the other requests get a
//! turn. Each call on the worker is short, but a script can make many:
//!
//! ```php
//! foreach ($names as $name) { $pdo->exec("INSERT INTO t VALUES ('$name')"); }
//! ```
//!
//! The VM gives way after a number of its own instructions, and does not know
//! what SQLite did in between.

use std::cell::Cell;

/// Calls and pieces of SQLite's work, of a few microseconds each: about a
/// millisecond of small calls, and less than three calls of the longest kind.
const TURN: u32 = 512;

thread_local! {
    static DONE: Cell<u32> = const { Cell::new(0) };
}

/// Counts a call.
pub(crate) fn count_call() {
    DONE.set(DONE.get().saturating_add(1));
}

/// Counts some hundred of SQLite's instructions.
pub(crate) fn count_work() {
    DONE.set(DONE.get().saturating_add(2));
}

/// Whether the worker has to look after its other requests first.
pub(crate) fn is_over() -> bool {
    DONE.get() >= TURN
}

/// Lets the other requests go first if the turn is over.
pub(crate) async fn pass() {
    if is_over() {
        DONE.set(0);
        tokio::task::yield_now().await;
    }
}
