//! Byte-pattern entry points for the default match flags and offset. The
//! native adapters also use the compiled kernels for interned literals.
//! The caller emits compile warnings prefixed with the PHP function name,
//! sets Internal on compile failure and publishes the scan error or None.
use crate::{
    cache,
    compile::Compiled,
    flags::CaptureFlags,
    matches::{self, Subject},
    replace,
    scan::Scanner,
};
pub use crate::{errors::Error, settings::Settings};
use phera_extension_api::{PhpArray, PhpString};
use std::rc::Rc;
#[derive(Debug)]
pub enum Failure {
    Compile(String),
    Scan(Error),
}

/// Compile errors leave the output untouched. Other failures and misses
/// replace it with PHP's shared empty array.
pub fn preg_match(
    pattern: &[u8],
    subject: &[u8],
    matches: Option<&mut Rc<PhpArray>>,
    settings: Settings,
) -> Result<bool, Failure> {
    let compiled = cache::lookup(pattern, settings).map_err(Failure::Compile)?;
    let result = single(
        &compiled,
        Subject {
            bytes: subject,
            owner: None,
        },
        0,
        CaptureFlags::parse(0),
        matches.is_some(),
        matches.is_none(),
    );
    match matches {
        Some(out) => {
            let (matched, row) = match result {
                Ok(pair) => pair,
                Err(error) => {
                    *out = PhpArray::empty_rc();
                    return Err(Failure::Scan(error));
                }
            };
            *out = row.map_or_else(PhpArray::empty_rc, Rc::new);
            Ok(matched)
        }
        None => result.map(|(matched, _)| matched).map_err(Failure::Scan),
    }
}

pub(crate) fn single(
    compiled: &Compiled,
    subject: Subject<'_>,
    position: usize,
    flags: CaptureFlags,
    capture: bool,
    retry: bool,
) -> Result<(bool, Option<PhpArray>), Error> {
    if capture {
        // Only the first match is observed. No retry state is needed, even
        // for an empty match. Return the scratch buffer on every outcome.
        crate::scan::Cursor::validate(compiled, subject.bytes, position)?;
        let mut locations = compiled.take_locations();
        let found = compiled
            .regex
            .captures_read_at(&mut locations, subject.bytes, position);
        let result = match found {
            Ok(Some(m)) if m.end() < m.start() => Err(Error::Internal),
            Ok(Some(m)) => {
                let mark = compiled.marks.as_deref().and_then(|marks| {
                    marks.find(subject.bytes, position, false, (m.start(), m.end()))
                });
                Ok((
                    true,
                    Some(matches::row_array(
                        subject, &locations, compiled, flags, mark,
                    )),
                ))
            }
            Ok(None) => Ok((false, None)),
            Err(error) => Err(error.into()),
        };
        compiled.put_back_locations(locations);
        result
    } else {
        let mut scanner = Scanner::new(compiled, subject.bytes, position);
        let count = scanner.count_up_to(1)?;
        if retry {
            scanner.check_empty_retry()?;
        }
        Ok((count != 0, None))
    }
}

/// None reuses the subject. Count is incremented even on partial failure.
pub fn preg_replace(
    pattern: &[u8],
    replacement: &[u8],
    subject: &[u8],
    limit: i64,
    count: &mut usize,
    settings: Settings,
) -> Result<Option<PhpString>, Failure> {
    let compiled = cache::lookup(pattern, settings).map_err(Failure::Compile)?;
    replace::substitute(
        &compiled,
        subject,
        replacement,
        replace::match_limit(limit),
        count,
    )
    .map(|result| result.map(|s| s.finish()))
    .map_err(Failure::Scan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flags::CaptureFlags;
    use phera_extension_api::{ArrayKey, Value};

    fn compile(pattern: &[u8]) -> std::rc::Rc<Compiled> {
        cache::lookup(pattern, Settings::default()).unwrap()
    }

    fn subject(bytes: &[u8]) -> Subject<'_> {
        Subject { bytes, owner: None }
    }

    #[test]
    fn capture_first_matches_scanner_results() {
        let flags = CaptureFlags::parse(0);
        // A hit with captures at offset 0.
        let compiled = compile(b"/(?<word>a)(b)?/");
        let (matched, row) = single(&compiled, subject(b"ab"), 0, flags, true, false).unwrap();
        assert!(matched);
        let row = row.unwrap();
        // Groups 0, 1, 2 by number, plus the named group by name.
        assert_eq!(row.len(), 4);
        // A miss builds no row.
        let (matched, row) = single(&compiled, subject(b"zz"), 0, flags, true, false).unwrap();
        assert!(!matched);
        assert!(row.is_none());
        // A later offset still scans normally: `^` only matches at the
        // subject start, an unanchored pattern matches from the offset on.
        let anchored = compile(b"/^b/");
        let (matched, row) = single(&anchored, subject(b"ab"), 1, flags, true, false).unwrap();
        assert!(!matched);
        assert!(row.is_none());
        let unanchored = compile(b"/b/");
        let (matched, row) = single(&unanchored, subject(b"ab"), 1, flags, true, false).unwrap();
        assert!(matched);
        assert!(row.is_some());
        // An empty match is reported like the scanner reports it.
        let empty = compile(b"/x*/");
        let (matched, row) = single(&empty, subject(b"ab"), 0, flags, true, false).unwrap();
        assert!(matched);
        assert_eq!(row.unwrap().len(), 1);
    }

    #[test]
    fn capture_first_keeps_errors_and_marks() {
        let flags = CaptureFlags::parse(0);
        // \K after a lookahead still reports the reset start.
        let compiled = compile(b"/(?=a)\\K/");
        let (matched, row) = single(&compiled, subject(b"ba"), 0, flags, true, false).unwrap();
        assert!(matched);
        assert_eq!(row.unwrap().get(&ArrayKey::Int(0)), Some(&Value::from("")));
        // /u subject validation runs before the match.
        let compiled = compile(b"/./u");
        let result = single(&compiled, subject(b"\xff"), 0, flags, true, false);
        assert!(matches!(result, Err(Error::Utf8)));
        let result = single(&compiled, subject("éa".as_bytes()), 1, flags, true, false);
        assert!(matches!(result, Err(Error::Utf8Offset)));
        // A (*MARK) still lands in the row.
        let compiled = compile(b"/(?:a(*:x)|b(*:y))/");
        let (matched, row) = single(&compiled, subject(b"b"), 0, flags, true, false).unwrap();
        assert!(matched);
        let row = row.unwrap();
        assert_eq!(row.get(&ArrayKey::str("MARK")), Some(&Value::from("y")));
    }

    #[test]
    fn capture_first_honours_capture_flags() {
        let compiled = compile(b"/(a)(b)?/");
        let flags = CaptureFlags::parse(256 | 512);
        let (matched, row) = single(&compiled, subject(b"a"), 0, flags, true, false).unwrap();
        assert!(matched);
        let row = row.unwrap();
        assert_eq!(row.len(), 3);
        // Without captures the scanner path still counts and retries.
        let (matched, row) = single(&compiled, subject(b"a"), 0, flags, false, true).unwrap();
        assert!(matched);
        assert!(row.is_none());
    }
}
