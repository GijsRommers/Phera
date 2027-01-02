//! Independently compressed PHB payloads. Keep large or incompressible
//! blocks verbatim. The stored length is always smaller for DEFLATE.
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};

use crate::ImageError;

// Bound the allocation a compressed block can demand from its length field.
// This is a compression limit, not a limit on the size of an image or unit.
const MAX: usize = 64 * 1024 * 1024;

#[derive(Default)]
pub(crate) struct Encoder {
    stream: Option<Compress>,
    scratch: Vec<u8>,
}

impl Encoder {
    pub(crate) fn pack<'a>(&'a mut self, raw: &'a [u8]) -> Result<&'a [u8], ImageError> {
        if !(256..=MAX).contains(&raw.len()) {
            return Ok(raw);
        }
        let stream = self
            .stream
            .get_or_insert_with(|| Compress::new(Compression::fast(), false));
        stream.reset();
        self.scratch.clear();
        self.scratch.reserve(raw.len());
        let status = stream
            .compress_vec(raw, &mut self.scratch, FlushCompress::Finish)
            .map_err(|error| ImageError::Encode(error.to_string()))?;
        if status == Status::StreamEnd && self.scratch.len() < raw.len() {
            Ok(&self.scratch)
        } else {
            Ok(raw)
        }
    }
}

pub(crate) fn unpack(stored: &[u8], expected: usize) -> Result<Vec<u8>, ImageError> {
    if expected > MAX || stored.len() >= expected {
        return Err(ImageError::Corrupt(
            "invalid compressed block length".into(),
        ));
    }
    let mut stream = Decompress::new(false);
    // One byte of slack lets the decoder distinguish an exact fit from
    // output exhaustion before the final end-of-block marker.
    let mut out = Vec::with_capacity(expected + 1);
    let status = stream
        .decompress_vec(stored, &mut out, FlushDecompress::Finish)
        .map_err(|error| ImageError::Corrupt(error.to_string()))?;
    if status != Status::StreamEnd
        || out.len() != expected
        || stream.total_in() != stored.len() as u64
    {
        return Err(ImageError::Corrupt("invalid compressed block".into()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_independent_streams() {
        let mut encoder = Encoder::default();
        for size in [2048, 4096, 1024] {
            let input = vec![42; size];
            let mut stored = encoder.pack(&input).unwrap().to_vec();
            assert!(stored.len() < size);
            assert_eq!(unpack(&stored, size).unwrap(), input);
            assert!(unpack(&stored, MAX + 1).is_err());
            assert!(unpack(&stored, size - 1).is_err());
            assert!(unpack(&stored, size + 1).is_err());
            assert!(unpack(&stored[..stored.len() - 1], size).is_err());
            stored.push(0);
            assert!(unpack(&stored, size).is_err());
        }
        assert_eq!(encoder.pack(b"small").unwrap(), b"small");
    }
}
