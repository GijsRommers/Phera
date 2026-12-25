//! Connections between two requests. Opening a file and reading its schema
//! costs far more than a query, so a connection that left no trace waits for
//! the next `new PDO('sqlite:app.db')`, with its compiled statements.
//!
//! It is as good as new: the file is the same one and did not change (or, in
//! write-ahead mode, SQLite sees that its schema did not), the session wrote
//! nothing and has nothing open, and its settings are undone unless the next
//! session makes the same ones.

#[cfg(unix)]
pub(crate) use unix::{Origin, release, release_luggage, release_with, take};

#[cfg(not(unix))]
pub(crate) use other::{Origin, release, release_luggage, release_with, take};

/// Tells who waits that the file is closed.
pub(crate) type Closed = Option<tokio::sync::oneshot::Sender<()>>;

/// Closes a file with `work`: on a thread if someone waits for it, or else at
/// once. The last connection to a write-ahead log locks the file and copies
/// the log into it, and the next line of a script can open or copy that file.
fn close(work: impl FnOnce() + Send + 'static, closed: Closed) {
    let Some(closed) = closed else {
        return work();
    };
    crate::trip::run(move || {
        work();
        let _ = closed.send(());
    });
}

#[cfg(not(unix))]
mod other {
    use crate::engine::{Engine, Luggage};

    pub(crate) struct Origin;

    impl Origin {
        pub fn new(_: &str, _: i32) -> Option<Self> {
            None
        }

        pub fn opened(&self) {}
    }

    pub(crate) fn take(_: &str, _: i32) -> Option<Luggage> {
        None
    }

    pub(crate) fn release(engine: Engine) {
        if let Ok(luggage) = engine.depart() {
            release_luggage(luggage);
        }
    }

    pub(crate) fn release_luggage(luggage: Luggage) {
        release_with(luggage, None);
    }

    pub(crate) fn release_with(luggage: Luggage, closed: super::Closed) {
        super::close(move || drop(luggage), closed);
    }
}

#[cfg(unix)]
mod unix {
    use std::collections::HashMap;
    use std::os::unix::fs::MetadataExt;
    use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
    use std::time::{Duration, Instant};

    use rusqlite::{OpenFlags, TransactionState};

    use crate::engine::{Engine, Luggage};
    use crate::trip;

    const MAX_IDLE: usize = 64;

    /// How long a connection waits. After that its file is closed.
    const LIFETIME: Duration = Duration::from_secs(5);

    /// A file as it was: another one with its name, other permissions and
    /// every write show.
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct Stamp {
        id: (u64, u64),
        changed: (i64, i64),
        modified: (i64, i64),
        size: u64,
    }

    impl Stamp {
        fn of(path: &str) -> Option<Self> {
            let file = std::fs::metadata(path).ok()?;
            file.is_file().then(|| Self {
                id: (file.dev(), file.ino()),
                changed: (file.ctime(), file.ctime_nsec()),
                modified: (file.mtime(), file.mtime_nsec()),
                size: file.len(),
            })
        }
    }

    /// The file that a connection was opened with.
    pub(crate) struct Origin {
        filename: String,
        flags: i32,
        stamp: Stamp,
        /// Whether the file has a rollback journal, once that is known.
        /// Another mode is written into the file, which then has another
        /// stamp.
        rolls_back: Option<bool>,
    }

    impl Origin {
        /// To call before the file is opened: a rename meanwhile must not
        /// give the old file the new one's stamp. `None` for a database that
        /// is never kept.
        pub fn new(filename: &str, flags: i32) -> Option<Self> {
            let open = OpenFlags::from_bits_truncate(flags);
            let excluded = filename.is_empty()
                || filename == ":memory:"
                || filename.starts_with("file:")
                || open.intersects(
                    OpenFlags::SQLITE_OPEN_MEMORY | OpenFlags::SQLITE_OPEN_SHARED_CACHE,
                );
            if excluded {
                return None;
            }
            Some(Self {
                filename: filename.to_owned(),
                flags,
                stamp: Stamp::of(filename)?,
                rolls_back: None,
            })
        }

        /// Counts a user of the file.
        pub fn opened(&self) {
            *idle().users.entry(self.stamp.id).or_insert(0) += 1;
        }
    }

    struct Waiting {
        since: Instant,
        origin: Origin,
        luggage: Luggage,
    }

    #[derive(Default)]
    struct Idle {
        waiting: Vec<Waiting>,
        /// The number of open connections to each file.
        users: HashMap<(u64, u64), usize>,
        /// Whether a thread closes the connections that waited too long.
        is_watched: bool,
    }

    fn idle() -> MutexGuard<'static, Idle> {
        static IDLE: OnceLock<Mutex<Idle>> = OnceLock::new();
        IDLE.get_or_init(Mutex::default)
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// A connection to the same unchanged file.
    pub(crate) fn take(filename: &str, flags: i32) -> Option<Luggage> {
        let mut found = {
            let mut idle = idle();
            let place = idle.waiting.iter().rposition(|waiting| {
                waiting.origin.flags == flags && waiting.origin.filename == filename
            })?;
            let found = idle.waiting.swap_remove(place);
            *idle.users.entry(found.origin.stamp.id).or_insert(0) += 1;
            found
        };
        let same = Stamp::of(filename) == Some(found.origin.stamp);
        // The file of a write-ahead log changes long after the schema did.
        let same = same
            && (found.origin.rolls_back == Some(true)
                || found.luggage.book.unread
                || found.luggage.read_schema());
        found.luggage.book.origin = Some(found.origin);
        if !same {
            found.luggage.book.clean = false;
            release_luggage(found.luggage);
            return None;
        }
        Some(found.luggage)
    }

    pub(crate) fn release(engine: Engine) {
        // Without its cursors.
        let mut engine = engine;
        engine.close_all();
        if let Ok(luggage) = engine.depart() {
            release_luggage(luggage);
        }
    }

    pub(crate) fn release_luggage(luggage: Luggage) {
        release_with(luggage, None);
    }

    /// Keeps the connection for another session or closes it.
    pub(crate) fn release_with(mut luggage: Luggage, closed: super::Closed) {
        let Some(mut origin) = luggage.book.origin.take() else {
            super::close(move || drop(luggage), closed);
            return;
        };
        let keep = is_clean(&luggage) && Stamp::of(&origin.filename) == Some(origin.stamp);
        // One that read nothing has no lock and no log.
        let unread = luggage.book.unread;
        // Only when it can be kept, as the question takes a lock.
        if keep && !unread && origin.rolls_back.is_none() {
            origin.rolls_back = Some(
                luggage
                    .connection
                    .query_row("PRAGMA main.journal_mode", [], |row| {
                        Ok(row.get_ref(0)?.as_str() == Ok("delete"))
                    })
                    .unwrap_or(false),
            );
        }
        let rolls_back = origin.rolls_back == Some(true);
        let mut idle = idle();
        let id = origin.stamp.id;
        let others = match idle.users.get_mut(&id) {
            Some(count) if *count > 1 => {
                *count -= 1;
                true
            }
            _ => {
                idle.users.remove(&id);
                false
            }
        };
        // Without a transaction, a connection with a rollback journal holds
        // no lock. With a write-ahead log the last user has to close the
        // file: SQLite then copies the log into it.
        if keep && (others || rolls_back || unread) && idle.waiting.len() < MAX_IDLE {
            luggage.book.settings.hand_over();
            idle.waiting.push(Waiting {
                since: Instant::now(),
                origin,
                luggage,
            });
            let watch = !std::mem::replace(&mut idle.is_watched, true);
            drop(idle);
            if watch {
                trip::run(close_the_old);
            }
            return;
        }
        let mut peers = Vec::new();
        if !others && !rolls_back {
            let mut place = 0;
            while place < idle.waiting.len() {
                if idle.waiting[place].origin.stamp.id == id {
                    peers.push(idle.waiting.swap_remove(place));
                } else {
                    place += 1;
                }
            }
        }
        drop(idle);
        // One after the other: SQLite copies the log only if it closes alone.
        let work = move || {
            drop(peers);
            drop(luggage);
        };
        super::close(work, closed);
    }

    fn is_clean(luggage: &Luggage) -> bool {
        let connection = &luggage.connection;
        luggage.book.clean
            && connection.is_autocommit()
            && matches!(
                connection.transaction_state(None::<&str>),
                Ok(TransactionState::None)
            )
            && connection.changes() == 0
            && connection.last_insert_rowid() == 0
            // Reading sqlite_temp_master opens the temporary database, which
            // `PRAGMA database_list` then shows.
            && connection.is_readonly("temp").is_err()
    }

    /// Closes each connection when its time is over, until none waits.
    fn close_the_old() {
        loop {
            let next = {
                let mut idle = idle();
                let now = Instant::now();
                let is_old = |waiting: &mut Waiting| now - waiting.since >= LIFETIME;
                let old: Vec<_> = idle.waiting.extract_if(.., is_old).collect();
                let next = idle
                    .waiting
                    .iter()
                    .map(|waiting| waiting.since + LIFETIME - now)
                    .min();
                idle.is_watched = next.is_some();
                // Before the last user of the file can close it: with a
                // write-ahead log, this thread would lock the file later.
                drop(old);
                next
            };
            match next {
                Some(rest) => std::thread::sleep(rest),
                None => return,
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn is_waiting(filename: &str) -> bool {
        idle()
            .waiting
            .iter()
            .any(|waiting| waiting.origin.filename == filename)
    }
}

#[cfg(all(test, unix))]
pub(crate) use unix::is_waiting;
