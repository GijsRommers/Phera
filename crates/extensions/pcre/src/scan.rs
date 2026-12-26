//! Finding the matches of a pattern one after another.
//!
//! ```php
//! preg_match_all('/(?:|a)/', 'a', $m);   // 3: "" at 0, then "a", then "" at 1
//! ```
//!
//! After an empty match PHP tries again at the same place, this time for a
//! match that is not empty and starts right there; only when that fails
//! does it move one character on. The safe pcre2 API takes no options per
//! call, so the retry runs a second compiled pattern that says the same
//! with `(*NOTEMPTY_ATSTART)` and `\G` (see `Compiled::retry`).

use crate::compile::Compiled;
use crate::errors::Error;
use pcre2::bytes::CaptureLocations;
use std::cell::RefMut;

/// The matches of `compiled` in `subject` from `position` on, as an
/// iterator. An error ends it.
pub(crate) struct Scanner<'a> {
    compiled: &'a Compiled,
    subject: &'a [u8],
    // Scanners never call PHP between matches. Borrow once for the scan.
    locations: RefMut<'a, CaptureLocations>,
    cursor: Cursor,
}

/// Where a scan is, without the pattern and the subject it scans: a
/// `preg_replace_callback` that calls PHP between two matches keeps this
/// and goes on from it (`callbacks.rs`), where a [`Scanner`] borrows both.
pub(crate) struct Cursor {
    position: usize,
    after_empty: bool,
    finished: bool,
    validated: bool,
}

impl<'a> Scanner<'a> {
    /// `position` must be at most `subject.len()`; `preg_match` checks its
    /// offset before it gets here.
    pub(crate) fn new(compiled: &'a Compiled, subject: &'a [u8], position: usize) -> Self {
        Self {
            compiled,
            subject,
            locations: compiled.matcher.locations(),
            cursor: Cursor::new(position),
        }
    }

    /// Counts matches without copying capture positions into Rust vectors.
    pub(crate) fn count_up_to(&mut self, limit: usize) -> Result<usize, Error> {
        std::iter::from_fn(|| self.next_with(|_, _, _, _| ()))
            .take(limit)
            .try_fold(0, |count, found| found.map(|()| count + 1))
    }

    pub(crate) fn next_with_mark<T>(
        &mut self,
        matched: impl FnOnce(&CaptureLocations, Option<&'a [u8]>) -> T,
    ) -> Option<Result<T, Error>> {
        let subject = self.subject;
        let marks = self.compiled.marks.as_deref();
        self.next_with(|locations, position, retry, span| {
            matched(
                locations,
                marks.and_then(|marks| marks.find(subject, position, retry, span)),
            )
        })
    }

    #[inline]
    pub(crate) fn next_with<T>(
        &mut self,
        matched: impl FnOnce(&CaptureLocations, usize, bool, (usize, usize)) -> T,
    ) -> Option<Result<T, Error>> {
        self.cursor
            .next_with(self.compiled, self.subject, &mut self.locations, matched)
    }
}

impl Cursor {
    pub(crate) fn new(position: usize) -> Self {
        Self {
            position,
            after_empty: false,
            finished: false,
            validated: false,
        }
    }

    /// The next match of `compiled` in `subject`, both the same on every
    /// call, given to `matched` with the position the search started from,
    /// whether it was the retry after an empty match, and its span.
    #[inline]
    pub(crate) fn next_with<T>(
        &mut self,
        compiled: &Compiled,
        subject: &[u8],
        normal: &mut CaptureLocations,
        matched: impl FnOnce(&CaptureLocations, usize, bool, (usize, usize)) -> T,
    ) -> Option<Result<T, Error>> {
        let found = self.find(compiled, subject, normal, matched);
        if found.is_err() {
            self.finished = true;
        }
        found.transpose()
    }

    /// With `/u`, the subject from `position` on must be UTF-8, and
    /// `position` must not fall inside a character. A subject that itself
    /// starts with a continuation byte is malformed, not badly offset.
    #[inline]
    pub(crate) fn validate(
        compiled: &Compiled,
        subject: &[u8],
        position: usize,
    ) -> Result<(), Error> {
        if compiled.utf {
            if position > 0
                && subject
                    .get(position)
                    .is_some_and(|&byte| is_continuation(byte))
            {
                return Err(Error::Utf8Offset);
            }
            if std::str::from_utf8(&subject[position..]).is_err() {
                return Err(Error::Utf8);
            }
        }
        Ok(())
    }

    #[inline]
    fn find<T>(
        &mut self,
        compiled: &Compiled,
        subject: &[u8],
        normal: &mut CaptureLocations,
        matched: impl FnOnce(&CaptureLocations, usize, bool, (usize, usize)) -> T,
    ) -> Result<Option<T>, Error> {
        if self.finished {
            return Ok(None);
        }
        if !self.validated {
            Self::validate(compiled, subject, self.position)?;
            self.validated = true;
        }
        loop {
            let mut retry_locations;
            let (regex, locations) = if self.after_empty {
                let retry = compiled.retry()?;
                retry_locations = retry.locations();
                (&retry.regex, &mut *retry_locations)
            } else {
                (&compiled.matcher.regex, &mut *normal)
            };
            if let Some(found) = regex.captures_read_at(locations, subject, self.position)? {
                // \K in a lookahead can end a match before its start; PHP
                // reports that as an internal error.
                if found.end() < found.start() {
                    return Err(Error::Internal);
                }
                let result = matched(
                    locations,
                    self.position,
                    self.after_empty,
                    (found.start(), found.end()),
                );
                self.position = found.end();
                self.after_empty = found.start() == found.end();
                return Ok(Some(result));
            }
            if !self.after_empty || self.position == subject.len() {
                self.finished = true;
                return Ok(None);
            }
            // The retry failed: move one character on and search normally.
            self.position += 1;
            if compiled.utf {
                while subject
                    .get(self.position)
                    .is_some_and(|&byte| is_continuation(byte))
                {
                    self.position += 1;
                }
            }
            self.after_empty = false;
        }
    }
}

/// The number of groups through the last one that participated.
pub(crate) fn matched_groups(locations: &CaptureLocations) -> usize {
    (0..locations.len())
        .rfind(|&index| locations.get(index).is_some())
        .map_or(0, |index| index + 1)
}

/// A byte in the middle of a UTF-8 character: `10xxxxxx`.
fn is_continuation(byte: u8) -> bool {
    byte & 0xc0 == 0x80
}
