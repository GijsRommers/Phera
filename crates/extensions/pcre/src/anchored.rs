//! Start-anchored literal patterns. PCRE2 validates them first, as for any
//! pattern. With no empty alternative, each successful match begins at zero
//! and the optional enclosing capture has exactly the same span.

use crate::pattern::Options;
use crate::settings::Settings;
use std::ops::Range;

enum End {
    Prefix,
    Strict,
    BeforeNewline,
}

pub(crate) struct Anchored {
    words: Words,
    end: End,
}

// Byte offsets into the source already owned by the regex, including
// the PCRE2 settings prefix. Longer sources use the ordinary matcher.
enum Words {
    One(Range<u16>),
    Many(Box<Alternatives>),
}

struct Alternatives {
    // Words beginning with ASCII byte b occupy offsets[b]..offsets[b+1].
    // There are fewer than 2^16 words since none are empty and the end
    // of every word must fit in a u16.
    offsets: [u16; 129],
    spans: Box<[Range<u16>]>,
}

impl Anchored {
    pub(crate) fn compile(
        source: &[u8],
        prefix: usize,
        options: &Options,
        settings: Settings,
    ) -> Option<Self> {
        if settings != Settings::default()
            || options.utf
            || options.multiline
            || options.insensitive
            || options.extended
            || options.anchored
            || !options.inline.is_empty()
        {
            return None;
        }
        let body = &source[prefix..];
        let rest = body
            .strip_prefix(b"^")
            .or_else(|| body.strip_prefix(br"\A"))?;
        let mut at = source.len() - rest.len();
        let (rest, end) = if let Some(text) = rest.strip_suffix(b"$") {
            (text, End::BeforeNewline)
        } else if let Some(text) = rest.strip_suffix(br"\z") {
            (text, End::Strict)
        } else {
            (rest, End::Prefix)
        };
        // Without an enclosing group the anchor can apply to just the
        // first branch. Never treat ^left|right as ^(?:left|right).
        let words = if let Some(group) = rest.strip_prefix(b"(") {
            let group = group.strip_suffix(b")")?;
            if let Some(inner) = group.strip_prefix(b"?:") {
                at += 3;
                inner
            } else {
                at += 1;
                group
            }
        } else if rest.contains(&b'|') {
            return None;
        } else {
            rest
        };
        let mut spans = smallvec::SmallVec::<[Range<u16>; 1]>::new();
        for word in words.split(|&byte| byte == b'|') {
            if word.is_empty()
                || word
                    .iter()
                    .any(|byte| !matches!(byte, b' '..=b'~') || br"\.^$*+?()[]{}".contains(byte))
            {
                return None;
            }
            let end = at + word.len();
            spans.push(u16::try_from(at).ok()?..u16::try_from(end).ok()?);
            at = end + 1;
        }
        let words = if spans.len() == 1 {
            Words::One(spans.remove(0))
        } else {
            // Count words per first byte, then turn the cumulative ends
            // into starts as we fill each bucket backwards. This preserves
            // the pattern's order for overlapping prefixes.
            let first = |span: &Range<u16>| usize::from(source[usize::from(span.start)]);
            let mut offsets = [0u16; 129];
            for span in &spans {
                offsets[first(span)] += 1;
            }
            for i in 1..offsets.len() {
                offsets[i] += offsets[i - 1];
            }
            let mut ordered = vec![0..0; spans.len()];
            for span in spans.into_iter().rev() {
                let slot = &mut offsets[first(&span)];
                *slot -= 1;
                ordered[usize::from(*slot)] = span;
            }
            Words::Many(Box::new(Alternatives {
                offsets,
                spans: ordered.into_boxed_slice(),
            }))
        };
        Some(Self { words, end })
    }

    pub(crate) fn match_len(&self, source: &[u8], subject: &[u8]) -> Option<usize> {
        // No word contains a newline. A final LF can therefore only be
        // outside the match when the pattern ends in a plain dollar.
        let target = match self.end {
            End::BeforeNewline => subject.strip_suffix(b"\n").unwrap_or(subject),
            _ => subject,
        };
        let spans = match &self.words {
            Words::One(span) => std::slice::from_ref(span),
            Words::Many(branches) => {
                let first = usize::from(*target.first()?);
                let &[start, end] = branches.offsets.get(first..)?.first_chunk::<2>()?;
                &branches.spans[usize::from(start)..usize::from(end)]
            }
        };
        for span in spans {
            let len = usize::from(span.end - span.start);
            if !matches!(self.end, End::Prefix) && len != target.len() {
                continue;
            }
            let word = &source[usize::from(span.start)..usize::from(span.end)];
            if target.starts_with(word) {
                return Some(len);
            }
        }
        None
    }
}
