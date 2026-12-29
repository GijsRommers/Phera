//! The lexer proper.
//!
//! PHP can't be lexed with a single set of rules: what `$a` or `}` means
//! depends on whether we're in code, inside a `"..."` string, in a heredoc, or
//! just after `$a[` inside one of those. Like PHP's own scanner, the lexer
//! keeps a stack of [`Mode`]s and dispatches on the top one. Inline HTML and
//! PHP code replace the top of the stack; `{$` inside a string pushes a new
//! PHP mode that the matching `}` pops again.
//!
//! The token stream for strings matches `token_get_all()` exactly, so that
//! the comparison harness in `crates/phpt` can check every file in php-src.

mod diagnostics;
mod nesting;
mod tokenizer;

pub use diagnostics::{ScanMode, ScanReport};
pub use nesting::ScannerError;

use phera_source::Span;

use crate::{LexError, LexErrorKind, Token, TokenKind};

/// Match only the leading bytes. Longer operators must precede their prefixes.
fn operator(source: &[u8]) -> Option<(TokenKind, usize)> {
    use TokenKind::*;

    Some(match source {
        [b'<', b'=', b'>', ..] => (Spaceship, 3),
        [b'*', b'*', b'=', ..] => (PowerAssign, 3),
        [b'.', b'.', b'.', ..] => (Ellipsis, 3),
        [b'<', b'<', b'=', ..] => (ShiftLeftAssign, 3),
        [b'>', b'>', b'=', ..] => (ShiftRightAssign, 3),
        [b'=', b'=', b'=', ..] => (Identical, 3),
        [b'!', b'=', b'=', ..] => (NotIdentical, 3),
        [b'?', b'?', b'=', ..] => (NullCoalesceAssign, 3),
        [b'?', b'-', b'>', ..] => (NullsafeArrow, 3),
        [b'+', b'+', ..] => (Increment, 2),
        [b'-', b'-', ..] => (Decrement, 2),
        [b'-', b'>', ..] => (Arrow, 2),
        [b'=', b'>', ..] => (FatArrow, 2),
        [b':', b':', ..] => (DoubleColon, 2),
        [b'?', b'?', ..] => (NullCoalesce, 2),
        [b'=', b'=', ..] => (Equal, 2),
        [b'!', b'=', ..] => (NotEqual, 2),
        [b'<', b'>', ..] => (NotEqual, 2),
        [b'<', b'=', ..] => (LessEqual, 2),
        [b'>', b'=', ..] => (GreaterEqual, 2),
        [b'&', b'&', ..] => (LogicalAnd, 2),
        [b'|', b'|', ..] => (LogicalOr, 2),
        [b'<', b'<', ..] => (ShiftLeft, 2),
        [b'>', b'>', ..] => (ShiftRight, 2),
        [b'*', b'*', ..] => (Power, 2),
        [b'+', b'=', ..] => (PlusAssign, 2),
        [b'-', b'=', ..] => (MinusAssign, 2),
        [b'*', b'=', ..] => (StarAssign, 2),
        [b'/', b'=', ..] => (SlashAssign, 2),
        [b'.', b'=', ..] => (DotAssign, 2),
        [b'%', b'=', ..] => (PercentAssign, 2),
        [b'&', b'=', ..] => (AmpersandAssign, 2),
        [b'|', b'=', ..] => (PipeAssign, 2),
        [b'^', b'=', ..] => (CaretAssign, 2),
        [b'|', b'>', ..] => (PipeForward, 2),
        [b'#', b'[', ..] => (AttributeStart, 2),
        [b'+', ..] => (Plus, 1),
        [b'-', ..] => (Minus, 1),
        [b'*', ..] => (Star, 1),
        [b'/', ..] => (Slash, 1),
        [b'%', ..] => (Percent, 1),
        [b'.', ..] => (Dot, 1),
        [b'=', ..] => (Assign, 1),
        [b'!', ..] => (Not, 1),
        [b'<', ..] => (Less, 1),
        [b'>', ..] => (Greater, 1),
        [b'&', ..] => (Ampersand, 1),
        [b'|', ..] => (Pipe, 1),
        [b'^', ..] => (Caret, 1),
        [b'~', ..] => (Tilde, 1),
        [b'?', ..] => (Question, 1),
        [b'@', ..] => (At, 1),
        [b'$', ..] => (Dollar, 1),
        [b'\\', ..] => (Backslash, 1),
        [b':', ..] => (Colon, 1),
        [b';', ..] => (Semicolon, 1),
        [b',', ..] => (Comma, 1),
        [b'(', ..] => (LeftParen, 1),
        [b')', ..] => (RightParen, 1),
        [b'{', ..] => (LeftBrace, 1),
        [b'}', ..] => (RightBrace, 1),
        [b'[', ..] => (LeftBracket, 1),
        [b']', ..] => (RightBracket, 1),
        _ => return None,
    })
}

/// What the lexer is currently inside of; see the module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Text outside `<?php ... ?>`.
    Html,
    /// PHP code.
    Php,
    /// Inside an interpolated `"..."` string.
    DoubleQuotes,
    Backquotes,
    Varname,
    /// Inside a heredoc body; `label` is where its label sits in the source.
    Heredoc {
        label: Span,
    },
    /// Inside a nowdoc body: like a heredoc, but nothing is interpolated.
    Nowdoc {
        label: Span,
    },
    /// Just after `$name[` inside a string: lexing the offset up to `]`.
    VarOffset,
    /// Just after `$name` followed by `->name` inside a string.
    Property,
    /// After `__halt_compiler();`: the rest of the file is raw data.
    Halted,
}

pub struct Lexer<'src> {
    source: &'src [u8],
    position: usize,
    mode: Mode,
    /// Suspended modes only. Flat PHP files need no stack allocation.
    suspended: Vec<Mode>,
    /// After `__halt_compiler`, how many more tokens (`(`, `)`, `;`) to lex
    /// before the rest of the file becomes raw data.
    halt_countdown: Option<u8>,
    /// The kind of the previous token in PHP code, to tell `__halt_compiler`
    /// apart from `$obj->__halt_compiler`.
    previous: TokenKind,
    tokenizer: bool,
    doc_comments: Option<Vec<(usize, Span)>>,
    short_open_tags: bool,
    diagnostics: Option<diagnostics::ScannerDiagnostics>,
}

impl<'src> Lexer<'src> {
    /// Creates a lexer for a PHP file, which starts as inline HTML until the
    /// first `<?php` or `<?=` tag.
    pub fn new(source: &'src str) -> Self {
        Self::new_bytes(source.as_bytes())
    }

    /// Lexes a PHP file without requiring an encoding for its source bytes.
    pub fn new_bytes(source: &'src [u8]) -> Self {
        Self {
            source,
            position: 0,
            mode: Mode::Html,
            suspended: Vec::new(),
            halt_countdown: None,
            previous: TokenKind::Eof,
            tokenizer: false,
            doc_comments: None,
            short_open_tags: false,
            diagnostics: None,
        }
    }

    /// Start scanning after the CLI shebang while keeping offsets in the original file.
    pub fn after_shebang(mut self) -> Self {
        if self.source.starts_with(b"#!") {
            self.position = self
                .source
                .iter()
                .position(|&byte| byte == b'\n')
                .map_or(self.source.len(), |newline| newline + 1);
        }
        self
    }

    /// Creates a lexer for PHP code without an opening tag, such as the code
    /// passed to `eval()`.
    pub fn new_php(source: &'src str) -> Self {
        Self {
            mode: Mode::Php,
            ..Self::new(source)
        }
    }

    /// Collect doc comment spans keyed by the following token's source offset.
    pub fn with_doc_comments(mut self) -> Self {
        self.doc_comments = Some(Vec::new());
        self
    }

    pub fn take_doc_comments(&mut self) -> Vec<(usize, Span)> {
        self.doc_comments
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Collect PHP scanner warnings and deprecations with source offsets.
    pub fn with_diagnostics(mut self, scan: ScanMode) -> Self {
        self.diagnostics = Some(diagnostics::ScannerDiagnostics::new(scan));
        self
    }

    pub fn into_diagnostics(self) -> ScanReport {
        let source = self.source;
        self.diagnostics
            .map_or_else(ScanReport::default, |diagnostics| {
                diagnostics.finish(source)
            })
    }

    pub fn next_token(&mut self) -> Result<Token, LexError> {
        let mode = self.mode;
        let token = match mode {
            Mode::Html => Ok(self.lex_html()),
            Mode::Php => self.lex_php_counting_halt(),
            Mode::DoubleQuotes => self.lex_encapsed('"', TokenKind::DoubleQuote),
            Mode::Backquotes => self.lex_encapsed('`', TokenKind::Backquote),
            Mode::Varname => self.lex_varname(),
            Mode::Heredoc { label } => self.lex_heredoc_body(label, true),
            Mode::Nowdoc { label } => self.lex_heredoc_body(label, false),
            Mode::VarOffset => self.lex_var_offset(),
            Mode::Property => Ok(self.lex_property()),
            Mode::Halted => Ok(self.lex_halted()),
        }?;
        if let Some(diagnostics) = &mut self.diagnostics {
            diagnostics.inspect(mode, &token, self.source);
        }
        if self.tokenizer {
            self.count_tokenizer_halt(&token);
        }
        Ok(token)
    }

    // --- Modes ---------------------------------------------------------------

    /// Replaces the current mode, like `BEGIN` in PHP's scanner.
    fn begin(&mut self, mode: Mode) {
        self.mode = mode;
    }

    fn push(&mut self, mode: Mode) {
        self.suspended.push(self.mode);
        self.mode = mode;
    }

    /// Pops a pushed mode, never the bottom one.
    fn pop(&mut self) {
        if let Some(mode) = self.suspended.pop() {
            self.mode = mode;
        }
    }

    // --- Inline HTML -----------------------------------------------------------

    fn lex_html(&mut self) -> Token {
        let start = self.position;

        if self.is_eof() {
            return self.token(TokenKind::Eof, start);
        }

        let Some((tag, kind, length)) = self.find_open_tag() else {
            self.position = self.source.len();
            return self.token(TokenKind::InlineHtml, start);
        };

        if tag > start {
            self.position = tag;
            return self.token(TokenKind::InlineHtml, start);
        }

        self.position += length;
        self.begin(Mode::Php);
        self.token(kind, start)
    }

    /// Finds the next `<?php` or `<?=` tag, returning its offset, kind and length.
    fn find_open_tag(&self) -> Option<(usize, TokenKind, usize)> {
        let bytes = self.source;
        let mut from = self.position;

        while let Some(index) = find_bytes(&self.source[from..], b"<?") {
            let tag = from + index;
            let after = &bytes[tag + 2..];

            if after.starts_with(b"=") {
                return Some((tag, TokenKind::OpenTagWithEcho, 3));
            }

            // `<?php` must be followed by whitespace or the end of the file.
            if after.len() >= 3
                && after[..3].eq_ignore_ascii_case(b"php")
                && after.get(3).is_none_or(|b| b" \t\r\n".contains(b))
            {
                let whitespace = if self.tokenizer {
                    match after.get(3..) {
                        Some([b'\r', b'\n', ..]) => 2,
                        Some([_, ..]) => 1,
                        _ => 0,
                    }
                } else {
                    0
                };
                return Some((tag, TokenKind::OpenTag, 5 + whitespace));
            }

            if self.short_open_tags {
                return Some((tag, TokenKind::OpenTag, 2));
            }
            from = tag + 2;
        }

        None
    }

    /// After `__halt_compiler();` the rest of the file is one chunk of data.
    fn lex_halted(&mut self) -> Token {
        let start = self.position;

        if self.is_eof() {
            return self.token(TokenKind::Eof, start);
        }

        self.position = self.source.len();
        self.token(TokenKind::InlineHtml, start)
    }

    // --- PHP code --------------------------------------------------------------

    /// Lexes PHP code, and after `__halt_compiler` stops once its `();` is done,
    /// like `token_get_all()` does.
    fn lex_php_counting_halt(&mut self) -> Result<Token, LexError> {
        let token = self.lex_php()?;
        if matches!(
            token.kind,
            TokenKind::Whitespace | TokenKind::Comment | TokenKind::DocComment
        ) {
            return Ok(token);
        }
        let member_name = matches!(self.previous, TokenKind::Arrow | TokenKind::NullsafeArrow);
        self.previous = token.kind;
        if self.tokenizer {
            return Ok(token);
        }

        if token.kind == TokenKind::HaltCompiler && !member_name {
            self.halt_countdown = Some(3);
        } else if let Some(remaining) = &mut self.halt_countdown
            && !matches!(token.kind, TokenKind::Eof | TokenKind::OpenTag)
        {
            *remaining -= 1;

            if *remaining == 0 {
                self.halt_countdown = None;
                self.begin(Mode::Halted);
            }
        }

        Ok(token)
    }

    fn lex_php(&mut self) -> Result<Token, LexError> {
        let property = matches!(self.previous, TokenKind::Arrow | TokenKind::NullsafeArrow);
        if self.tokenizer {
            let start = self.position;
            if let Some((kind, end, _)) = self.trivia_at(start, property) {
                self.position = end;
                return Ok(self.token(kind, start));
            }
        } else {
            let mut start = self.position;
            while let Some((kind, end, complete)) = self.trivia_at(start, property) {
                if !complete {
                    return Err(LexError {
                        kind: LexErrorKind::UnterminatedComment,
                        span: Span::new(start, end),
                    });
                }
                if kind == TokenKind::DocComment && self.doc_comments.is_some() {
                    start = self.capture_doc_comment(Span::new(start, end), property)?;
                    break;
                }
                start = end;
            }
            self.position = start;
        }

        let start = self.position;

        let Some(c) = self.peek() else {
            return self.eof_in_php(start);
        };
        // These delimiters never start a multi-byte operator or change mode.
        let delimiter = match c {
            ';' => TokenKind::Semicolon,
            ',' => TokenKind::Comma,
            ')' => TokenKind::RightParen,
            '[' => TokenKind::LeftBracket,
            ']' => TokenKind::RightBracket,
            _ => return self.lex_php_other(start, c, property),
        };
        self.position += 1;
        Ok(self.token(delimiter, start))
    }

    fn lex_php_other(&mut self, start: usize, c: char, property: bool) -> Result<Token, LexError> {
        let next = self.peek_next();

        let kind = if self.tokenizer && property && is_name_start(c) {
            self.eat_name();
            TokenKind::Identifier
        } else if self.starts_with("?>") {
            self.lex_close_tag()
        } else if c == '$' && next.is_some_and(is_name_start) {
            self.advance();
            self.eat_name();
            TokenKind::Variable
        } else if c.is_ascii_digit() || (c == '.' && next.is_some_and(|n| n.is_ascii_digit())) {
            self.lex_number()
        } else if c == '\\' && next.is_some_and(is_name_start) {
            self.advance();
            self.eat_qualified_name();
            TokenKind::FullyQualifiedName
        } else if matches!(c, 'b' | 'B') && matches!(next, Some('\'' | '"')) {
            // Binary string prefix, a leftover from PHP 6: `b"..."` is `"..."`.
            self.advance();
            self.lex_quoted_string(start)?
        } else if matches!(c, 'b' | 'B')
            && self.source[self.position + 1..].starts_with(b"<<<")
            && let Some(kind) = self.lex_heredoc_start(self.position + 1)
        {
            kind
        } else if is_name_start(c) {
            self.lex_name()
        } else if c == '\'' || c == '"' {
            self.lex_quoted_string(start)?
        } else if self.starts_with("<<<")
            && let Some(kind) = self.lex_heredoc_start(self.position)
        {
            kind
        } else if c == '('
            && let Some(kind) = self.lex_cast()?
        {
            kind
        } else if c == '{' {
            self.advance();
            self.push(Mode::Php);
            TokenKind::LeftBrace
        } else if c == '}' {
            self.advance();
            self.pop();
            TokenKind::RightBrace
        } else if c == '`' {
            self.advance();
            self.begin(Mode::Backquotes);
            TokenKind::Backquote
        } else if let Some((kind, length)) = operator(&self.source[start..]) {
            self.position += length;
            if self.tokenizer && kind == TokenKind::Ampersand {
                self.ampersand_kind()
            } else {
                kind
            }
        } else {
            self.advance();
            if !self.tokenizer {
                return Err(LexError {
                    kind: LexErrorKind::UnexpectedCharacter(c),
                    span: Span::new(start, self.position),
                });
            }
            TokenKind::BadCharacter
        };

        Ok(self.token(kind, start))
    }

    /// The end of the file in PHP code, which is an error inside the `{$...}`
    /// of a string that was never closed.
    fn eof_in_php(&self, start: usize) -> Result<Token, LexError> {
        if self.tokenizer {
            return Ok(self.token(TokenKind::Eof, start));
        }
        let unterminated = self.suspended.iter().rev().find_map(|mode| match mode {
            Mode::DoubleQuotes | Mode::Backquotes => Some(LexErrorKind::UnterminatedString),
            Mode::Heredoc { .. } | Mode::Nowdoc { .. } => Some(LexErrorKind::UnterminatedHeredoc),
            _ => None,
        });

        match unterminated {
            Some(kind) => Err(LexError {
                kind,
                span: Span::new(start, start),
            }),
            None => Ok(self.token(TokenKind::Eof, start)),
        }
    }

    /// Lexes `?>`, which also swallows one directly following newline.
    fn lex_close_tag(&mut self) -> TokenKind {
        self.position += 2;

        if self.starts_with("\r\n") {
            self.position += 2;
        } else if matches!(self.peek(), Some('\r' | '\n')) {
            self.position += 1;
        }

        self.begin(Mode::Html);
        TokenKind::CloseTag
    }

    /// Lexes an identifier, keyword, or qualified name like `Foo\Bar`.
    fn lex_name(&mut self) -> TokenKind {
        let start = self.position;
        let uppercase = self.eat_name();
        let name = &self.source[start..self.position];

        if self.starts_qualified_part() {
            self.eat_qualified_name();

            return if name.eq_ignore_ascii_case(b"namespace") {
                TokenKind::RelativeName
            } else {
                TokenKind::QualifiedName
            };
        }

        if name.len() > MAX_KEYWORD_LEN {
            return TokenKind::Identifier;
        }
        let mut scratch = [0; MAX_KEYWORD_LEN];
        let name = if uppercase {
            lowercase_word(name, &mut scratch)
        } else {
            name
        };
        // A few keywords depend on what follows them.
        match name {
            // `enum` is only a keyword when it starts a declaration, so that
            // `enum` stays usable as a class or function name.
            b"enum" => {
                let after = self
                    .trivia_end(self.position, false)
                    .unwrap_or(self.position);
                let following = self.name_at(after);

                let starts_with = |prefix: &[u8]| {
                    following
                        .get(..prefix.len())
                        .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
                };
                let declares = !following.is_empty()
                    && !starts_with(b"extends")
                    && !starts_with(b"implements");

                return if declares {
                    TokenKind::Enum
                } else {
                    TokenKind::Identifier
                };
            }
            // `yield from` is one token, even across whitespace and comments.
            b"yield" => {
                if let Ok(after) = self.trivia_end(self.position, false)
                    && self.name_at(after).eq_ignore_ascii_case(b"from")
                {
                    self.position = after + "from".len();
                    return TokenKind::YieldFrom;
                }
            }
            // Asymmetric visibility: `private(set)` with no whitespace inside.
            b"public" | b"protected" | b"private" if self.starts_with_ignore_case("(set)") => {
                self.position += "(set)".len();

                return match name {
                    b"public" => TokenKind::PublicSet,
                    b"protected" => TokenKind::ProtectedSet,
                    _ => TokenKind::PrivateSet,
                };
            }
            _ => {}
        }

        keyword_bytes(name).unwrap_or(TokenKind::Identifier)
    }

    /// The name starting at `position`, or `""` if there is none.
    fn name_at(&self, position: usize) -> &'src [u8] {
        let rest = &self.source[position..];
        if !rest.first().is_some_and(|&b| is_name_start(char::from(b))) {
            return &[];
        }
        let length = rest
            .iter()
            .take_while(|&&b| NAME_BYTES[b as usize] != 0)
            .count();
        &rest[..length]
    }

    /// Lexes a cast like `(int)` or `( string )`; `None` if `(` isn't one.
    fn lex_cast(&mut self) -> Result<Option<TokenKind>, LexError> {
        let start = self.position;
        let mut position = start + 1;

        let skip_blanks = |position: &mut usize| {
            while self
                .source
                .get(*position)
                .is_some_and(|b| b" \t".contains(b))
            {
                *position += 1;
            }
        };

        skip_blanks(&mut position);
        let word = self.name_at(position);
        position += word.len();
        skip_blanks(&mut position);

        if self.source.get(position) != Some(&b')') {
            return Ok(None);
        }

        let kind = match lowercase_word(word, &mut [0; MAX_KEYWORD_LEN]) {
            b"int" | b"integer" => TokenKind::IntCast,
            b"float" | b"double" => TokenKind::FloatCast,
            b"real" if self.tokenizer => TokenKind::FloatCast,
            b"string" | b"binary" => TokenKind::StringCast,
            b"array" => TokenKind::ArrayCast,
            b"object" => TokenKind::ObjectCast,
            b"bool" | b"boolean" => TokenKind::BoolCast,
            b"unset" => TokenKind::UnsetCast,
            b"void" => TokenKind::VoidCast,
            b"real" => {
                self.position = position + 1;
                return self.unsupported(start, "the (real) cast, removed in PHP 8");
            }
            _ => return Ok(None),
        };

        self.position = position + 1;
        Ok(Some(kind))
    }

    /// Lexes integers in decimal, hex (`0x`), octal (`0o`) and binary (`0b`),
    /// and floats like `1.5`, `.5`, `1.` and `1e3`. Digits may be separated by `_`.
    fn lex_number(&mut self) -> TokenKind {
        let start = self.position;
        if self.eat_prefixed_integer() {
            return self.integer_kind(start);
        }

        self.eat_digits(10);
        let mut kind = self.integer_kind(start);

        if self.peek() == Some('.') {
            self.advance();
            self.eat_digits(10);
            kind = TokenKind::Float;
        }

        if matches!(self.peek(), Some('e' | 'E')) {
            let exponent = &self.source[self.position + 1..];
            let sign = usize::from(matches!(exponent.first(), Some(b'+' | b'-')));

            if exponent.get(sign).is_some_and(u8::is_ascii_digit) {
                self.position += 1 + sign;
                self.eat_digits(10);
                kind = TokenKind::Float;
            }
        }

        kind
    }

    /// Consumes a `0x`, `0o` or `0b` integer, if there is one here.
    fn eat_prefixed_integer(&mut self) -> bool {
        let radix = match self.source[self.position..] {
            [b'0', b'x' | b'X', ..] => 16,
            [b'0', b'o' | b'O', ..] => 8,
            [b'0', b'b' | b'B', ..] => 2,
            _ => return false,
        };

        // A prefix only counts if a digit follows, so `0x` is `0` then `x`.
        let after_prefix = self.source.get(self.position + 2).copied().map(char::from);

        if !after_prefix.is_some_and(|c| c.is_digit(radix)) {
            return false;
        }

        self.position += 2;
        self.eat_digits(radix);
        true
    }

    /// Consumes digits in `radix`, allowing single `_` separators between them.
    fn eat_digits(&mut self, radix: u32) {
        while self.peek().is_some_and(|c| c.is_digit(radix)) {
            self.advance();

            if self.peek() == Some('_') && self.peek_next().is_some_and(|c| c.is_digit(radix)) {
                self.advance();
            }
        }
    }

    // --- Strings ---------------------------------------------------------------

    /// Lexes a `'...'` or `"..."` string starting at the quote. `start` is where
    /// the token began, which is one byte earlier for a `b` prefix.
    ///
    /// A double-quoted string with nothing interpolated is one `String` token.
    /// With interpolation, only the opening `"` is lexed here, and the lexer
    /// switches to [`Mode::DoubleQuotes`] for the rest.
    fn lex_quoted_string(&mut self, start: usize) -> Result<TokenKind, LexError> {
        let quote = self.advance().expect("called at a quote");
        let body = self.position;

        while let Some(c) = self.peek() {
            if c == quote {
                self.advance();
                return Ok(TokenKind::String);
            }

            if c == '\\' {
                self.advance();
                self.advance();
                continue;
            }

            if quote == '"' && self.starts_interpolation() {
                self.position = body;
                self.begin(Mode::DoubleQuotes);
                return Ok(TokenKind::DoubleQuote);
            }

            self.advance();
        }

        if self.tokenizer {
            if quote == '"' {
                self.position = body;
                self.begin(Mode::DoubleQuotes);
                return Ok(TokenKind::DoubleQuote);
            }
            return Ok(TokenKind::StringPart);
        }
        Err(LexError {
            kind: LexErrorKind::UnterminatedString,
            span: Span::new(start, self.position),
        })
    }

    /// Whether an interpolated string continues with `$name`, `${` or `{$`.
    fn starts_interpolation(&self) -> bool {
        self.starts_with("{$")
            || (self.peek() == Some('$')
                && self
                    .peek_next()
                    .is_some_and(|n| n == '{' || is_name_start(n)))
    }

    /// Lexes inside an interpolated `"..."` string: literal parts, interpolated
    /// variables, and the closing quote.
    fn lex_encapsed(&mut self, delimiter: char, kind: TokenKind) -> Result<Token, LexError> {
        let start = self.position;

        if self.peek() == Some(delimiter) {
            self.advance();
            self.begin(Mode::Php);
            return Ok(self.token(kind, start));
        }

        if let Some(token) = self.lex_interpolation()? {
            return Ok(token);
        }

        loop {
            match self.peek() {
                None if self.tokenizer => {
                    let kind = if self.position == start {
                        TokenKind::Eof
                    } else {
                        TokenKind::StringPart
                    };
                    return Ok(self.token(kind, start));
                }
                None => {
                    return Err(LexError {
                        kind: LexErrorKind::UnterminatedString,
                        span: Span::new(start, self.position),
                    });
                }
                Some(c) if c == delimiter => break,
                Some('\\') => {
                    self.advance();
                    self.advance();
                }
                Some('$' | '{') if self.starts_interpolation() => break,
                Some(_) => {
                    self.advance();
                }
            }
        }

        Ok(self.token(TokenKind::StringPart, start))
    }

    /// Lexes what interpolation inside a string starts with: `$name` (which may
    /// continue as `$name[...]` or `$name->prop`) or `{$`. `None` if the string
    /// continues with literal text.
    fn lex_interpolation(&mut self) -> Result<Option<Token>, LexError> {
        let start = self.position;

        if !self.starts_interpolation() {
            return Ok(None);
        }

        if self.starts_with("{$") {
            self.advance();
            self.push(Mode::Php);
            return Ok(Some(self.token(TokenKind::CurlyOpen, start)));
        }

        if self.starts_with("${") {
            self.position += 2;
            self.push(Mode::Varname);
            return Ok(Some(self.token(TokenKind::DollarCurlyOpen, start)));
        }

        self.advance();
        self.eat_name();

        // What may follow a variable inside a string. PHP's scanner decides
        // this when it lexes the variable, so `"$a->"` stays literal text.
        let rest = &self.source[self.position..];
        let property_follows = |arrow: &str| {
            rest.strip_prefix(arrow.as_bytes())
                .and_then(|after| after.first())
                .is_some_and(|&byte| is_name_start(char::from(byte)))
        };

        if rest.starts_with(b"[") {
            self.push(Mode::VarOffset);
        } else if property_follows("->") || property_follows("?->") {
            self.push(Mode::Property);
        }

        Ok(Some(self.token(TokenKind::Variable, start)))
    }

    /// Lexes the offset in `"$array[...]"`: a number, a bare name, or another
    /// variable, with `-` allowed before a number.
    fn lex_var_offset(&mut self) -> Result<Token, LexError> {
        let start = self.position;

        let Some(c) = self.peek() else {
            if self.tokenizer {
                return Ok(self.token(TokenKind::Eof, start));
            }
            return Err(LexError {
                kind: LexErrorKind::UnterminatedString,
                span: Span::new(start, start),
            });
        };

        let kind = match c {
            '[' => {
                self.advance();
                TokenKind::LeftBracket
            }
            ']' => {
                self.advance();
                self.pop();
                TokenKind::RightBracket
            }
            '-' => {
                self.advance();
                TokenKind::Minus
            }
            '$' if self.peek_next().is_some_and(is_name_start) => {
                self.advance();
                self.eat_name();
                TokenKind::Variable
            }
            _ if c.is_ascii_digit() => {
                if !self.eat_prefixed_integer() {
                    self.eat_digits(10);
                }
                TokenKind::NumString
            }
            _ if is_name_start(c) => {
                self.eat_name();
                if self.tokenizer {
                    TokenKind::Identifier
                } else {
                    let name = &self.source[start..self.position];
                    name_kind(name)
                }
            }
            ' ' | '\t' | '\r' | '\n' | '\\' | '\'' | '#' if self.tokenizer => {
                self.pop();
                TokenKind::StringPart
            }
            _ if self.tokenizer => {
                self.advance();
                superfluous_offset_kind(self.source[start])
            }
            _ => {
                self.advance();
                return Err(LexError {
                    kind: LexErrorKind::UnexpectedCharacter(c),
                    span: Span::new(start, self.position),
                });
            }
        };

        Ok(self.token(kind, start))
    }

    /// Lexes `->name` or `?->name` after a variable inside a string. The mode
    /// is only entered when exactly that follows, so this can't fail.
    fn lex_property(&mut self) -> Token {
        let start = self.position;

        let kind = if self.starts_with("->") {
            self.position += 2;
            TokenKind::Arrow
        } else if self.starts_with("?->") {
            self.position += 3;
            TokenKind::NullsafeArrow
        } else {
            self.eat_name();
            self.pop();
            if self.tokenizer {
                TokenKind::Identifier
            } else {
                let name = &self.source[start..self.position];
                name_kind(name)
            }
        };

        self.token(kind, start)
    }

    // --- Heredocs and nowdocs ----------------------------------------------------

    /// Lexes `<<<LABEL`, `<<<"LABEL"` or `<<<'LABEL'` plus the newline after it,
    /// starting at the `<<<` at `from`. `None` if that isn't how the text continues.
    fn lex_heredoc_start(&mut self, from: usize) -> Option<TokenKind> {
        let bytes = self.source;
        let mut position = from + 3;

        while bytes.get(position).is_some_and(|b| b" \t".contains(b)) {
            position += 1;
        }

        let quote = bytes.get(position).filter(|b| b"'\"".contains(b)).copied();
        if quote.is_some() {
            position += 1;
        }

        let label = self.name_at(position);
        if label.is_empty() {
            return None;
        }
        let label = Span::new(position, position + label.len());
        position = label.end;

        if let Some(quote) = quote {
            if bytes.get(position) != Some(&quote) {
                return None;
            }
            position += 1;
        }

        match &bytes[position..] {
            [b'\r', b'\n', ..] => position += 2,
            [b'\n' | b'\r', ..] => position += 1,
            _ => return None,
        }

        self.position = position;
        self.begin(if quote == Some(b'\'') {
            Mode::Nowdoc { label }
        } else {
            Mode::Heredoc { label }
        });

        Some(TokenKind::StartHeredoc)
    }

    /// Lexes inside a heredoc or nowdoc body: literal parts, interpolation
    /// (heredocs only), and the closing label.
    ///
    /// The body ends at the first line that holds only the label, possibly
    /// indented. The newline before that line belongs to the last literal part,
    /// and the indentation belongs to the `EndHeredoc` token.
    fn lex_heredoc_body(&mut self, label: Span, interpolate: bool) -> Result<Token, LexError> {
        let start = self.position;

        if self.at_line_start()
            && let Some(end) = self.closing_label_end(label)
        {
            self.position = end;
            self.begin(Mode::Php);
            return Ok(self.token(TokenKind::EndHeredoc, start));
        }

        if interpolate && let Some(token) = self.lex_interpolation()? {
            return Ok(token);
        }

        loop {
            match self.peek() {
                None if self.tokenizer => {
                    let kind = if self.position == start {
                        TokenKind::Eof
                    } else {
                        TokenKind::StringPart
                    };
                    return Ok(self.token(kind, start));
                }
                None => {
                    return Err(LexError {
                        kind: LexErrorKind::UnterminatedHeredoc,
                        span: Span::new(start, self.position),
                    });
                }
                Some('\n' | '\r') => {
                    if self.starts_with("\r\n") {
                        self.advance();
                    }
                    self.advance();

                    if self.closing_label_end(label).is_some() {
                        break;
                    }
                }
                // A backslash escapes the next character, except a newline:
                // the closing label still counts after `\` at a line's end.
                Some('\\') if interpolate => {
                    self.advance();

                    if !matches!(self.peek(), Some('\n' | '\r')) {
                        self.advance();
                    }
                }
                Some('$' | '{') if interpolate && self.starts_interpolation() => break,
                Some(_) => {
                    self.advance();
                }
            }
        }

        Ok(self.token(TokenKind::StringPart, start))
    }

    fn at_line_start(&self) -> bool {
        self.position == 0 || matches!(self.source[self.position - 1], b'\n' | b'\r')
    }

    /// If the current line is `label` after optional indentation, returns where
    /// the label ends. The label must be followed by something that can't
    /// continue a name, so `EOT;` closes but `EOTX` doesn't, and neither does
    /// `EOT` at the very end of the file.
    fn closing_label_end(&self, label: Span) -> Option<usize> {
        let bytes = self.source;
        let mut position = self.position;

        while bytes.get(position).is_some_and(|b| b" \t".contains(b)) {
            position += 1;
        }

        let end = position + (label.end - label.start);

        if bytes.get(position..end) != Some(&bytes[label.start..label.end]) {
            return None;
        }

        let closed = self
            .source
            .get(end)
            .copied()
            .map(char::from)
            .is_some_and(|c| !is_name_char(c));

        closed.then_some(end)
    }

    // --- Whitespace and comments -----------------------------------------------

    /// Finish this run of trivia and attach its final doc comment to the next token.
    #[cold]
    fn capture_doc_comment(
        &mut self,
        mut comment: Span,
        property: bool,
    ) -> Result<usize, LexError> {
        let mut position = comment.end;
        while let Some((kind, end, complete)) = self.trivia_at(position, property) {
            if !complete {
                return Err(LexError {
                    kind: LexErrorKind::UnterminatedComment,
                    span: Span::new(position, end),
                });
            }
            if kind == TokenKind::DocComment {
                comment = Span::new(position, end);
            }
            position = end;
        }
        if let Some(comments) = &mut self.doc_comments {
            comments.push((position, comment));
        }
        Ok(position)
    }

    /// Where the whitespace and comments starting at `from` end.
    fn trivia_end(&self, from: usize, looking_for_property: bool) -> Result<usize, LexError> {
        let mut position = from;
        while let Some((_, end, complete)) = self.trivia_at(position, looking_for_property) {
            if !complete {
                return Err(LexError {
                    kind: LexErrorKind::UnterminatedComment,
                    span: Span::new(position, end),
                });
            }
            position = end;
        }
        Ok(position)
    }

    // --- Cursor helpers ----------------------------------------------------------

    /// Consume the name and report whether keyword lookup needs case folding.
    fn eat_name(&mut self) -> bool {
        let mut flags = 0;
        while let Some(&b) = self.source.get(self.position) {
            let class = NAME_BYTES[b as usize];
            if class == 0 {
                break;
            }
            flags |= class;
            self.position += 1;
        }
        flags & UPPERCASE != 0
    }

    fn starts_qualified_part(&self) -> bool {
        self.peek() == Some('\\') && self.peek_next().is_some_and(is_name_start)
    }

    /// Consumes a name like `Foo\Bar\Baz`.
    fn eat_qualified_name(&mut self) {
        self.eat_name();

        while self.starts_qualified_part() {
            self.advance();
            self.eat_name();
        }
    }

    fn token(&self, kind: TokenKind, start: usize) -> Token {
        Token {
            kind,
            span: Span::new(start, self.position),
        }
    }

    fn unsupported<T>(&self, start: usize, feature: &'static str) -> Result<T, LexError> {
        Err(LexError {
            kind: LexErrorKind::Unsupported(feature),
            span: Span::new(start, self.position),
        })
    }

    fn starts_with(&self, value: &str) -> bool {
        self.source[self.position..].starts_with(value.as_bytes())
    }

    fn starts_with_ignore_case(&self, value: &str) -> bool {
        self.source[self.position..]
            .get(..value.len())
            .is_some_and(|bytes| bytes.eq_ignore_ascii_case(value.as_bytes()))
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.position).copied().map(char::from)
    }

    fn peek_next(&self) -> Option<char> {
        self.source.get(self.position + 1).copied().map(char::from)
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.position += 1;
        Some(c)
    }

    fn is_eof(&self) -> bool {
        self.position >= self.source.len()
    }
}

/// Inside an interpolated offset PHP consumes punctuation one byte at a time.
fn superfluous_offset_kind(byte: u8) -> TokenKind {
    match byte {
        b'"' => TokenKind::DoubleQuote,
        b'`' => TokenKind::Backquote,
        b'&' => TokenKind::OffsetAmpersand,
        _ => operator(&[byte]).map_or(TokenKind::BadCharacter, |(kind, _)| kind),
    }
}

fn find_bytes(source: &[u8], pattern: &[u8]) -> Option<usize> {
    source
        .windows(pattern.len())
        .position(|bytes| bytes == pattern)
}

// The longest keyword also bounds all contextual keywords and casts.
// Longer identifiers cannot match, so leave their bytes untouched.
const MAX_KEYWORD_LEN: usize = b"__halt_compiler".len();

fn lowercase_word<'a>(word: &'a [u8], scratch: &'a mut [u8; MAX_KEYWORD_LEN]) -> &'a [u8] {
    if word.len() > scratch.len() {
        return word;
    }
    let lower = &mut scratch[..word.len()];
    for (out, byte) in lower.iter_mut().zip(word) {
        *out = byte.to_ascii_lowercase();
    }
    lower
}

fn name_kind(name: &[u8]) -> TokenKind {
    keyword_bytes(lowercase_word(name, &mut [0; MAX_KEYWORD_LEN])).unwrap_or(TokenKind::Identifier)
}

/// PHP only treats these four characters as whitespace.
fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

// Zero terminates an identifier. Track uppercase ASCII while scanning so
// ordinary lowercase keywords can be matched directly against the source.
const UPPERCASE: u8 = 2;
const NAME_BYTES: [u8; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < table.len() {
        let b = i as u8;
        table[i] = if b.is_ascii_uppercase() {
            UPPERCASE
        } else {
            is_name_char(b as char) as u8
        };
        i += 1;
    }
    table
};

/// Names may start with a letter, `_`, or any non-ASCII character.
const fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || !c.is_ascii()
}

const fn is_name_char(c: char) -> bool {
    is_name_start(c) || c.is_ascii_digit()
}

/// Looks up a keyword. Keywords are case-insensitive, so `name` must be lowercase.
///
/// `enum` and `yield from` aren't here: whether they're keywords depends on
/// what follows them, which only the lexer knows.
pub fn keyword(name: &str) -> Option<TokenKind> {
    keyword_bytes(name.as_bytes())
}

fn keyword_bytes(name: &[u8]) -> Option<TokenKind> {
    use TokenKind::*;

    let kind = match name {
        b"abstract" => Abstract,
        b"and" => And,
        b"array" => Array,
        b"as" => As,
        b"break" => Break,
        b"callable" => Callable,
        b"case" => Case,
        b"catch" => Catch,
        b"class" => Class,
        b"clone" => Clone,
        b"const" => Const,
        b"continue" => Continue,
        b"declare" => Declare,
        b"default" => Default,
        b"die" | b"exit" => Exit,
        b"do" => Do,
        b"echo" => Echo,
        b"else" => Else,
        b"elseif" => ElseIf,
        b"empty" => Empty,
        b"enddeclare" => EndDeclare,
        b"endfor" => EndFor,
        b"endforeach" => EndForeach,
        b"endif" => EndIf,
        b"endswitch" => EndSwitch,
        b"endwhile" => EndWhile,
        b"eval" => Eval,
        b"extends" => Extends,
        b"final" => Final,
        b"finally" => Finally,
        b"fn" => Fn,
        b"for" => For,
        b"foreach" => Foreach,
        b"function" => Function,
        b"global" => Global,
        b"goto" => Goto,
        b"if" => If,
        b"implements" => Implements,
        b"include" => Include,
        b"include_once" => IncludeOnce,
        b"instanceof" => InstanceOf,
        b"insteadof" => InsteadOf,
        b"interface" => Interface,
        b"isset" => Isset,
        b"list" => List,
        b"match" => Match,
        b"namespace" => Namespace,
        b"new" => New,
        b"or" => Or,
        b"print" => Print,
        b"private" => Private,
        b"protected" => Protected,
        b"public" => Public,
        b"readonly" => Readonly,
        b"require" => Require,
        b"require_once" => RequireOnce,
        b"return" => Return,
        b"static" => Static,
        b"switch" => Switch,
        b"throw" => Throw,
        b"trait" => Trait,
        b"try" => Try,
        b"unset" => Unset,
        b"use" => Use,
        b"var" => Var,
        b"while" => While,
        b"xor" => Xor,
        b"yield" => Yield,
        b"__halt_compiler" => HaltCompiler,
        b"true" => True,
        b"false" => False,
        b"null" => Null,
        b"__dir__" => MagicDir,
        b"__file__" => MagicFile,
        b"__line__" => MagicLine,
        b"__class__" => MagicClass,
        b"__function__" => MagicFunction,
        b"__method__" => MagicMethod,
        b"__namespace__" => MagicNamespace,
        b"__trait__" => MagicTrait,
        b"__property__" => MagicProperty,
        _ => return None,
    };

    Some(kind)
}
