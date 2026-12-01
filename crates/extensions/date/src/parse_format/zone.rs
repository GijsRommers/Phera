//! In parsed strings `EDT` is a fixed abbreviation, while `America/New_York` has rules.
//! Abbreviation priority follows timelib's table, not the host timezone database.
use super::result::ParsedZone;
use crate::zone::Zone;
use std::sync::OnceLock;

pub fn parse(input: &[u8], position: &mut usize) -> (ParsedZone, bool) {
    let mut parentheses = 0;
    while let Some(byte @ (b' ' | b'\t' | b'(')) = input.get(*position) {
        parentheses += usize::from(*byte == b'(');
        *position += 1;
    }
    if input.get(*position..*position + 3) == Some(b"GMT")
        && matches!(input.get(*position + 3), Some(b'+' | b'-'))
    {
        *position += 3;
    }
    let result = if let Some(sign @ (b'+' | b'-')) = input.get(*position).copied() {
        *position += 1;
        let start = *position;
        while input
            .get(*position)
            .is_some_and(|b| b.is_ascii_digit() || *b == b':')
        {
            *position += 1;
        }
        let seconds = offset(&input[start..*position]);
        (
            ParsedZone::Offset(seconds.unwrap_or_default() * if sign == b'-' { -1 } else { 1 }),
            seconds.is_some(),
        )
    } else {
        let start = *position;
        while input
            .get(*position)
            .is_some_and(|b| b.is_ascii_alphanumeric() || b"/_-+".contains(b))
        {
            *position += 1;
        }
        let word = &input[start..*position];
        // The word is ASCII (letters, digits and `/_-+`), so it is its own text.
        let name = || String::from_utf8_lossy(word).into_owned();
        let abbreviation = abbreviation(word);
        if (abbreviation.is_none() || word == b"UTC") && Zone::exists(word) {
            (
                ParsedZone::Identifier {
                    name: name(),
                    abbreviation: abbreviation.map(|_| "UTC".into()),
                },
                true,
            )
        } else if let Some((seconds, daylight)) = abbreviation {
            (
                ParsedZone::Abbreviation {
                    seconds: seconds - i64::from(daylight) * 3600,
                    daylight,
                    name: word
                        .to_ascii_uppercase()
                        .into_iter()
                        .map(char::from)
                        .collect(),
                },
                true,
            )
        } else {
            (ParsedZone::Invalid, false)
        }
    };
    while parentheses > 0 && input.get(*position) == Some(&b')') {
        parentheses -= 1;
        *position += 1;
    }
    result
}

/// timelib's abbreviations, each name lowercased and packed big-endian
/// into a `u32` (none is longer than four bytes), sorted for a binary
/// search: `(name, seconds east of UTC, daylight)`.
type AbbreviationTable = Box<[(u32, i64, bool)]>;

fn abbreviation(word: &[u8]) -> Option<(i64, bool)> {
    static TABLE: OnceLock<AbbreviationTable> = OnceLock::new();
    let key = abbreviation_key(word)?;
    let table = TABLE.get_or_init(|| {
        let mut table: Vec<_> = include_str!("../../data/abbreviations.tsv")
            .lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let key = abbreviation_key(fields.next()?.as_bytes())?;
                let daylight = fields.next()? == "1";
                Some((key, fields.next()?.parse().ok()?, daylight))
            })
            .collect();
        // Stable, so that a name listed twice keeps its first line, as a
        // scan from the top would.
        table.sort_by_key(|(key, ..)| *key);
        table.dedup_by_key(|(key, ..)| *key);
        table.into_boxed_slice()
    });
    let index = table.binary_search_by_key(&key, |(key, ..)| *key).ok()?;
    let (_, seconds, daylight) = table[index];
    Some((seconds, daylight))
}

/// `word` lowercased into a `u32`, or `None` when it is too long (or too
/// short) to be an abbreviation.
fn abbreviation_key(word: &[u8]) -> Option<u32> {
    if word.is_empty() || word.len() > 4 {
        return None;
    }
    let mut key = [0; 4];
    for (slot, byte) in key.iter_mut().zip(word) {
        *slot = byte.to_ascii_lowercase();
    }
    Some(u32::from_be_bytes(key))
}

fn number(bytes: &[u8]) -> i64 {
    bytes
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .fold(0, |value, byte| value * 10 + i64::from(byte - b'0'))
}

fn offset(bytes: &[u8]) -> Option<i64> {
    Some(match bytes.len() {
        1 | 2 => number(bytes) * 3600,
        3 | 4 if bytes.get(1) == Some(&b':') => number(bytes) * 3600 + number(&bytes[2..]) * 60,
        3 | 4 if bytes.get(2) == Some(&b':') => number(bytes) * 3600 + number(&bytes[3..]) * 60,
        3 | 4 => number(bytes) / 100 * 3600 + number(bytes) % 100 * 60,
        5 if bytes[2] == b':' => number(bytes) * 3600 + number(&bytes[3..]) * 60,
        6 => number(bytes) / 10000 * 3600 + number(bytes) / 100 % 100 * 60 + number(bytes) % 100,
        8 if bytes[2] == b':' && bytes[5] == b':' => {
            number(bytes) * 3600 + number(&bytes[3..]) * 60 + number(&bytes[6..])
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{abbreviation, parse};
    use crate::parse_format::result::ParsedZone;
    use crate::zone::Zone;
    use std::borrow::Cow;

    #[test]
    fn abbreviations_are_found_in_any_case_and_only_whole() {
        assert_eq!(abbreviation(b"utc"), Some((0, false)));
        assert_eq!(abbreviation(b"EDT"), Some((-14400, true)));
        assert_eq!(abbreviation(b"CeSt"), abbreviation(b"cest"));
        assert_eq!(abbreviation(b"z"), Some((0, false)));
        assert_eq!(abbreviation(b""), None);
        assert_eq!(abbreviation(b"utcx"), None);
        assert_eq!(abbreviation(b"Europe/Brussels"), None);
    }

    #[test]
    fn utc_is_an_identifier_with_its_abbreviation() {
        let (zone, found) = parse(b"UTC", &mut 0);
        assert!(found);
        assert!(matches!(
            zone,
            ParsedZone::Identifier { name, abbreviation: Some(abbreviation) }
                if name == "UTC" && abbreviation == "UTC"
        ));
    }

    #[test]
    fn a_zone_keeps_the_spelling_it_was_given() {
        let canonical = Zone::named(b"Europe/Brussels").expect("zone");
        assert!(matches!(canonical.name, Cow::Borrowed("Europe/Brussels")));
        let lowercase = Zone::named(b"europe/brussels").expect("zone");
        assert_eq!(lowercase.name, "europe/brussels");
        assert_eq!(
            canonical.offset(1_700_000_000).seconds,
            lowercase.offset(1_700_000_000).seconds
        );
        assert!(Zone::exists(b"utc") && !Zone::exists(b"Nope/Zone"));
    }
}
