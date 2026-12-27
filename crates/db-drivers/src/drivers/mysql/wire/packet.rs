//! The fields of a MySQL packet: `SELECT 'abc'` answers with a row of the
//! bytes `\x03abc`, a length and then as many bytes.

use std::io;

pub(in super::super) struct Reader<'a>(&'a [u8]);

/// The first byte of a cell that is NULL.
const NULL: u8 = 0xfb;

pub(in super::super) fn malformed() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Malformed packet")
}

impl<'a> Reader<'a> {
    #[inline]
    pub(in super::super) fn new(packet: &'a [u8]) -> Self {
        Self(packet)
    }

    pub(in super::super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(in super::super) fn rest(&self) -> &'a [u8] {
        self.0
    }

    #[inline]
    pub(in super::super) fn bytes(&mut self, count: usize) -> io::Result<&'a [u8]> {
        let (bytes, rest) = self.0.split_at_checked(count).ok_or_else(malformed)?;
        self.0 = rest;
        Ok(bytes)
    }

    #[inline]
    pub(in super::super) fn array<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let (bytes, rest) = self.0.split_first_chunk().ok_or_else(malformed)?;
        self.0 = rest;
        Ok(*bytes)
    }

    #[inline]
    pub(in super::super) fn u8(&mut self) -> io::Result<u8> {
        self.array::<1>().map(|[byte]| byte)
    }

    pub(in super::super) fn u16(&mut self) -> io::Result<u16> {
        self.array().map(u16::from_le_bytes)
    }

    pub(in super::super) fn u32(&mut self) -> io::Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub(in super::super) fn u64(&mut self) -> io::Result<u64> {
        self.array().map(u64::from_le_bytes)
    }

    /// A number in one byte, or in the two, three or eight that follow it.
    #[inline]
    pub(in super::super) fn number(&mut self) -> io::Result<u64> {
        match self.u8()? {
            small @ ..=0xfa => Ok(small.into()),
            0xfc => self.u16().map(u64::from),
            0xfd => {
                let [a, b, c] = self.array()?;
                Ok(u32::from_le_bytes([a, b, c, 0]).into())
            }
            0xfe => self.u64(),
            _ => Err(malformed()),
        }
    }

    #[inline]
    pub(in super::super) fn text(&mut self) -> io::Result<&'a [u8]> {
        let length = usize::try_from(self.number()?).map_err(|_| malformed())?;
        self.bytes(length)
    }

    /// Whether the next cell of a text row is NULL, which it then skips.
    #[inline]
    pub(in super::super) fn null(&mut self) -> bool {
        match self.0.split_first() {
            Some((&NULL, rest)) => {
                self.0 = rest;
                true
            }
            _ => false,
        }
    }

    /// Up to a zero byte, or to the end when there is none.
    pub(in super::super) fn until_zero(&mut self) -> &'a [u8] {
        let length = self.0.iter().position(|&byte| byte == 0);
        let text = &self.0[..length.unwrap_or(self.0.len())];
        self.0 = self.0.get(text.len() + 1..).unwrap_or_default();
        text
    }
}

pub(in super::super) fn push_number(out: &mut Vec<u8>, number: u64) {
    let bytes = number.to_le_bytes();
    match number {
        0..=0xfa => out.push(bytes[0]),
        0xfb..=0xffff => {
            out.push(0xfc);
            out.extend_from_slice(&bytes[..2]);
        }
        0x1_0000..=0xff_ffff => {
            out.push(0xfd);
            out.extend_from_slice(&bytes[..3]);
        }
        _ => {
            out.push(0xfe);
            out.extend_from_slice(&bytes);
        }
    }
}

pub(in super::super) fn push_text(out: &mut Vec<u8>, text: &[u8]) {
    push_number(out, text.len() as u64);
    out.extend_from_slice(text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_texts_come_back() -> io::Result<()> {
        for number in [
            0,
            250,
            251,
            252,
            0xffff,
            0x1_0000,
            0xff_ffff,
            0x100_0000,
            u64::MAX,
        ] {
            let mut out = Vec::new();
            push_number(&mut out, number);
            let mut reader = Reader::new(&out);
            assert_eq!(reader.number()?, number);
            assert!(reader.is_empty());
        }
        for length in [0, 250, 251, 70_000] {
            let text = vec![b'x'; length];
            let mut out = Vec::new();
            push_text(&mut out, &text);
            let mut reader = Reader::new(&out);
            assert!(!reader.null());
            assert_eq!(reader.text()?, text);
        }
        let mut reader = Reader::new(&[NULL, 0]);
        assert!(reader.null());
        assert_eq!(reader.text()?, b"");
        Ok(())
    }

    #[test]
    fn a_length_past_the_end_is_an_error() {
        for packet in [
            &b""[..],
            b"\x03ab",
            b"\xfc\xff",
            b"\xfd\xff\xff",
            b"\xfe\xff\xff\xff\xff\xff\xff\xff\xffabc",
            b"\xffabc",
        ] {
            assert!(Reader::new(packet).text().is_err(), "{packet:?}");
        }
    }
}
