//! UTF-8 only. Resolve the request encoding before dispatching. A missing
//! case result means reuse the input. Invalid bytes honor the request substitute.
pub use crate::{
    codec::Substitute,
    search::mb_strpos_utf8,
    text::{mb_strlen_utf8, mb_substr_utf8},
};
use crate::{
    state::Settings,
    unicode::{self, Case},
};
use phera_extension_api::PhpString;

pub(crate) fn substitute(ctx: &mut dyn phera_extension_api::NativeEnv) -> Substitute {
    ctx.state()
        .slot::<Settings>()
        .map(|s| s.substitute.clone())
        .unwrap_or_default()
}

pub fn mb_check_encoding_utf8(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok()
}

/// None requires conversion with the configured replacement character.
pub fn mb_convert_encoding_utf8(bytes: &[u8]) -> Option<&[u8]> {
    mb_check_encoding_utf8(bytes).then_some(bytes)
}

pub fn mb_strtoupper_utf8(bytes: &[u8], substitute: &Substitute) -> Option<PhpString> {
    case(bytes, substitute, Case::Upper)
}

pub fn mb_strtolower_utf8(bytes: &[u8], substitute: &Substitute) -> Option<PhpString> {
    case(bytes, substitute, Case::Lower)
}

fn case(bytes: &[u8], substitute: &Substitute, case: Case) -> Option<PhpString> {
    if bytes.is_ascii() {
        let upper = case == Case::Upper;
        let changes = if upper {
            u8::is_ascii_lowercase
        } else {
            u8::is_ascii_uppercase
        };
        return bytes
            .iter()
            .any(changes)
            .then(|| PhpString::from_ascii_case(bytes, upper));
    }
    Some(PhpString::from(unicode::case_utf8(bytes, case, substitute)))
}
