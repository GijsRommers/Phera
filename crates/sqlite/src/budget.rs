//! How long SQLite may work on the PHP worker, where other requests wait:
//! a query that takes longer is stopped and starts again on a thread.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use rusqlite::Connection;

/// The number of SQLite's instructions between two looks at the clock.
/// They take a few microseconds, unless they wait for the disk.
const INSTRUCTIONS: i32 = 200;

/// After this long, a walk over many rows pauses at its next row.
const PAUSE: Duration = Duration::from_micros(250);

/// After this long without a row, the statement is interrupted.
pub(crate) const STOP: Duration = Duration::from_millis(1);

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Limit {
    None,
    Stop,
}

#[derive(Default)]
pub(crate) struct Budget {
    limit: AtomicU8,
    /// Which piece of work this is, so that the clock starts again.
    turn: AtomicU32,
    pause: AtomicBool,
    stopped: AtomicBool,
}

impl Budget {
    /// Watches every statement of `connection`.
    pub fn watch(connection: &mut Connection) -> rusqlite::Result<Arc<Self>> {
        let budget = Arc::new(Self::default());
        let watched = budget.clone();
        let mut turn = 0;
        let mut start = Instant::now();
        connection.progress_handler(
            INSTRUCTIONS,
            Some(move || {
                crate::turn::count_work();
                let limit = watched.limit.load(Ordering::Relaxed);
                if limit == Limit::None as u8 {
                    return false;
                }
                let now = Instant::now();
                let current = watched.turn.load(Ordering::Relaxed);
                if current != turn {
                    turn = current;
                    start = now;
                    return false;
                }
                let spent = now - start;
                if spent >= PAUSE {
                    watched.pause.store(true, Ordering::Relaxed);
                }
                let stop = spent >= STOP;
                if stop {
                    watched.stopped.store(true, Ordering::Relaxed);
                }
                stop
            }),
        )?;
        Ok(budget)
    }

    pub fn begin(&self, limit: Limit) {
        self.limit.store(limit as u8, Ordering::Relaxed);
        self.pause.store(false, Ordering::Relaxed);
        self.stopped.store(false, Ordering::Relaxed);
        let turn = self.turn.load(Ordering::Relaxed);
        self.turn.store(turn.wrapping_add(1), Ordering::Relaxed);
    }

    /// Whether a walk has to pause at its next row.
    pub fn should_pause(&self) -> bool {
        self.pause.load(Ordering::Relaxed)
    }

    /// Whether the last statement was interrupted here.
    pub fn stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }
}
