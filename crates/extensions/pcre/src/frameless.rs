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
    let mut scanner = Scanner::new(compiled, subject.bytes, position);
    if capture {
        let row = scanner
            .next_with_mark(|locations, mark| {
                matches::row_array(subject, locations, compiled, flags, mark)
            })
            .transpose()?;
        Ok((row.is_some(), row))
    } else {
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
