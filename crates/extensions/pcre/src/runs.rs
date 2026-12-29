//! One nonempty byte atom, optionally repeated greedily, has no captures
//! or later atoms to backtrack into. Its spans suffice for splitting and
//! replacement, including references to the entire match.

use crate::pattern::Pattern;
use crate::settings::Settings;

/// Only allocate a scanner after PCRE2 has accepted the original pattern.
pub(crate) enum Runs {
    Class(ByteSet),
    Digit { negated: bool },
    Pair(u8, u8),
    Literal { byte: u8, minimum: u16 },
}

/// One bit per possible subject byte.
pub(crate) struct ByteSet([u64; 4]);

/// Only explicit byte escapes. In particular \v is a character class.
fn escaped(byte: u8) -> Option<u8> {
    match byte {
        b'n' => Some(b'\n'),
        b'r' => Some(b'\r'),
        b't' => Some(b'\t'),
        b'f' => Some(12),
        _ => None,
    }
}

/// One literal followed by + or {n,}. A zero minimum can match empty
/// and needs the ordinary scanner's retry rules.
fn literal(body: &[u8]) -> Option<Runs> {
    let (byte, repeat) = match body {
        [b'\\', byte, tail @ ..] if byte.is_ascii_punctuation() => (*byte, tail),
        [b'\\', byte, tail @ ..] => (escaped(*byte)?, tail),
        [byte, tail @ ..] if byte.is_ascii() && !br"\.^$|?*+()[]{}".contains(byte) => (*byte, tail),
        _ => return None,
    };
    let minimum = match repeat {
        b"+" => 1,
        [b'{', digits @ .., b',', b'}'] if digits.iter().all(u8::is_ascii_digit) => {
            let count = str::from_utf8(digits).ok()?.parse::<u16>().ok()?;
            if count == 0 {
                return None;
            }
            count
        }
        _ => return None,
    };
    Some(Runs::Literal { byte, minimum })
}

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
        if let Some(run) = literal(pattern.body) {
            return Some(Box::new(run));
        }
        if let [b'\\', kind @ (b'd' | b'D')] = pattern.body {
            return Some(Box::new(Self::Digit {
                negated: *kind == b'D',
            }));
        }
        let atom = pattern.body.strip_suffix(b"+")?;
        let mut set = ByteSet([0; 4]);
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
                // Decline nested/POSIX classes, ambiguous dashes and multiple atoms.
                if !members.is_ascii() || members.iter().any(|b| matches!(b, b'[' | b']')) {
                    return None;
                }
                let mut bytes = members.iter().copied().peekable();
                while let Some(first) = bytes.next() {
                    if first == b'\\' {
                        match bytes.next()? {
                            b's' => {
                                for byte in [9, 10, 11, 12, 13, b' '] {
                                    set.insert(byte);
                                }
                            }
                            byte => set.insert(escaped(byte)?),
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
        // Keep vectorized search for sparse one- and two-byte classes.
        let mut bytes = (0..=u8::MAX).filter(|&b| set.contains(b));
        let run = match (bytes.next(), bytes.next(), bytes.next()) {
            (Some(byte), None, _) => Self::Literal { byte, minimum: 1 },
            (Some(a), Some(b), None) => Self::Pair(a, b),
            _ => Self::Class(set),
        };
        Some(Box::new(run))
    }

    /// Choose the scanner once per subject. Stop as soon as the caller
    /// reaches its limit, which counts different things in split and replace.
    #[inline]
    pub(crate) fn scan(&self, subject: &[u8], mut emit: impl FnMut((usize, usize)) -> bool) {
        let mut offset = 0;
        match *self {
            Self::Class(ref members) => loop {
                let start = offset + span(&subject[offset..], |b| !members.contains(b));
                if start == subject.len() {
                    break;
                }
                offset = start + 1 + span(&subject[start + 1..], |b| members.contains(b));
                if !emit((start, offset)) {
                    break;
                }
            },
            Self::Digit { negated } => loop {
                let start = offset + span(&subject[offset..], |b| b.is_ascii_digit() == negated);
                if start == subject.len() {
                    break;
                }
                offset = start + 1;
                if !emit((start, offset)) {
                    break;
                }
            },
            Self::Literal { byte, minimum } => {
                while let Some(skip) = memchr::memchr(byte, &subject[offset..]) {
                    let start = offset + skip;
                    offset = start + 1;
                    while subject.get(offset) == Some(&byte) {
                        offset += 1;
                    }
                    // No suffix of a short run can satisfy the minimum either.
                    if offset - start >= usize::from(minimum) && !emit((start, offset)) {
                        break;
                    }
                }
            }
            Self::Pair(a, b) => {
                while let Some(skip) = memchr::memchr2(a, b, &subject[offset..]) {
                    let start = offset + skip;
                    offset = start + 1;
                    while subject.get(offset).is_some_and(|&c| c == a || c == b) {
                        offset += 1;
                    }
                    if !emit((start, offset)) {
                        break;
                    }
                }
            }
        }
    }
}

impl ByteSet {
    fn insert(&mut self, byte: u8) {
        self.0[usize::from(byte >> 6)] |= 1 << (byte & 63);
    }

    fn contains(&self, byte: u8) -> bool {
        self.0[usize::from(byte >> 6)] & (1 << (byte & 63)) != 0
    }
}

/// Scan four bytes per loop branch, then the short tail.
#[inline(always)]
fn span(mut rest: &[u8], accept: impl Fn(u8) -> bool) -> usize {
    let mut offset = 0;
    while let [a, b, c, d, tail @ ..] = rest {
        if !accept(*a) {
            return offset;
        }
        if !accept(*b) {
            return offset + 1;
        }
        if !accept(*c) {
            return offset + 2;
        }
        if !accept(*d) {
            return offset + 3;
        }
        offset += 4;
        rest = tail;
    }
    offset + rest.iter().take_while(|&&b| accept(b)).count()
}

#[cfg(test)]
mod tests {
    use crate::{compile::compile, settings::Settings};

    #[test]
    fn byte_spans_agree_with_the_compiled_matcher() {
        let subject: Vec<_> = (0..=u8::MAX).flat_map(|b| [b; 4]).collect();
        for pattern in [
            r"/\D/",
            r"/[\t\r\n ]+/",
            r"/[^\f\s]+/",
            r"/[ \t]+/",
            r"/[\t]+/",
            r"/\n+/",
            r"/\\+/",
            r"/\++/",
            r"#/+#",
            r"/,{2,}/",
            r"/x{4,}/",
            r"/x{5,}/",
        ] {
            let code = compile(pattern.as_bytes(), Settings::default()).unwrap();
            let mut spans = Vec::new();
            assert!(code.scan_runs(&subject, |span| {
                spans.push(span);
                true
            }));
            let expected = code.matcher.regex.find_iter(&subject).map(|result| {
                let found = result.unwrap();
                (found.start(), found.end())
            });
            assert!(spans.into_iter().eq(expected), "{pattern}");
        }
    }

    #[test]
    fn leave_nondefault_limits_and_non_ascii_utf_to_pcre() {
        for settings in [
            Settings {
                jit: false,
                ..Settings::default()
            },
            Settings {
                recursion: 1,
                ..Settings::default()
            },
            Settings {
                backtrack: 0,
                ..Settings::default()
            },
        ] {
            for pattern in [r"/\D/", r"/ +/", r"/x{2,}/", r"/[\n\r]+/"] {
                let code = compile(pattern.as_bytes(), settings).unwrap();
                assert!(!code.scan_runs(b"xx", |_| true), "{pattern}");
            }
        }
        let code = compile(b"/ +/u", Settings::default()).unwrap();
        assert!(code.scan_runs(b"a   b", |_| true));
        assert!(!code.scan_runs("a é".as_bytes(), |_| true));
        assert!(!code.scan_runs(b"a \xff", |_| true));
    }
}
