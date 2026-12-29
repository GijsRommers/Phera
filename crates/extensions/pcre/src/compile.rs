//! Compiling a PHP pattern for PCRE2, with PHP's limits.
//!
//! ```php
//! preg_match('/a+/u', 'ää');  // /u: UTF-8 subject, Unicode character classes
//! preg_match('/(/', 'a');     // false; warning "preg_match(): Compilation
//!                             // failed: missing closing parenthesis at offset 1"
//! ```
//!
//! The source PCRE2 compiles is the pattern body after `transform`, with
//! PHP's match limits put in front of it as `(*LIMIT_...)` directives.

use crate::errors::Error;
use crate::mark::Marks;
use crate::settings::Settings;
use crate::transform::{self, Source};
use crate::{mark_pattern, pattern};
use pcre2::bytes::{CaptureLocations, Regex, RegexBuilder};
use pcre2_sys::{
    PCRE2_ERROR_BAD_SUBPATTERN_REFERENCE, PCRE2_ERROR_CLASS_RANGE_ORDER,
    PCRE2_ERROR_ESCAPE_INVALID_IN_CLASS, PCRE2_ERROR_INVALID_AFTER_PARENS_QUERY,
    PCRE2_ERROR_INVALID_HEXADECIMAL, PCRE2_ERROR_INVALID_SUBPATTERN_NAME,
    PCRE2_ERROR_QUANTIFIER_INVALID, PCRE2_ERROR_UNKNOWN_ESCAPE,
    PCRE2_ERROR_UNMATCHED_CLOSING_PARENTHESIS, PCRE2_ERROR_UNRECOGNIZED_AFTER_QUERY_P,
};
use phera_extension_api::ArrayKey;
use std::cell::{OnceCell, RefCell, RefMut};

/// `PCRE_JIT_STACK_MAX_SIZE` in php-src's php_pcre.c.
const JIT_STACK_MAX_SIZE: usize = 192 * 1024;

/// Compile errors that PCRE2 10.49, which the reference PHP 8.5 links,
/// reports one byte further on than the bundled 10.46 does.
const REPORTED_ONE_BYTE_LATER: [u32; 9] = [
    PCRE2_ERROR_UNKNOWN_ESCAPE,
    PCRE2_ERROR_ESCAPE_INVALID_IN_CLASS,
    PCRE2_ERROR_CLASS_RANGE_ORDER,
    PCRE2_ERROR_QUANTIFIER_INVALID,
    PCRE2_ERROR_INVALID_AFTER_PARENS_QUERY,
    PCRE2_ERROR_UNMATCHED_CLOSING_PARENTHESIS,
    PCRE2_ERROR_UNRECOGNIZED_AFTER_QUERY_P,
    PCRE2_ERROR_INVALID_SUBPATTERN_NAME,
    PCRE2_ERROR_INVALID_HEXADECIMAL,
];

/// Keep PCRE2's match context, capture offsets and JIT stack with the regex
/// that created them. Validation alone doesn't need any of this storage.
pub(crate) struct Matcher {
    pub regex: Regex,
    locations: OnceCell<RefCell<CaptureLocations>>,
}

impl Matcher {
    pub(crate) fn new(regex: Regex) -> Self {
        Self {
            regex,
            locations: OnceCell::new(),
        }
    }

    /// Release before calling PHP. A callback can start a new scan of the
    /// same pattern after its match array has been built.
    #[inline]
    pub(crate) fn locations(&self) -> RefMut<'_, CaptureLocations> {
        self.locations
            .get_or_init(|| RefCell::new(self.regex.capture_locations()))
            .borrow_mut()
    }
}

pub(crate) struct Compiled {
    pub matcher: Matcher,
    runs: Option<Box<crate::runs::Runs>>,
    pub anchored: Option<crate::anchored::Anchored>,
    /// The `$matches` key of each named group, by group number, made once
    /// here rather than for every match.
    pub names: Box<[Option<ArrayKey>]>,
    pub named_groups: usize,
    pub marks: Option<Box<Marks>>,
    /// Whether the subject is UTF-8: `/u`, or `(*UTF)` in the pattern.
    pub utf: bool,
    /// The pattern for the retry after an empty match (see `scan.rs`),
    /// compiled the first time it is needed.
    retry_source: String,
    retry_regex: OnceCell<Result<Box<Matcher>, pcre2::Error>>,
    builder: RegexBuilder,
}

impl Compiled {
    /// False means the caller must use PCRE2 and no span was emitted.
    /// Byte matching on UTF patterns is equivalent only for ASCII subjects.
    #[inline]
    pub(crate) fn scan_runs(
        &self,
        subject: &[u8],
        emit: impl FnMut((usize, usize)) -> bool,
    ) -> bool {
        let Some(runs) = self.runs.as_deref() else {
            return false;
        };
        if self.utf && !subject.is_ascii() {
            return false;
        }
        runs.scan(subject, emit);
        true
    }

    pub(crate) fn retry(&self) -> Result<&Matcher, pcre2::Error> {
        self.retry_regex
            .get_or_init(|| {
                self.builder
                    .build(&self.retry_source)
                    .map(|regex| Box::new(Matcher::new(regex)))
            })
            .as_deref()
            .map_err(Clone::clone)
    }

    /// Runs the retry that would follow an empty match at `position`, for
    /// its error only. `preg_match` without `$matches` does this in PHP: a
    /// backtrack limit hit there makes it return false.
    pub(crate) fn check_retry(&self, subject: &[u8], position: usize) -> Result<(), Error> {
        let retry = self.retry()?;
        retry
            .regex
            .captures_read_at(&mut retry.locations(), subject, position)?;
        Ok(())
    }
}

/// Compiles a pattern with its delimiters and modifiers. The error is PHP's
/// warning text, without the function name.
pub(crate) fn compile(bytes: &[u8], settings: Settings) -> Result<Compiled, String> {
    let parsed = pattern::parse(bytes)?;
    let options = &parsed.options;
    if options.utf {
        check_utf8(parsed.body)?;
    }
    let source = transform::source(parsed.body, options)?;
    let mut builder = RegexBuilder::new();
    builder
        .caseless(options.insensitive)
        .multi_line(options.multiline)
        .dotall(options.dotall)
        .extended(options.extended)
        .utf(options.utf)
        .ucp(options.utf)
        .jit_if_available(settings.jit)
        .max_jit_stack_size(Some(JIT_STACK_MAX_SIZE));
    // Directives such as (*UTF) must stay first; the limits and the inline
    // options for U, J, n and r go right after them.
    let startup = transform::startup_end(&source.text);
    let limits = limits(&source.text[..startup], settings);
    let inline = if options.inline.is_empty() {
        String::new()
    } else {
        format!("(?{})", options.inline)
    };
    let prefix = format!("{}{limits}{inline}", &source.text[..startup]);
    let body = &source.text[startup..];
    // Compiled as it is first, so that an error offset maps straight back to
    // the pattern; the /A form below adds text in the middle.
    let regex = builder.build(&format!("{prefix}{body}")).map_err(|error| {
        compile_error(
            &error,
            parsed.body,
            &source,
            startup,
            limits.len() + inline.len(),
        )
    })?;
    // /A anchors the match at the offset. The conditional keeps recursion
    // into the whole pattern, (?R), from being anchored too.
    let anchored = format!("{prefix}(?(R)|\\G)(?:{body}{})", source.closing);
    let regex = if options.anchored {
        builder
            .build(&anchored)
            .map_err(|error| error.to_string())?
    } else {
        regex
    };
    let marks = mark_pattern::insert(&source, startup, parsed.body, options).map(|probe| {
        Box::new(Marks::new(
            builder.clone(),
            probe,
            &prefix,
            source.closing,
            options.anchored,
        ))
    });
    let names: Box<[_]> = regex
        .capture_names()
        .iter()
        .map(|name| {
            name.as_deref()
                .map(|name| ArrayKey::interned(name.as_bytes()))
        })
        .collect();
    Ok(Compiled {
        anchored: if startup == 0 {
            crate::anchored::Anchored::compile(
                regex.as_str().as_bytes(),
                prefix.len(),
                options,
                settings,
            )
        } else {
            None
        },
        matcher: Matcher::new(regex),
        runs: crate::runs::Runs::compile(&parsed, settings),
        named_groups: names.iter().flatten().count(),
        names,
        marks,
        utf: options.utf || source.text[..startup].contains("(*UTF"),
        retry_source: format!("(*NOTEMPTY_ATSTART){anchored}"),
        retry_regex: OnceCell::new(),
        builder,
    })
}

/// With `/u` the pattern must be UTF-8 itself. PHP reports that with the
/// message PCRE2 gives for invalid UTF-8 in a subject, which is obtained
/// here by matching the body against an empty UTF pattern.
fn check_utf8(body: &[u8]) -> Result<(), String> {
    let Err(error) = std::str::from_utf8(body) else {
        return Ok(());
    };
    let validator = RegexBuilder::new()
        .utf(true)
        .build("")
        .map_err(|e| e.to_string())?;
    let error_message = validator.find(body).expect_err("invalid UTF-8").to_string();
    let message = error_message
        .strip_prefix("PCRE2: error matching: ")
        .unwrap_or(&error_message);
    Err(format!(
        "Compilation failed: {message} at offset {}",
        error.valid_up_to()
    ))
}

/// PHP's text for a compile error: PCRE2's message, at the offset in the
/// pattern as written. `inserted` bytes of limits and inline options stand
/// after the first `startup` bytes of the compiled source.
fn compile_error(
    error: &pcre2::Error,
    body: &[u8],
    source: &Source,
    startup: usize,
    inserted: usize,
) -> String {
    let offset = error.offset().unwrap_or_default();
    let in_source = if offset < startup {
        offset
    } else {
        offset.saturating_sub(inserted)
    };
    let original = source.offsets.get(in_source).copied().unwrap_or(body.len());
    let code = u32::try_from(error.code()).unwrap_or_default();
    let one_byte_later = REPORTED_ONE_BYTE_LATER.contains(&code)
        || (code == PCRE2_ERROR_BAD_SUBPATTERN_REFERENCE
            && body.get(original.saturating_sub(1)) == Some(&b'\\'));
    let original = original + usize::from(one_byte_later);
    // The pcre2 crate prefixes its own text, such as "PCRE2: error
    // compiling pattern at offset 1: "; PHP shows PCRE2's message alone.
    let description = error.to_string();
    let message = description
        .split_once(": ")
        .map_or(description.as_str(), |(_, s)| s);
    let message = message.split_once(": ").map_or(message, |(_, s)| s);
    format!("Compilation failed: {message} at offset {original}")
}

/// PHP's limits as directives. Directives in the pattern may lower them,
/// never raise them.
fn limits(startup: &str, settings: Settings) -> String {
    let mut match_limit = settings.backtrack;
    let mut depth_limit = settings.recursion;
    for directive in startup.split("(*").skip(1) {
        let Some((name, value)) = directive.trim_end_matches(')').split_once('=') else {
            continue;
        };
        let Ok(value) = value.parse::<u32>() else {
            continue;
        };
        match name {
            "LIMIT_MATCH" => match_limit = value.min(settings.backtrack),
            "LIMIT_DEPTH" | "LIMIT_RECURSION" => depth_limit = value.min(settings.recursion),
            _ => {}
        }
    }
    format!("(*LIMIT_MATCH={match_limit})(*LIMIT_DEPTH={depth_limit})")
}
