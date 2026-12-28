//! A single greedy byte class followed by `+` cannot match empty, capture
//! groups or backtrack into another atom. Its match spans suffice for
//! splitting and replacement, including references to the entire match.

use crate::pattern::Pattern;
use crate::settings::Settings;

/// One bit per possible subject byte. Only allocate the table for patterns
/// that can use it, after PCRE2 has accepted the original pattern.
pub(crate) struct Runs([u64; 4]);

impl Runs {
    pub(crate) fn compile(pattern: &Pattern<'_>, settings: Settings) -> Option<Box<Self>> {
        let options = &pattern.options;
        // Leave non-default resource limits, anchoring and any
        // changes to the meaning of the class or quantifier to PCRE2.
        if settings != Settings::default()
            || options.anchored
            || options.extended
            || options.insensitive
            || !options.inline.is_empty()
        {
            return None;
        }
        let atom = pattern.body.strip_suffix(b"+")?;
        let mut set = Self([0; 4]);
        let negate = match atom {
            [b'\\', kind @ (b'd' | b'D' | b's' | b'S' | b'w' | b'W')] => {
                for byte in 0..=127u8 {
                    let include = match kind.to_ascii_lowercase() {
                        b'd' => byte.is_ascii_digit(),
                        b's' => matches!(byte, 9..=13 | b' '),
                        _ => byte.is_ascii_alphanumeric() || byte == b'_',
                    };
                    if include {
                        set.insert(byte);
                    }
                }
                kind.is_ascii_uppercase()
            }
            [b'[', body @ .., b']'] => {
                let members = body.strip_prefix(b"^").unwrap_or(body);
                // Plain ASCII members, ranges and \s. Decline nested/POSIX
                // classes, ambiguous dashes and multiple atoms.
                if !members.is_ascii() || members.iter().any(|b| matches!(b, b'[' | b']')) {
                    return None;
                }
                let mut bytes = members.iter().copied().peekable();
                while let Some(first) = bytes.next() {
                    if first == b'\\' {
                        if bytes.next()? != b's' {
                            return None;
                        }
                        for byte in [9, 10, 11, 12, 13, b' '] {
                            set.insert(byte);
                        }
                        continue;
                    }
                    let last = if bytes.next_if_eq(&b'-').is_some() {
                        bytes.next()?
                    } else {
                        first
                    };
                    if first == b'-' || matches!(last, b'-' | b'\\') {
                        return None;
                    }
                    for byte in first..=last {
                        set.insert(byte);
                    }
                }
                body.starts_with(b"^")
            }
            _ => return None,
        };
        if negate {
            set.0 = set.0.map(|word| !word);
        }
        Some(Box::new(set))
    }

    fn insert(&mut self, byte: u8) {
        self.0[usize::from(byte >> 6)] |= 1 << (byte & 63);
    }

    fn contains(&self, byte: u8) -> bool {
        self.0[usize::from(byte >> 6)] & (1 << (byte & 63)) != 0
    }

    /// Scan four bytes per loop branch, then the short tail.
    #[inline(always)]
    fn span(&self, mut rest: &[u8], member: bool) -> usize {
        let mut offset = 0;
        while let [a, b, c, d, tail @ ..] = rest {
            if self.contains(*a) != member {
                return offset;
            }
            if self.contains(*b) != member {
                return offset + 1;
            }
            if self.contains(*c) != member {
                return offset + 2;
            }
            if self.contains(*d) != member {
                return offset + 3;
            }
            offset += 4;
            rest = tail;
        }
        offset
            + rest
                .iter()
                .take_while(|&&b| self.contains(b) == member)
                .count()
    }

    #[inline]
    pub(crate) fn spans<'a>(
        &'a self,
        subject: &'a [u8],
    ) -> impl Iterator<Item = (usize, usize)> + 'a {
        let mut offset = 0;
        std::iter::from_fn(move || {
            let start = offset + self.span(&subject[offset..], false);
            if start == subject.len() {
                return None;
            }
            // The first byte is already known to belong to the class.
            offset = start + 1 + self.span(&subject[start + 1..], true);
            Some((start, offset))
        })
    }
}
