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
use crate::mark::Marks;
use pcre2::bytes::CaptureLocations;

/// The span of each group of one match, group 0 being the whole match;
/// `None` for a group that did not take part.
pub(crate) type Captures = Vec<Option<(usize, usize)>>;
pub(crate) type MarkedCaptures<'a> = (Captures, Option<&'a [u8]>);

/// The matches of `compiled` in `subject` from `position` on, as an
/// iterator. An error ends it.
pub(crate) struct Scanner<'a> {
    compiled: &'a Compiled,
    subject: &'a [u8],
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
    /// Borrowed from the pattern for the scan and given back by
    /// [`Cursor::release`]; `None` only once given back.
    locations: Option<CaptureLocations>,
    /// Match data for the retry pattern, made on the first retry.
    retry_locations: Option<CaptureLocations>,
}

impl Drop for Scanner<'_> {
    fn drop(&mut self) {
        self.cursor.release(self.compiled);
    }
}

impl Iterator for Scanner<'_> {
    type Item = Result<Captures, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_with(|locations, _, _, _| captures(locations))
    }
}

impl<'a> Scanner<'a> {
    /// `position` must be at most `subject.len()`; `preg_match` checks its
    /// offset before it gets here.
    pub(crate) fn new(compiled: &'a Compiled, subject: &'a [u8], position: usize) -> Self {
        Self {
            compiled,
            subject,
            cursor: Cursor::new(compiled, position),
        }
    }

    /// Runs the retry that would follow an empty match, for its error only.
    /// `preg_match` without `$matches` does this in PHP: a backtrack limit
    /// hit there makes it return false.
    pub(crate) fn check_empty_retry(&mut self) -> Result<(), Error> {
        let cursor = &mut self.cursor;
        if cursor.after_empty {
            let retry = self.compiled.retry()?;
            let locations = cursor
                .retry_locations
                .get_or_insert_with(|| retry.capture_locations());
            retry.captures_read_at(locations, self.subject, cursor.position)?;
        }
        Ok(())
    }

    /// Counts matches without copying capture positions into Rust vectors.
    pub(crate) fn count_up_to(&mut self, limit: usize) -> Result<usize, Error> {
        std::iter::from_fn(|| self.next_with(|_, _, _, _| ()))
            .take(limit)
            .try_fold(0, |count, found| found.map(|()| count + 1))
    }

    pub(crate) fn next_marked<'m>(
        &mut self,
        marks: &'m Marks,
    ) -> Option<Result<MarkedCaptures<'m>, Error>> {
        let subject = self.subject;
        self.next_with(|locations, position, retry, span| {
            (
                captures(locations),
                marks.find(subject, position, retry, span),
            )
        })
    }

    fn next_with<T>(
        &mut self,
        matched: impl FnOnce(&CaptureLocations, usize, bool, (usize, usize)) -> T,
    ) -> Option<Result<T, Error>> {
        self.cursor.next_with(self.compiled, self.subject, matched)
    }
}

impl Cursor {
    /// A scan of `compiled` from `position` on.
    pub(crate) fn new(compiled: &Compiled, position: usize) -> Self {
        Self {
            position,
            after_empty: false,
            finished: false,
            validated: false,
            locations: Some(compiled.take_locations()),
            retry_locations: None,
        }
    }

    /// Gives the match data back to `compiled`, the pattern this cursor
    /// scans, for its next scan.
    pub(crate) fn release(&mut self, compiled: &Compiled) {
        if let Some(locations) = self.locations.take() {
            compiled.put_back_locations(locations);
        }
    }

    /// The next match of `compiled` in `subject`, both the same on every
    /// call, given to `matched` with the position the search started from,
    /// whether it was the retry after an empty match, and its span.
    pub(crate) fn next_with<T>(
        &mut self,
        compiled: &Compiled,
        subject: &[u8],
        matched: impl FnOnce(&CaptureLocations, usize, bool, (usize, usize)) -> T,
    ) -> Option<Result<T, Error>> {
        let found = self.find(compiled, subject, matched);
        if found.is_err() {
            self.finished = true;
        }
        found.transpose()
    }

    /// With `/u`, the subject from `position` on must be UTF-8, and
    /// `position` must not fall inside a character.
    fn validate(&self, compiled: &Compiled, subject: &[u8]) -> Result<(), Error> {
        if compiled.utf {
            if subject
                .get(self.position)
                .is_some_and(|&byte| is_continuation(byte))
            {
                return Err(Error::Utf8Offset);
            }
            if std::str::from_utf8(&subject[self.position..]).is_err() {
                return Err(Error::Utf8);
            }
        }
        Ok(())
    }

    fn find<T>(
        &mut self,
        compiled: &Compiled,
        subject: &[u8],
        matched: impl FnOnce(&CaptureLocations, usize, bool, (usize, usize)) -> T,
    ) -> Result<Option<T>, Error> {
        if self.finished {
            return Ok(None);
        }
        if !self.validated {
            self.validate(compiled, subject)?;
            self.validated = true;
        }
        loop {
            let (regex, locations) = if self.after_empty {
                let retry = compiled.retry()?;
                let locations = self
                    .retry_locations
                    .get_or_insert_with(|| retry.capture_locations());
                (retry, locations)
            } else {
                let locations = self
                    .locations
                    .get_or_insert_with(|| compiled.take_locations());
                (&compiled.regex, locations)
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

/// Copies the span of each group into `captures`, reusing its memory.
pub(crate) fn fill_captures(captures: &mut Captures, locations: &CaptureLocations) {
    captures.clear();
    captures.extend((0..locations.len()).map(|i| locations.get(i)));
}

fn captures(locations: &CaptureLocations) -> Captures {
    (0..locations.len()).map(|i| locations.get(i)).collect()
}

/// A byte in the middle of a UTF-8 character: `10xxxxxx`.
fn is_continuation(byte: u8) -> bool {
    byte & 0xc0 == 0x80
}
