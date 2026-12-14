//! `mb_split()` compared against real PHP 8.5 across ASCII, UTF-8, Laravel
//! patterns, limits, zero-length matches, invalid bytes, and `mb_regex_encoding`.

mod support;

use phera_ext_mbstring::Mbstring;
use phera_extension_api::testing::{TestContext, call};
use phera_extension_api::{Extension, Registry, Value};
use support::Matrix;

#[test]
fn mb_split_matches_php() {
    let mut matrix = Matrix::new();

    // Basic whitespace & Laravel Str patterns (Str::studly, Str::headline,
    // Str::initials, Str::apa, Str::ucsplit, Str::words).
    for (pattern, subject) in [
        (r"\s+", "foo  bar\tbaz\nqux"),
        (r"\s+", "  leading  and  trailing  "),
        (r"\s+", "single"),
        (r"\s+", ""),
        (r"\s+", "hello\u{00A0}world\u{3000}php"),
        (r"[[:space:]]+", "  a  b  "),
        (r"(?=\p{Lu})", "fooBarBaz"),
        (r"(?<!^)(?=[A-Z])", "FooBarBaz"),
        (r"[\p{L}]+", "123abc456日本語789"),
        (",", "a,b,,c,"),
        (",", ""),
        ("-", "a-b-c"),
        ("é", "aébéc"),
        ("日", "a日b日c"),
        ("😀", "x😀y😀z"),
        ("", "abc"),
        ("", "aé日😀b"),
        ("", ""),
        ("a*", "abaa"),
        ("a*", "aabaa"),
        ("a*", "b"),
        ("a*", "bb"),
        ("a*", "aa"),
        ("a*", "x"),
        ("a*", "xa"),
        ("a*", "xax"),
        ("a*", "xba"),
        ("a*", "axa"),
        ("a*", "axxa"),
        ("b*", "aba"),
        ("b*", "abba"),
        ("(?=b)", "abbc"),
        ("(?=b)", "abbcb"),
        ("(?=b)", "abbbcb"),
        ("(?=b)", "b"),
        ("(?=b)", "ab"),
        ("(?=b)", "bab"),
        ("(?=b)", "bbab"),
        (".", "ab"),
        (".", "a\nb"),
        (".+", "a\nb"),
        ("^", "a\nb\nc"),
        ("^a", "a\na"),
        ("a$", "a\na"),
        ("a$", "a\n"),
        ("a$", "a\nb"),
        ("A", "aAa"),
        (r"\n", "a\nb\rc\r\nd"),
        (r"\w+", "foo bar"),
        (r"\d+", "abc１２٣ü"),
        (r"[[:digit:]]+", "abc１２٣ü"),
        (r"[[:alpha:]]+", "ü34日本語😀"),
        (r"(.)\1", "fooöö日日本"),
        (r"(?<letter>.)\k<letter>", "fooöö日日本"),
        (r"foo|bar", "afoobbarc"),
        (r"ü{1,2}", "aüüüb"),
        (r"ü{2,1}", "aüüüb"),
        (r"a**", "abaaa"),
        (r"\h+", "ab09 xyz"),
        (r"\v+", "a\u{b}b\nc"),
        (r"(?m)^a", "a\na"),
        (r"(?-m:.)", "a\na"),
        (r"\s+", "a\u{2003}b\u{2028}c"),
        (r"/a/", "a/a/b"),
    ] {
        matrix.case("mb_split", vec![Value::from(pattern), Value::from(subject)]);
    }

    // All limit variants: negative, 0, 1, 2, 3, larger than match count.
    for limit in [i64::MIN, -100, -2, -1, 0, 1, 2, 3, 10, i64::MAX] {
        matrix.case(
            "mb_split",
            vec![
                Value::from(r"\s+"),
                Value::from("foo  bar baz"),
                Value::Int(limit),
            ],
        );
        matrix.case(
            "mb_split",
            vec![Value::from(","), Value::from(""), Value::Int(limit)],
        );
        matrix.case(
            "mb_split",
            vec![Value::from("a*"), Value::from("xba"), Value::Int(limit)],
        );
        matrix.case(
            "mb_split",
            vec![
                Value::from("(?=b)"),
                Value::from("abbbcb"),
                Value::Int(limit),
            ],
        );
    }

    // Embedded NUL bytes in both subject and pattern.
    matrix.case(
        "mb_split",
        vec![Value::from(","), Value::from(b"a\0,b\0c".as_slice())],
    );
    matrix.case(
        "mb_split",
        vec![
            Value::from(b"\0".as_slice()),
            Value::from(b"a\0b\0c".as_slice()),
        ],
    );

    // Invalid UTF-8 in subject or pattern returns false with no warning, even
    // when limit is 0 or 1.
    for limit in [-1, 0, 1] {
        matrix.case(
            "mb_split",
            vec![
                Value::from(","),
                Value::from(b"a\xFF,b".as_slice()),
                Value::Int(limit),
            ],
        );
        matrix.case(
            "mb_split",
            vec![
                Value::from(b"\xFF".as_slice()),
                Value::from(b"a\xFFb".as_slice()),
                Value::Int(limit),
            ],
        );
    }

    // Non-UTF-8 encodings via mb_regex_encoding().
    matrix.case("mb_regex_encoding", vec![Value::from("ISO-8859-1")]);
    matrix.case(
        "mb_split",
        vec![
            Value::from(b"\xE9".as_slice()),
            Value::from(b"a\xE9b\xE9c".as_slice()),
        ],
    );
    matrix.case("mb_split", vec![Value::from(r"\s+"), Value::from("a b\tc")]);
    matrix.case(
        "mb_split",
        vec![Value::from(r"\w+"), Value::from(b"a\xE9 b".as_slice())],
    );

    matrix.case("mb_regex_encoding", vec![Value::from("SJIS")]);
    matrix.case(
        "mb_split",
        vec![
            Value::from(","),
            Value::from(b"\x82\xA0,\x82\xA2".as_slice()),
        ],
    );
    // 0x82 0x4F is a single Shift_JIS character whose trail byte is 0x4F ('O').
    matrix.case(
        "mb_split",
        vec![
            Value::from("O"),
            Value::from(b"\x82\x4FO\x82\x4F".as_slice()),
        ],
    );
    matrix.case(
        "mb_split",
        vec![
            Value::from(b"\x82\xA0".as_slice()),
            Value::from(b"x\x82\xA0y\x82\xA0z".as_slice()),
        ],
    );

    matrix.case("mb_regex_encoding", vec![Value::from("UTF-16BE")]);
    matrix.case(
        "mb_split",
        vec![
            Value::from(b"\x00,".as_slice()),
            Value::from(b"\x00a\x00,\x00b".as_slice()),
        ],
    );

    for name in ["UTF-16BE", "UTF-16LE", "UTF-32BE", "UTF-32LE"] {
        matrix.case("mb_regex_encoding", vec![Value::from(name)]);
        let encode = |text: &str| -> Vec<u8> {
            match name {
                "UTF-16BE" => text.encode_utf16().flat_map(u16::to_be_bytes).collect(),
                "UTF-16LE" => text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
                "UTF-32BE" => text
                    .chars()
                    .map(u32::from)
                    .flat_map(u32::to_be_bytes)
                    .collect(),
                _ => text
                    .chars()
                    .map(u32::from)
                    .flat_map(u32::to_le_bytes)
                    .collect(),
            }
        };
        matrix.case(
            "mb_split",
            vec![Value::from(encode(",")), Value::from(encode("😀,ü,日本語"))],
        );
    }

    matrix.case("mb_regex_encoding", vec![Value::from("ASCII")]);
    matrix.case(
        "mb_split",
        vec![Value::from(","), Value::from(b"a\x80,b".as_slice())],
    );
    matrix.case("mb_split", vec![Value::from(","), Value::from("a,b,c")]);

    // Reset back to UTF-8.
    matrix.case("mb_regex_encoding", vec![Value::from("UTF-8")]);
    matrix.case(
        "mb_split",
        vec![Value::from(r"\s+"), Value::from("one two")],
    );

    matrix.compare("mb_split");
}

#[test]
fn mb_split_invalid_pattern_warns_and_returns_false() {
    let mut registry = Registry::new();
    Mbstring.register(&mut registry);

    for (pattern, limit) in [("(", -1), ("(", 0), ("(", 1), ("[", -1)] {
        let mut ctx = TestContext::default();
        let result = call(
            &registry,
            &mut ctx,
            "mb_split",
            vec![Value::from(pattern), Value::from("abc"), Value::Int(limit)],
        )
        .unwrap();
        assert_eq!(result, Value::Bool(false));
        assert_eq!(ctx.diagnostics.entries.len(), 1);
        assert!(
            ctx.diagnostics.entries[0]
                .1
                .starts_with("mb_split(): mbregex compile err:"),
            "unexpected warning: {}",
            ctx.diagnostics.entries[0].1
        );
    }
}

#[test]
fn mb_regex_encoding_is_request_local() {
    let mut registry = Registry::new();
    Mbstring.register(&mut registry);
    let mut first = TestContext::default();
    let mut second = TestContext::default();

    assert_eq!(
        call(
            &registry,
            &mut first,
            "mb_regex_encoding",
            vec![Value::from("ISO-8859-1")]
        )
        .unwrap(),
        Value::Bool(true)
    );
    assert_eq!(
        call(&registry, &mut first, "mb_regex_encoding", vec![]).unwrap(),
        Value::from("ISO-8859-1")
    );
    assert_eq!(
        call(&registry, &mut second, "mb_regex_encoding", vec![]).unwrap(),
        Value::from("UTF-8")
    );
}

#[test]
fn mb_split_diagnostics_match_php() {
    let mut m = Matrix::new();
    for pattern in [
        "(",
        "[",
        "[a",
        "[]",
        ")",
        "*",
        "+",
        "?",
        "{3}",
        "a{100001}",
        "[z-a]",
        "[[:bad:]]",
        "(?",
        "(?z)",
        "(?s)",
        r"\C",
        r"\p{Bogus}",
        r"\1",
        "\\",
    ] {
        for limit in [-1, 0, 1] {
            m.case(
                "mb_split",
                vec![Value::from(pattern), Value::from("abc"), Value::Int(limit)],
            );
        }
    }
    for (pattern, subject) in [
        ("$", "abc"),
        ("$", "abc\n"),
        ("$", ""),
        ("(?<=c)", "abc"),
        (r"\b", "abc"),
        (r"\z", "abc"),
        ("(?=$)", "a"),
        ("a|$", "a"),
    ] {
        m.case("mb_split", vec![Value::from(pattern), Value::from(subject)]);
    }
    for encoding in ["UTF-8", "ASCII", "UTF-16BE", "UTF-32LE"] {
        m.case("mb_regex_encoding", vec![Value::from(encoding)]);
        for subject in [b"".as_slice(), b"\xff"] {
            m.case(
                "mb_split",
                vec![Value::from(b"\xff".as_slice()), Value::from(subject)],
            );
        }
    }
    m.compare("mb-split-diagnostics");
}

#[test]
fn mb_regex_state_matches_php() {
    let mut m = Matrix::new();
    for name in [
        "UTF-16BE",
        "UTF-16",
        "UTF-32",
        "UTF-32BE",
        "UTF-32LE",
        "UCS-4BE",
        "ISO8859-1",
        "latin1",
        "US_ASCII",
        "US-ASCII",
        "ISO646",
        "UJIS",
        "GB-2312",
        "KOI-8R",
        "CP932",
        "EUCJP-WIN",
        "BIG5",
        "GB2312",
        "KOI8-R",
        "Windows-1252",
        "8bit",
        "ISO-2022-JP",
        "UTF8",
    ] {
        m.case("mb_regex_encoding", vec![Value::from(name)]);
        m.case("mb_regex_encoding", vec![]);
    }
    for option in ["", "i", "s", "m", "ism", "x", "n", "pr", "q", "r"] {
        m.case("mb_regex_set_options", vec![Value::from(option)]);
        m.case("mb_regex_set_options", vec![]);
        for pattern in ["^", ".", "a", "a b", "(?=b)"] {
            m.case(
                "mb_split",
                vec![Value::from(pattern), Value::from("Ab\nabc")],
            );
        }
    }
    m.compare("mb-regex-state");
}
