//! Bytes that came in and were not used yet, in one piece.

/// Room for most results, so that a reply is one read.
const SMALL: usize = 16 * 1024;
/// For results that fill it.
const LARGE: usize = 64 * 1024;
/// Less room than this is not worth a read.
const WORTH_IT: usize = 4 * 1024;
/// A server that has sent this much of a packet may send the rest of it.
const BELIEVED: usize = 1024 * 1024;
/// What a connection keeps after a large result.
const KEPT: usize = 256 * 1024;

pub(super) struct Buffer {
    /// Always initialized to its end; `start..end` holds the bytes.
    bytes: Vec<u8>,
    start: usize,
    end: usize,
    /// The last read left no room.
    full: bool,
}

impl Buffer {
    pub(super) fn new() -> Self {
        Self {
            bytes: vec![0; SMALL],
            start: 0,
            end: 0,
            full: false,
        }
    }

    pub(super) fn start(&self) -> usize {
        self.start
    }

    pub(super) fn unread(&self) -> &[u8] {
        &self.bytes[self.start..self.end]
    }

    /// Everything, also what was used since the last [`Buffer::room`].
    pub(super) fn all(&self) -> &[u8] {
        &self.bytes[..self.end]
    }

    pub(super) fn all_mut(&mut self) -> &mut [u8] {
        &mut self.bytes[..self.end]
    }

    pub(super) fn consume(&mut self, count: usize) {
        self.start += count;
        debug_assert!(self.start <= self.end);
    }

    /// Space after the unread bytes, at least `wanted` bytes of it. It may
    /// move the unread bytes to the front.
    pub(super) fn room(&mut self, wanted: usize) -> &mut [u8] {
        if self.start == self.end {
            self.start = 0;
            self.end = 0;
            if self.bytes.len() > KEPT {
                self.bytes = vec![0; SMALL];
            }
        }
        if self.bytes.len() - self.end < wanted.max(WORTH_IT) {
            self.bytes.copy_within(self.start..self.end, 0);
            self.end -= self.start;
            self.start = 0;
        }
        if self.bytes.len() - self.end < wanted {
            let needed = self.end + wanted;
            self.bytes.resize(needed.max(2 * self.bytes.len()), 0);
        } else if self.full && self.bytes.len() < LARGE {
            self.bytes.resize(LARGE, 0);
        }
        &mut self.bytes[self.end..]
    }

    /// [`Buffer::room`] for bytes of which the server says that they will
    /// come. The room grows with what is there, so that `\xff\xff\xff` does
    /// not reserve 16 MB by itself.
    pub(super) fn room_for(&mut self, promised: usize) -> &mut [u8] {
        let arrived = self.end - self.start;
        self.room(match arrived < BELIEVED {
            true => promised.min(arrived.max(SMALL)),
            false => promised,
        })
    }

    #[cfg(test)]
    pub(super) fn capacity(&self) -> usize {
        self.bytes.len()
    }

    /// `count` bytes of the room hold something now.
    pub(super) fn filled(&mut self, count: usize) {
        self.end += count;
        debug_assert!(self.end <= self.bytes.len());
        self.full = self.end == self.bytes.len();
    }
}
