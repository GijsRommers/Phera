//! PHP's C locale. The caller emits the non-string deprecation before check_int.

macro_rules! classes {
    ($($id:ident $(= $start:literal)? => $name:ident: $test:expr),+ $(,)?) => {
        /// Shared byte IDs 80–90, following reflection and preceding hash.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        #[repr(u8)]
        pub enum FramelessId {
            $(#[doc = concat!("`", stringify!($name), "(&[u8]) -> bool`")]
            $id $(= $start)?),+
        }

        pub(super) const FUNCTIONS: &[(&str, phera_extension_api::SyncFn)] = &[
            $((stringify!($name), |context, args| {
                super::check(context, args, stringify!($name), $name)
            })),+
        ];

        impl FramelessId {
            const fn mask(self) -> u16 {
                1 << (self as u8 - Self::CtypeAlnum as u8)
            }
        }

        // All eleven membership bits fit in one load, even for binary input.
        const TABLE: [u16; 256] = {
            let mut table = [0; 256];
            let mut i = 0;
            while i < 128 {
                let b = i as u8;
                $(if ($test)(&b) { table[i] |= FramelessId::$id.mask(); })+
                i += 1;
            }
            table
        };

        $(pub fn $name(bytes: &[u8]) -> bool {
            !bytes.is_empty() && bytes.iter().all(|&b| TABLE[b as usize] & (FramelessId::$id.mask()) != 0)
        })+
    };
}

const fn space(b: &u8) -> bool {
    matches!(*b, 9..=13 | 32)
}
const fn printable(b: &u8) -> bool {
    matches!(*b, 32..=126)
}

classes! {
    CtypeAlnum = 80 => ctype_alnum: u8::is_ascii_alphanumeric,
    CtypeAlpha => ctype_alpha: u8::is_ascii_alphabetic,
    CtypeCntrl => ctype_cntrl: u8::is_ascii_control,
    CtypeDigit => ctype_digit: u8::is_ascii_digit,
    CtypeGraph => ctype_graph: u8::is_ascii_graphic,
    CtypeLower => ctype_lower: u8::is_ascii_lowercase,
    CtypePrint => ctype_print: printable,
    CtypePunct => ctype_punct: u8::is_ascii_punctuation,
    CtypeSpace => ctype_space: space,
    CtypeUpper => ctype_upper: u8::is_ascii_uppercase,
    CtypeXdigit => ctype_xdigit: u8::is_ascii_hexdigit,
}

/// Every class containing one decimal digit contains all ten.
pub fn check_int(value: i64, class: fn(&[u8]) -> bool) -> bool {
    match value {
        -128..=255 => class(&[value as u8]),
        256.. => class(b"0"),
        _ => class(b"-0"),
    }
}
