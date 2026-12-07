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
    ] {
        matrix.case("mb_split", vec![Value::from(pattern), Value::from(subject)]);
    }

    // All limit variants: negative, 0, 1, 2, 3, larger than match count.
    for limit in [-100, -2, -1, 0, 1, 2, 3, 10] {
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
