//! `deflate_add($ctx, $data, ZLIB_FINISH)` finishes and resets one member.

use flate2::{Compress, Compression, FlushCompress, Status};

use crate::format::{self, Checksum, Encoding};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flush {
    None,
    Partial,
    Sync,
    Full,
    Finish,
    Block,
}

impl Flush {
    pub(crate) fn from_php(value: i64) -> Option<Self> {
        Some(match value {
            0 => Self::None,
            1 => Self::Partial,
            2 => Self::Sync,
            3 => Self::Full,
            4 => Self::Finish,
            5 => Self::Block,
            _ => return None,
        })
    }
}

pub(crate) struct Encoder {
    // Allocate on first compression. A level-zero member written in one
    // call uses stored blocks directly and needs no codec.
    codec: Option<Compress>,
    encoding: Encoding,
    checksum: Checksum,
    level: u32,
    window: u8,
    dictionary: Option<Vec<u8>>,
    started: bool,
}

impl Encoder {
    pub(crate) fn new(
        encoding: Encoding,
        level: u32,
        window: u8,
        dictionary: Option<Vec<u8>>,
    ) -> Self {
        Self {
            codec: None,
            encoding,
            checksum: Checksum::new(encoding),
            level,
            window,
            dictionary: dictionary.filter(|bytes| !bytes.is_empty()),
            started: false,
        }
    }

    /// A fresh encoder with the same settings, for a fork of a snapshot,
    /// while nothing was compressed yet; `None` once compression started.
    pub(crate) fn unstarted_copy(&self) -> Option<Self> {
        (!self.started).then(|| {
            Self::new(
                self.encoding,
                self.level,
                self.window,
                self.dictionary.clone(),
            )
        })
    }

    pub(crate) fn add(&mut self, input: &[u8], flush: Flush) -> Result<Vec<u8>, ()> {
        if input.is_empty() && flush != Flush::Finish {
            return Ok(Vec::new());
        }
        let mut output = Vec::new();
        let first = !self.started;
        if first {
            self.encoding.header(
                &mut output,
                self.level,
                self.window,
                self.dictionary.as_deref(),
            );
            self.started = true;
        }
        self.checksum.update(input);
        let stored = self.level == 0 && flush == Flush::Finish;
        let finished = if stored && (first || self.codec.as_ref().is_none_or(|c| c.total_in() == 0))
        {
            format::stored(&mut output, input, true);
            true
        } else {
            // Only a subsequent member needs a clean dictionary. One-shot
            // calls and final output handlers drop the encoder after Finish.
            if first && let Some(codec) = &mut self.codec {
                codec.reset();
            }
            let codec = self
                .codec
                .get_or_insert_with(|| Compress::new(Compression::new(self.level), false));
            Self::compress(codec, input, &mut output, flush)?
        };
        if finished {
            let (trailer, length) = self.checksum.trailer();
            output.extend(&trailer[..length]);
            self.checksum = Checksum::new(self.encoding);
            self.dictionary = None;
            self.started = false;
        }
        Ok(output)
    }

    fn compress(
        codec: &mut Compress,
        input: &[u8],
        output: &mut Vec<u8>,
        flush: Flush,
    ) -> Result<bool, ()> {
        let flush = match flush {
            Flush::None => FlushCompress::None,
            Flush::Partial => FlushCompress::Partial,
            Flush::Sync | Flush::Block => FlushCompress::Sync,
            Flush::Full => FlushCompress::Full,
            Flush::Finish => FlushCompress::Finish,
        };
        let mut chunk = [0; 8192];
        let mut offset = 0;
        loop {
            let before_in = codec.total_in();
            let before_out = codec.total_out();
            let status = codec
                .compress(&input[offset..], &mut chunk, flush)
                .map_err(|_| ())?;
            let used = (codec.total_in() - before_in) as usize;
            let wrote = (codec.total_out() - before_out) as usize;
            offset += used;
            // Leave room for the member trailer (at most eight bytes).
            let trailer = if status == Status::StreamEnd { 8 } else { 0 };
            output.try_reserve(wrote + trailer).map_err(|_| ())?;
            output.extend_from_slice(&chunk[..wrote]);
            if status == Status::StreamEnd {
                return Ok(true);
            }
            if used == 0 && wrote == 0 {
                return if flush == FlushCompress::Finish {
                    Err(())
                } else {
                    Ok(false)
                };
            }
            if offset == input.len() && wrote < chunk.len() && flush != FlushCompress::Finish {
                return Ok(false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_member_starts_with_an_empty_dictionary() {
        for encoding in [Encoding::Raw, Encoding::Zlib, Encoding::Gzip] {
            for level in [0, 1, 6, 9] {
                let fresh = || Encoder::new(encoding, level, 15, None);
                let mut encoder = fresh();
                for data in [b"abc".as_slice(), b"", &[42; 9000]] {
                    let expected = fresh().add(data, Flush::Finish).unwrap();
                    assert_eq!(encoder.add(data, Flush::Finish).unwrap(), expected);
                    let mut reference = fresh();
                    for flush in [Flush::Sync, Flush::Finish] {
                        assert_eq!(
                            encoder.add(data, flush).unwrap(),
                            reference.add(data, flush).unwrap()
                        );
                    }
                }
            }
        }
    }
}
