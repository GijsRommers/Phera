//! A PHP string as a JSON string.
//!
//! ```php
//! json_encode("a/é\x01");                         // "a\/\u00e9\u0001"
//! json_encode("<a>", JSON_HEX_TAG);                // "\u003Ca\u003E"
//! json_encode("\xffa", JSON_INVALID_UTF8_IGNORE);  // "a"
//! ```

use crate::error::Error;
use crate::flags::{EncodeFlags, InvalidUtf8};

const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";

/// Appends `bytes` to `out` as a quoted JSON string. On an error `out` may
/// hold part of the string; the caller truncates it.
pub(crate) fn encode_string(
    out: &mut Vec<u8>,
    bytes: &[u8],
    flags: EncodeFlags,
    plain_bytes: &PlainBytes,
) -> Result<(), Error> {
    out.reserve(bytes.len().saturating_add(2));
    out.push(b'"');
    let mut remaining = bytes;
    while !remaining.is_empty() {
        let plain = plain_bytes.prefix(remaining);
        let (run, rest) = remaining.split_at(plain);
        if !run.is_empty() {
            out.extend_from_slice(run);
        }
        if rest.is_empty() {
            break;
        }
        let first = rest[0];
        if first < 0x80 {
            escape_char(first as char, flags, out);
            remaining = &rest[1..];
            continue;
        }
        let end = rest.iter().position(u8::is_ascii).unwrap_or(rest.len());
        encode_non_ascii(out, &rest[..end], flags)?;
        remaining = &rest[end..];
    }
    out.push(b'"');
    Ok(())
}

/// ASCII always starts a new character, even after malformed input. Within
/// the run validate whole spans, but consume each invalid sequence using
/// PHP's boundaries, which can differ from Rust's UTF-8 error length.
fn encode_non_ascii(out: &mut Vec<u8>, mut bytes: &[u8], flags: EncodeFlags) -> Result<(), Error> {
    while let Some(chunk) = bytes.utf8_chunks().next() {
        let text = chunk.valid();
        if flags.unescaped_unicode
            && (flags.unescaped_line_terminators || !text.contains(['\u{2028}', '\u{2029}']))
        {
            out.extend_from_slice(text.as_bytes());
        } else {
            for character in text.chars() {
                escape_char(character, flags, out);
            }
        }
        bytes = &bytes[text.len()..];
        if bytes.is_empty() {
            break;
        }
        match flags.invalid_utf8 {
            InvalidUtf8::Ignore => {}
            InvalidUtf8::Substitute => escape_char(char::REPLACEMENT_CHARACTER, flags, out),
            InvalidUtf8::Fail => return Err(Error::Utf8),
        }
        bytes = &bytes[sequence_length(bytes)..];
    }
    Ok(())
}

/// The ASCII bytes that need no escaping under `flags`, one bit each, so
/// that the scan for the next byte to escape tests a bit per byte.
pub(crate) struct PlainBytes {
    bits: [u64; 2],
    scan_words: bool,
}

impl PlainBytes {
    pub(crate) fn new(flags: EncodeFlags) -> Self {
        // `0x20..=0x7f` except `"` and `\`.
        let mut bits = [!0u64 << 32 & !(1 << b'"'), !(1u64 << (b'\\' - 64))];
        let mut clear = |byte: u8, escaped: bool| {
            if escaped {
                bits[usize::from(byte >> 6)] &= !(1 << (byte & 63));
            }
        };
        clear(b'/', !flags.unescaped_slashes);
        clear(b'<', flags.hex_tag);
        clear(b'>', flags.hex_tag);
        clear(b'&', flags.hex_amp);
        clear(b'\'', flags.hex_apos);
        Self {
            bits,
            scan_words: !(flags.hex_tag || flags.hex_amp || flags.hex_apos),
        }
    }

    #[inline]
    fn prefix(&self, bytes: &[u8]) -> usize {
        let Some((&first, rest)) = bytes.split_first() else {
            return 0;
        };
        if !self.contains(first) {
            return 0;
        }
        if self.scan_words && bytes.len() >= 4 {
            if self.contains(b'/') {
                scan::<false, false, true>(bytes)
            } else {
                scan::<true, false, true>(bytes)
            }
        } else {
            1 + rest.iter().take_while(|&&byte| self.contains(byte)).count()
        }
    }

    #[inline(always)]
    fn contains(&self, byte: u8) -> bool {
        byte < 0x80 && self.bits[usize::from(byte >> 6)] >> (byte & 63) & 1 != 0
    }
}

/// Find the first byte requiring special handling in a JSON string.
/// Decoding can accept raw slashes and validate UTF-8 separately.
#[inline]
pub(crate) fn plain_run<const ESCAPE_SLASH: bool, const ALLOW_UTF8: bool>(bytes: &[u8]) -> usize {
    scan::<ESCAPE_SLASH, ALLOW_UTF8, false>(bytes)
}

#[inline]
fn scan<const ESCAPE_SLASH: bool, const ALLOW_UTF8: bool, const ENCODE: bool>(
    bytes: &[u8],
) -> usize {
    let plain = |byte: u8| {
        (byte >= 0x20)
            & (ALLOW_UTF8 | byte.is_ascii())
            & (byte != b'"')
            & (byte != b'\\')
            & (!ESCAPE_SLASH | (byte != b'/'))
    };
    // A native word also covers short field names and the tail of longer
    // strings without a cross-word borrow in each delimiter check.
    const ONES: u64 = u64::from_le_bytes([1; 8]);
    let special_mask = |word: u64| {
        // Put the first byte in the low lane. A borrow can flag a later
        // lane too, but cannot change the first set high bit.
        // A control byte borrows when subtracting space. XOR makes a
        // delimiter zero so that subtracting one flags it the same way.
        let matches = |byte: u8| (word ^ (u64::from(byte) * ONES)).wrapping_sub(ONES);
        let mut special = word.wrapping_sub(0x20 * ONES) | matches(b'"') | matches(b'\\');
        if ESCAPE_SLASH {
            special |= matches(b'/');
        }
        // The high bit of a non-ASCII byte overrides every ASCII test.
        if ALLOW_UTF8 {
            special &= !word;
        } else {
            special |= word;
        }
        special & (0x80 * ONES)
    };
    let mut tail = bytes;
    while let Some((chunk, rest)) = tail.split_first_chunk::<8>() {
        let mask = special_mask(u64::from_le_bytes(*chunk));
        if mask != 0 {
            return bytes.len() - tail.len() + (mask.trailing_zeros() / 8) as usize;
        }
        tail = rest;
    }
    if !ENCODE {
        return bytes.len() - tail.len() + tail.iter().take_while(|&&byte| plain(byte)).count();
    }
    // Overlap the last full word with already checked bytes. They cannot
    // contain the first escape, so offsets are relative to that last word.
    if tail.is_empty() {
        return bytes.len();
    }
    if let Some(last) = bytes.last_chunk::<8>() {
        let mask = special_mask(u64::from_le_bytes(*last));
        return bytes.len() - 8 + (mask.trailing_zeros() / 8) as usize;
    }
    // For 4..=7 bytes the two loads overlap. Skip duplicate lanes when
    // translating a match in the upper half back to its input offset.
    if let (Some(first), Some(last)) = (bytes.first_chunk::<4>(), bytes.last_chunk::<4>()) {
        let word =
            u64::from(u32::from_le_bytes(*first)) | (u64::from(u32::from_le_bytes(*last)) << 32);
        let lane = (special_mask(word).trailing_zeros() / 8) as usize;
        return if lane < 4 {
            lane
        } else {
            bytes.len() + lane - 8
        };
    }
    bytes.iter().take_while(|&&byte| plain(byte)).count()
}

/// Length of the UTF-8 sequence that starts `bytes`, valid or not. As in
/// PHP, a malformed sequence ends before the first byte that cannot
/// continue it (an ASCII byte or a lead byte), and IGNORE or SUBSTITUTE
/// then applies to the sequence as a whole.
fn sequence_length(bytes: &[u8]) -> usize {
    let width = match bytes[0] {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => 1,
    };
    let starts_a_character = |byte: &u8| *byte < 0x80 || (0xc2..=0xf4).contains(byte);
    bytes
        .iter()
        .take(width)
        .skip(1)
        .position(starts_a_character)
        .map_or(width.min(bytes.len()), |index| index + 1)
}

#[inline]
fn push_unicode_escape(out: &mut Vec<u8>, unit: u16) {
    out.extend_from_slice(&[
        b'\\',
        b'u',
        HEX_LOWER[((unit >> 12) & 0xf) as usize],
        HEX_LOWER[((unit >> 8) & 0xf) as usize],
        HEX_LOWER[((unit >> 4) & 0xf) as usize],
        HEX_LOWER[(unit & 0xf) as usize],
    ]);
}

/// Appends one character, escaped as the flags ask. Escapes use lower-case
/// hex, except the `JSON_HEX_*` ones, which PHP writes in upper case.
fn escape_char(character: char, flags: EncodeFlags, out: &mut Vec<u8>) {
    match character {
        '"' if flags.hex_quot => out.extend_from_slice(b"\\u0022"),
        '"' => out.extend_from_slice(b"\\\""),
        '\\' => out.extend_from_slice(b"\\\\"),
        '/' if !flags.unescaped_slashes => out.extend_from_slice(b"\\/"),
        '\u{8}' => out.extend_from_slice(b"\\b"),
        '\u{c}' => out.extend_from_slice(b"\\f"),
        '\n' => out.extend_from_slice(b"\\n"),
        '\r' => out.extend_from_slice(b"\\r"),
        '\t' => out.extend_from_slice(b"\\t"),
        '<' if flags.hex_tag => out.extend_from_slice(b"\\u003C"),
        '>' if flags.hex_tag => out.extend_from_slice(b"\\u003E"),
        '&' if flags.hex_amp => out.extend_from_slice(b"\\u0026"),
        '\'' if flags.hex_apos => out.extend_from_slice(b"\\u0027"),
        character if character < ' ' => push_unicode_escape(out, character as u16),
        '\u{2028}' | '\u{2029}' if flags.unescaped_unicode && !flags.unescaped_line_terminators => {
            push_unicode_escape(out, character as u16);
        }
        character if character.is_ascii() => out.push(character as u8),
        character if flags.unescaped_unicode => {
            let mut buf = [0u8; 4];
            out.extend_from_slice(character.encode_utf8(&mut buf).as_bytes());
        }
        character => {
            let mut units = [0u16; 2];
            for unit in character.encode_utf16(&mut units) {
                push_unicode_escape(out, *unit);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flags;

    #[test]
    fn run_scan_matches_scalar_for_every_byte_and_alignment() {
        for bits in [
            0,
            flags::UNESCAPED_SLASHES,
            flags::HEX_TAG,
            flags::HEX_AMP | flags::HEX_APOS,
        ] {
            let plain = PlainBytes::new(EncodeFlags::from_bits(bits));
            for position in 0..48 {
                let mut bytes = [b'a'; 49];
                for byte in 0..=255 {
                    bytes[position] = byte;
                    let expected = bytes.iter().take_while(|&&b| plain.contains(b)).count();
                    // Scan both a full buffer and a prefix ending exactly on
                    // the tested byte, including incomplete final words.
                    for input in [&bytes[..], &bytes[..=position]] {
                        assert_eq!(
                            plain.prefix(input),
                            expected.min(input.len()),
                            "{byte} at {position}, len {}",
                            input.len()
                        );
                    }
                    let end = if matches!(byte, 0..=31 | b'"' | b'\\') {
                        position
                    } else {
                        bytes.len()
                    };
                    for input in [&bytes[..], &bytes[..=position]] {
                        assert_eq!(
                            plain_run::<false, true>(input),
                            end.min(input.len()),
                            "{byte} at {position}, len {}",
                            input.len()
                        );
                    }
                }
            }
        }
    }
}
