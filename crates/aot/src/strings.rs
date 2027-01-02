//! Deduplicated byte/string pool shared across all sections and units of a `.phb` image.

use indexmap::IndexSet;

use crate::error::ImageError;

/// Index into the `STRINGS` section of a `.phb` image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct StringId(pub u32);

/// Builds a deduplicated byte arena in deterministic insertion order.
#[derive(Default)]
pub struct StringPoolBuilder {
    entries: IndexSet<Box<[u8]>>,
}

impl StringPoolBuilder {
    pub fn intern_bytes(&mut self, bytes: &[u8]) -> Result<StringId, ImageError> {
        if let Some(index) = self.entries.get_index_of(bytes) {
            return Ok(StringId(index as u32));
        }
        let id = u32::try_from(self.entries.len())
            .map(StringId)
            .map_err(|_| ImageError::Encode("string pool exceeds u32::MAX entries".into()))?;
        self.entries.insert(bytes.into());
        Ok(id)
    }

    pub fn intern_str(&mut self, text: &str) -> Result<StringId, ImageError> {
        self.intern_bytes(text.as_bytes())
    }

    /// Store the count, then one length per entry, then the concatenated
    /// bytes. Lengths below 255 take one byte. An escape precedes a u64.
    pub fn encode(&self) -> Result<Vec<u8>, ImageError> {
        let count = u32::try_from(self.entries.len())
            .map_err(|_| ImageError::Encode("string pool count overflow".into()))?;
        let mut out = Vec::with_capacity(4 + self.entries.len());
        out.extend_from_slice(&count.to_le_bytes());
        let mut bytes = Vec::new();
        for entry in &self.entries {
            if entry.len() < 255 {
                out.push(entry.len() as u8);
            } else {
                out.push(255);
                out.extend_from_slice(&(entry.len() as u64).to_le_bytes());
            }
            bytes.extend_from_slice(entry);
        }
        out.extend_from_slice(crate::block::Encoder::default().pack(&bytes)?);
        Ok(out)
    }
}

/// Decoded immutable `STRINGS` section held by an open `.phb` image.
#[derive(Debug)]
pub struct StringPool {
    offsets: Box<[usize]>,
    data: Box<[u8]>,
}

impl StringPool {
    pub fn decode(bytes: &[u8]) -> Result<Self, ImageError> {
        let truncated = || ImageError::Corrupt("STRINGS length table truncated".into());
        let overflow = || ImageError::Corrupt("STRINGS offsets overflow".into());
        let (count, mut rest) = bytes.split_first_chunk::<4>().ok_or_else(truncated)?;
        let count = u32::from_le_bytes(*count) as usize;
        if count > rest.len() {
            return Err(truncated());
        }
        let mut offsets = Vec::with_capacity(count.min(4096) + 1);
        let mut end = 0usize;
        offsets.push(end);
        for _ in 0..count {
            let (&len, tail) = rest.split_first().ok_or_else(truncated)?;
            rest = tail;
            let len = if len == 255 {
                let (wide, tail) = rest.split_first_chunk::<8>().ok_or_else(truncated)?;
                rest = tail;
                usize::try_from(u64::from_le_bytes(*wide)).map_err(|_| overflow())?
            } else {
                usize::from(len)
            };
            end = end.checked_add(len).ok_or_else(overflow)?;
            offsets.push(end);
        }
        let data = if rest.len() == end {
            rest.into()
        } else {
            crate::block::unpack(rest, end)?.into_boxed_slice()
        };
        Ok(Self {
            offsets: offsets.into_boxed_slice(),
            data,
        })
    }

    pub fn len(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_bytes(&self, id: StringId) -> Result<&[u8], ImageError> {
        let idx = id.0 as usize;
        let Some(&start) = self.offsets.get(idx) else {
            return Err(ImageError::Corrupt(format!(
                "string id {} out of range (pool len {})",
                id.0,
                self.len()
            )));
        };
        let Some(&end) = self.offsets.get(idx + 1) else {
            return Err(ImageError::Corrupt(format!(
                "string id {} end offset out of range",
                id.0
            )));
        };
        self.data
            .get(start..end)
            .ok_or_else(|| ImageError::Corrupt("string slice out of bounds".into()))
    }

    pub fn get_str(&self, id: StringId) -> Result<&str, ImageError> {
        let bytes = self.get_bytes(id)?;
        std::str::from_utf8(bytes)
            .map_err(|_| ImageError::Corrupt(format!("string id {} is not valid UTF-8", id.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_and_wide_binary_strings_share_ids() {
        let mut pool = StringPoolBuilder::default();
        for (index, len) in [0, 254, 255, 65536].into_iter().enumerate() {
            let id = StringId(index as u32);
            assert_eq!(pool.intern_bytes(&vec![255; len]).unwrap(), id);
            assert_eq!(pool.intern_bytes(&vec![255; len]).unwrap(), id);
        }
        let bytes = pool.encode().unwrap();
        assert!(bytes.len() < 65536);
        let decoded = StringPool::decode(&bytes).unwrap();
        for (index, len) in [0, 254, 255, 65536].into_iter().enumerate() {
            assert_eq!(
                decoded.get_bytes(StringId(index as u32)).unwrap(),
                vec![255; len]
            );
        }
        assert!(StringPool::decode(&bytes[..8]).is_err());
        assert!(StringPool::decode(&[1, 0, 0, 0, 0, 1]).is_err());
    }
}
