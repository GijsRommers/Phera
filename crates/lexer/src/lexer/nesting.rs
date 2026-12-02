//! PHP scanner errors for mismatched delimiters, such as `echo (1];`.

use phera_source::{LineTable, Span};

use super::{Mode, Token, TokenKind};

#[derive(Debug)]
pub struct ScannerError {
    pub message: String,
    pub span: Span,
    pub line: usize,
}

/// Open delimiters by byte offset; line numbers are worked out only for
/// an error, so a file without one never builds a line table.
#[derive(Default)]
pub(super) struct Nesting {
    open: Vec<(char, usize)>,
    error: Option<Mismatch>,
}

/// The first mismatched delimiter, with offsets in place of lines.
struct Mismatch {
    /// The open delimiter that was not closed, and where it opened.
    unclosed: Option<(char, usize)>,
    /// The closing delimiter met instead, if any (none at the end).
    closing: Option<char>,
    span: Span,
}

impl Nesting {
    pub(super) fn inspect(&mut self, mode: Mode, token: &Token) {
        use TokenKind::*;

        if self.error.is_some() || matches!(mode, Mode::VarOffset | Mode::Halted) {
            return;
        }
        if let Some(delimiter) = match token.kind {
            LeftParen => Some('('),
            LeftBracket | AttributeStart => Some('['),
            LeftBrace | CurlyOpen | DollarCurlyOpen => Some('{'),
            _ => None,
        } {
            self.open.push((delimiter, token.span.start));
            return;
        }

        let closing = match token.kind {
            RightParen => Some(')'),
            RightBracket => Some(']'),
            RightBrace => Some('}'),
            Eof if !self.open.is_empty() => None,
            _ => return,
        };
        let unclosed = match self.open.pop() {
            Some((open, _))
                if matches!(
                    (open, closing),
                    ('(', Some(')')) | ('[', Some(']')) | ('{', Some('}'))
                ) =>
            {
                return;
            }
            Some(unclosed) => Some(unclosed),
            None if closing.is_some() => None,
            None => return,
        };
        self.error = Some(Mismatch {
            unclosed,
            closing,
            span: token.span,
        });
    }

    pub(super) fn has_error(&self) -> bool {
        self.error.is_some()
    }

    /// The error, with its lines from `lines`.
    pub(super) fn into_error(self, lines: &LineTable) -> Option<ScannerError> {
        let Mismatch {
            unclosed,
            closing,
            span,
        } = self.error?;
        let line = lines.line(span.start);
        let message = match (unclosed, closing) {
            (Some((delimiter, opened)), closing) => {
                let mut message = format!("Unclosed '{delimiter}'");
                let opened = lines.line(opened);
                if opened != line {
                    message.push_str(&format!(" on line {opened}"));
                }
                if let Some(closing) = closing {
                    message.push_str(&format!(" does not match '{closing}'"));
                }
                message
            }
            (None, Some(closing)) => format!("Unmatched '{closing}'"),
            (None, None) => return None,
        };
        Some(ScannerError {
            message,
            span,
            line,
        })
    }
}
