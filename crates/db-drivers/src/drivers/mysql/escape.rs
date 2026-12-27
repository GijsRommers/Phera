//! `'O\'Reilly'`: text between quotes, as MySQL reads it.
//!
//! In some character sets the second byte of a character can be a backslash.
//! `\xbf'` with a backslash before its quote is, for `charset=gbk`, the one
//! character `\xbf\` and then a quote that ends the text. So whole characters
//! are copied as they are, and the first byte of an incomplete one gets a
//! backslash itself, which keeps it from joining the next byte.

/// Which bytes belong together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Encoding {
    /// `latin1` has no such characters. In `utf8mb4`, none of the bytes after
    /// the first is one that ends the text or escapes.
    #[default]
    Single,
    Big5,
    /// `sjis` and `cp932`
    Sjis,
    /// `ujis` and `eucjpms`
    Ujis,
    Euckr,
    Gb2312,
    Gbk,
    Gb18030,
}

impl Encoding {
    /// For the name in `charset=gbk`.
    pub fn of(charset: &str) -> Self {
        match charset.to_ascii_lowercase().as_str() {
            "big5" => Self::Big5,
            "sjis" | "cp932" => Self::Sjis,
            "ujis" | "eucjpms" => Self::Ujis,
            "euckr" => Self::Euckr,
            "gb2312" => Self::Gb2312,
            "gbk" => Self::Gbk,
            "gb18030" => Self::Gb18030,
            _ => Self::Single,
        }
    }

    /// The length of the character of several bytes at the start, or 0.
    fn character(self, text: &[u8]) -> usize {
        let first = text[0];
        let second = text.get(1).copied().unwrap_or_default();
        let third = text.get(2).copied().unwrap_or_default();
        let fourth = text.get(3).copied().unwrap_or_default();
        let trail = |byte: u8| matches!(byte, 0x40..=0x7e | 0x80..=0xfe);
        let euc = |byte: u8| matches!(byte, 0xa1..=0xfe);
        match self {
            Self::Single => 0,
            Self::Big5 if self.starts(first) && matches!(second, 0x40..=0x7e | 0xa1..=0xfe) => 2,
            Self::Sjis if self.starts(first) && matches!(second, 0x40..=0x7e | 0x80..=0xfc) => 2,
            Self::Ujis => match first {
                0xa1..=0xfe if euc(second) => 2,
                0x8e if matches!(second, 0xa1..=0xdf) => 2,
                0x8f if euc(second) && euc(third) => 3,
                _ => 0,
            },
            Self::Euckr if first >= 0x80 && euc(second) => 2,
            Self::Gb2312 if self.starts(first) && euc(second) => 2,
            Self::Gbk | Self::Gb18030 if self.starts(first) && trail(second) => 2,
            Self::Gb18030
                if self.starts(first)
                    && second.is_ascii_digit()
                    && self.starts(third)
                    && fourth.is_ascii_digit() =>
            {
                4
            }
            _ => 0,
        }
    }

    /// Whether the byte could be the first of several.
    fn starts(self, byte: u8) -> bool {
        match self {
            Self::Single => false,
            Self::Big5 => matches!(byte, 0xa1..=0xf9),
            Self::Sjis => matches!(byte, 0x81..=0x9f | 0xe0..=0xfc),
            Self::Ujis => matches!(byte, 0x8e | 0x8f | 0xa1..=0xfe),
            Self::Euckr => matches!(byte, 0xa1..=0xfe),
            Self::Gb2312 => matches!(byte, 0xa1..=0xf7),
            // PHP forgets about gb18030 here, so that `\x81'` gets out.
            Self::Gbk | Self::Gb18030 => matches!(byte, 0x81..=0xfe),
        }
    }
}

/// How a session reads the text between quotes.
#[derive(Clone, Copy, Debug)]
pub struct Quoting {
    pub encoding: Encoding,
    /// False with `sql_mode = NO_BACKSLASH_ESCAPES`.
    pub backslashes: bool,
}

impl Quoting {
    /// `$pdo->quote($text)`
    pub fn quote(self, text: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(text.len() + 2);
        self.push_quoted(&mut out, text);
        out
    }

    pub fn push_quoted(self, out: &mut Vec<u8>, text: &[u8]) {
        out.push(b'\'');
        self.push(out, text);
        out.push(b'\'');
    }

    /// `$mysqli->real_escape_string($text)`
    pub fn push(self, out: &mut Vec<u8>, text: &[u8]) {
        let encoding = self.encoding;
        // What was looked at and needs no change.
        let mut copied = 0;
        let mut at = 0;
        while let Some(&byte) = text.get(at) {
            let mut escaped = None;
            if byte >= 0x80 {
                if encoding != Encoding::Single {
                    let length = encoding.character(&text[at..]);
                    if length > 0 {
                        at += length;
                        continue;
                    }
                    if self.backslashes && encoding.starts(byte) {
                        escaped = Some([b'\\', byte]);
                    }
                }
            } else if self.backslashes {
                escaped = match byte {
                    0 => Some(*b"\\0"),
                    b'\n' => Some(*b"\\n"),
                    b'\r' => Some(*b"\\r"),
                    0x1a => Some(*b"\\Z"),
                    b'\\' | b'\'' | b'"' => Some([b'\\', byte]),
                    _ => None,
                };
            } else if byte == b'\'' {
                escaped = Some(*b"''");
            }
            if let Some(escaped) = escaped {
                out.extend_from_slice(&text[copied..at]);
                out.extend_from_slice(&escaped);
                copied = at + 1;
            }
            at += 1;
        }
        out.extend_from_slice(&text[copied..]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quoted(charset: &str, text: &[u8]) -> Vec<u8> {
        let encoding = Encoding::of(charset);
        let quoting = Quoting {
            encoding,
            backslashes: true,
        };
        quoting.quote(text)
    }

    /// Whether the server finds the end of the text only at its end.
    fn holds(encoding: Encoding, quoted: &[u8]) -> bool {
        let mut at = 1;
        while at < quoted.len() {
            let length = encoding.character(&quoted[at..]);
            match quoted[at] {
                _ if length > 0 => at += length,
                b'\\' => at += 2,
                b'\'' => return at == quoted.len() - 1,
                _ => at += 1,
            }
        }
        false
    }

    #[test]
    fn no_text_gets_out_of_its_quotes() {
        let charsets = [
            "latin1", "utf8", "utf8mb4", "big5", "sjis", "cp932", "ujis", "eucjpms", "euckr",
            "gb2312", "gbk", "gb18030",
        ];
        for charset in charsets {
            let encoding = Encoding::of(charset);
            for first in 0..=255 {
                for second in [
                    first, 0x30, 0x40, 0x5c, 0x80, 0x8e, 0x8f, 0xa1, 0xbf, 0xfe, 0x27,
                ] {
                    for rest in [&b"'"[..], b"\\'", b"\\", b"", b"\x81'", b"0\\'", b"\xa1'"] {
                        let text = [&[first, second][..], rest].concat();
                        let quoted = quoted(charset, &text);
                        assert!(holds(encoding, &quoted), "{charset} {text:x?} {quoted:x?}");
                    }
                }
            }
        }
    }

    #[test]
    fn characters_stay_whole() {
        assert_eq!(quoted("gbk", b"\xbf\\'"), b"'\xbf\\\\''");
        assert_eq!(quoted("gbk", b"\xbf'"), b"'\\\xbf\\''");
        assert_eq!(quoted("sjis", b"\x95\\"), b"'\x95\\'");
        assert_eq!(
            quoted("utf8mb4", "é'😀\"".as_bytes()),
            "'é\\'😀\\\"'".as_bytes()
        );
        assert_eq!(quoted("utf8", b"\xf0\x9f\x98\x80"), b"'\xf0\x9f\x98\x80'");
        assert_eq!(quoted("utf8mb4", b"\xe4'\xff"), b"'\xe4\\'\xff'");
        assert_eq!(quoted("latin1", b"\xe4\0\n\r\x1a"), b"'\xe4\\0\\n\\r\\Z'");
        let plain = Quoting {
            encoding: Encoding::Gbk,
            backslashes: false,
        };
        assert_eq!(plain.quote(b"\xbf\\'\\\""), b"'\xbf\\''\\\"'");
    }
}
