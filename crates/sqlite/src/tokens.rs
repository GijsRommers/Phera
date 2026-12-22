//! Splits SQL as SQLite does, for the little that has to be known about it
//! before SQLite reads it: `ATTACH 'a;b' AS o; SELECT 1` has one semicolon.

use std::borrow::Cow;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    /// A keyword or a name without quotes.
    Word,
    /// `"name"`, `[name]` or `` `name` ``.
    Quoted,
    Parameter,
    Open,
    Close,
    Semicolon,
    Other,
}

/// A token's place in the text.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn is_word(self, sql: &str, word: &str) -> bool {
        self.kind == Kind::Word && sql[self.start..self.end].eq_ignore_ascii_case(word)
    }

    /// A word that is a value and never a name.
    pub fn is_value(self, sql: &str) -> bool {
        ["NULL", "CURRENT_DATE", "CURRENT_TIME", "CURRENT_TIMESTAMP"]
            .iter()
            .any(|word| self.is_word(sql, word))
    }

    /// The name that an identifier stands for.
    pub fn identifier(self, sql: &str) -> Option<Cow<'_, str>> {
        let text = &sql[self.start..self.end];
        match self.kind {
            Kind::Word => Some(Cow::Borrowed(text)),
            Kind::Quoted => {
                let inside = text.get(1..text.len() - 1)?;
                Some(match text.as_bytes()[0] {
                    b'[' => Cow::Borrowed(inside),
                    b'`' => Cow::Owned(inside.replace("``", "`")),
                    _ => Cow::Owned(inside.replace("\"\"", "\"")),
                })
            }
            _ => None,
        }
    }
}

/// The tokens of `sql` without spaces and comments. Every place is at a
/// character's boundary, as only ASCII characters separate tokens.
pub(crate) fn tokens(sql: &str) -> impl Iterator<Item = Token> {
    let bytes = sql.as_bytes();
    let mut position = 0;
    std::iter::from_fn(move || {
        loop {
            let start = position;
            let (kind, end) = scan(bytes, start)?;
            position = end;
            if let Some(kind) = kind {
                return Some(Token { kind, start, end });
            }
        }
    })
}

/// Where the first statement of `sql` ends, with its semicolon. The body of a
/// trigger has semicolons too: `CREATE TRIGGER ...; END;` ends at the last.
pub(crate) fn first_statement_end(sql: &str) -> usize {
    let mut created = false;
    let mut trigger = false;
    // The last two tokens, to recognise `; END` before a semicolon.
    let mut after_semicolon = false;
    let mut body_ended = false;
    for token in tokens(sql).skip_while(|token| token.kind == Kind::Semicolon) {
        let semicolon = token.kind == Kind::Semicolon;
        if semicolon && (!trigger || body_ended) {
            return token.end;
        }
        trigger |= created && token.is_word(sql, "TRIGGER");
        created = token.is_word(sql, "CREATE")
            || created && (token.is_word(sql, "TEMP") || token.is_word(sql, "TEMPORARY"));
        body_ended = after_semicolon && token.is_word(sql, "END");
        after_semicolon = semicolon;
    }
    sql.len()
}

/// The kind of the token at `start`, or `None` for a space or a comment, and
/// where it ends.
fn scan(bytes: &[u8], start: usize) -> Option<(Option<Kind>, usize)> {
    let end_of = |from: usize, part: fn(u8) -> bool| {
        bytes[from..]
            .iter()
            .position(|byte| !part(*byte))
            .map_or(bytes.len(), |length| from + length)
    };
    let next = bytes.get(start + 1).copied();
    Some(match *bytes.get(start)? {
        byte if byte.is_ascii_whitespace() => (None, start + 1),
        // SQLite skips a byte order mark.
        0xEF if bytes[start..].starts_with(b"\xEF\xBB\xBF") => (None, start + 3),
        b'-' if next == Some(b'-') => (None, end_of(start, |byte| byte != b'\n')),
        b'/' if next == Some(b'*') => (
            None,
            bytes[start + 2..]
                .windows(2)
                .position(|pair| pair == b"*/")
                .map_or(bytes.len(), |length| start + 2 + length + 2),
        ),
        b'\'' => (Some(Kind::Other), end_of_quote(bytes, start, b'\'')),
        quote @ (b'"' | b'`') => (Some(Kind::Quoted), end_of_quote(bytes, start, quote)),
        b'[' => (
            Some(Kind::Quoted),
            (end_of(start, |byte| byte != b']') + 1).min(bytes.len()),
        ),
        b'?' | b':' | b'@' | b'$' | b'#' => (Some(Kind::Parameter), end_of(start + 1, in_word)),
        b'(' => (Some(Kind::Open), start + 1),
        b')' => (Some(Kind::Close), start + 1),
        b';' => (Some(Kind::Semicolon), start + 1),
        byte if byte.is_ascii_digit() => (Some(Kind::Other), end_of(start, in_word)),
        byte if in_word(byte) => (Some(Kind::Word), end_of(start, in_word)),
        _ => (Some(Kind::Other), start + 1),
    })
}

fn in_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' || byte >= 0x80
}

/// The end of the text in quotes at `start`, in which a doubled quote is one.
fn end_of_quote(bytes: &[u8], start: usize, quote: u8) -> usize {
    let mut position = start + 1;
    while let Some(byte) = bytes.get(position) {
        position += 1;
        if *byte == quote {
            if bytes.get(position) != Some(&quote) {
                return position;
            }
            position += 1;
        }
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_statement_ends_at_its_own_semicolon() {
        for (first, rest) in [
            ("SELECT 1", ""),
            ("SELECT 1;", " SELECT 2"),
            ("; ;SELECT ';', \"a;b\" /* ; */;", "SELECT 2;"),
            ("-- a;b\nSELECT 1;", "\n"),
            ("SELECT CASE 1 WHEN 1 THEN 2 END;", " SELECT 3"),
            ("CREATE TABLE \"trigger\"(a);", " SELECT 1; END;"),
            (
                "create temp trigger g AFTER INSERT ON t BEGIN SELECT CASE 1 WHEN 1 THEN 2 END; SELECT 2; END;",
                " SELECT 3",
            ),
            (
                "EXPLAIN QUERY PLAN CREATE TRIGGER g DELETE ON t BEGIN SELECT 1; END;",
                " SELECT 3; END;",
            ),
        ] {
            assert_eq!(
                first_statement_end(&format!("{first}{rest}")),
                first.len(),
                "{first}"
            );
        }
    }

    #[test]
    fn tokens_end_where_sqlite_ends_them() {
        let split = |sql: &'static str| -> Vec<&str> {
            tokens(sql)
                .map(|token| &sql[token.start..token.end])
                .collect()
        };
        assert_eq!(
            split("\u{feff}SELECT 'a;''b' /* ; */,\"c;\"\"d\"-- ;\n;[e;f] `g`` ;`"),
            [
                "SELECT",
                "'a;''b'",
                ",",
                "\"c;\"\"d\"",
                ";",
                "[e;f]",
                "`g`` ;`"
            ]
        );
        assert_eq!(
            split("é=:naïve(?1)x'00' 'open"),
            ["é", "=", ":naïve", "(", "?1", ")", "x", "'00'", "'open"]
        );
        assert_eq!(split("a /* open"), ["a"]);
        assert_eq!(split("a /*/ b"), ["a"]);
        assert_eq!(split("[open"), ["[open"]);
    }
}
