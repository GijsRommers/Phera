//! PHP 8.5 differential calls exercise returns, references, errors and callback match shapes.

mod support;
use phera_extension_api::{ArrayKey, PhpArray, Value};
use support::{Matrix, list, patterns, reference, subjects};

#[test]
fn matching_matrix() {
    let mut matrix = Matrix::new();
    let patterns = patterns();
    let mut unique = patterns.clone();
    unique.sort_unstable();
    unique.dedup();
    assert!(unique.len() >= 150);
    println!(
        "Pattern corpus: {} entries, {} distinct",
        patterns.len(),
        unique.len()
    );
    for pattern in patterns {
        for subject in subjects() {
            // Without /u, PHP skips UTF checks for (*UTF). Malformed input is undefined
            // in PCRE2, and the safe API deliberately does not reproduce that path.
            if pattern.contains("(*UTF)") && std::str::from_utf8(&subject).is_err() {
                continue;
            }
            matrix.case(
                "preg_match",
                vec![Value::from(pattern), Value::from(subject.clone())],
            );
            for flags in [0, 256, 512, 768] {
                matrix.case(
                    "preg_match",
                    vec![
                        Value::from(pattern),
                        Value::from(subject.clone()),
                        reference(),
                        Value::Int(flags),
                    ],
                );
                for order in [1, 2] {
                    matrix.case(
                        "preg_match_all",
                        vec![
                            Value::from(pattern),
                            Value::from(subject.clone()),
                            reference(),
                            Value::Int(flags | order),
                        ],
                    );
                }
            }
        }
    }
    matrix.compare("matching matrix");
}

#[test]
fn replacement_split_grep_matrix() {
    let mut matrix = Matrix::new();
    for pattern in patterns() {
        for subject in subjects().into_iter().step_by(3) {
            if pattern.contains("(*UTF)") && std::str::from_utf8(&subject).is_err() {
                continue;
            }
            for limit in [-1, 0, 1, 2, -2] {
                matrix.case(
                    "preg_replace",
                    vec![
                        Value::from(pattern),
                        Value::from("<$1:$0>"),
                        Value::from(subject.clone()),
                        Value::Int(limit),
                        reference(),
                    ],
                );
                matrix.case(
                    "preg_filter",
                    vec![
                        Value::from(pattern),
                        Value::from("x"),
                        Value::from(subject.clone()),
                        Value::Int(limit),
                        reference(),
                    ],
                );
                for flags in [0, 1, 2, 3, 4, 5, 6, 7] {
                    matrix.case(
                        "preg_split",
                        vec![
                            Value::from(pattern),
                            Value::from(subject.clone()),
                            Value::Int(limit),
                            Value::Int(flags),
                        ],
                    );
                }
            }
            for flags in [0, 1, -1, 2] {
                matrix.case(
                    "preg_grep",
                    vec![
                        Value::from(pattern),
                        list([Value::from(subject.clone()), Value::Int(123), Value::Null]),
                        Value::Int(flags),
                    ],
                );
            }
        }
    }
    matrix.compare("replacement split grep matrix");
}

#[test]
fn edges_and_arrays() {
    let mut matrix = Matrix::new();
    for pattern in [
        "/a/",
        "/(a)(b)?/",
        "//u",
        "/(?<x>a)|(?<x>b)/J",
        "/(/",
        "/(*UTF)./",
        "/^a/",
        "/^\\d+$/",
        "/\\Aa(?<x>b)/",
        "/^a/m",
        "/^a|b/",
    ] {
        for subject in [b"ab".as_slice(), "éa".as_bytes(), b"\xffa"] {
            for offset in [i64::MIN, -99, -2, -1, 0, 1, 2, 3, 99, i64::MAX] {
                if pattern.contains("(*UTF)") {
                    let position = if offset < 0 {
                        subject.len().saturating_sub(offset.unsigned_abs() as usize)
                    } else {
                        offset as usize
                    };
                    if std::str::from_utf8(subject).is_err()
                        || subject
                            .get(position)
                            .is_some_and(|byte| byte & 0xc0 == 0x80)
                    {
                        continue;
                    }
                }
                for flags in [0, 1, 2, 3, 255, 256, 512, 768, 1024, -1] {
                    for name in ["preg_match", "preg_match_all"] {
                        matrix.case(
                            name,
                            vec![
                                Value::from(pattern),
                                Value::from(subject.to_vec()),
                                reference(),
                                Value::Int(flags),
                                Value::Int(offset),
                            ],
                        );
                    }
                }
            }
        }
    }
    for replacement in [
        "$0", "$1", "${1}", "\\1", "$12", "$123", "${123}", "${12}", "\\12", "\\123", "\\$1",
        "\\\\1", "$$1", "\\x", "$x", "\\\\$1", "${0}", "$99",
    ] {
        for pattern in ["/(a)(b)?/", "/(a)|(b)/", "//"] {
            matrix.case(
                "preg_replace",
                vec![
                    Value::from(pattern),
                    Value::from(replacement),
                    Value::from("abc"),
                    Value::Int(-1),
                    reference(),
                ],
            );
        }
    }
    let keyed = Value::from(
        [
            (ArrayKey::str("first"), Value::from("abc")),
            (ArrayKey::Int(10), Value::from("b")),
            (ArrayKey::str("bad"), Value::from(vec![0xff])),
        ]
        .into_iter()
        .collect::<PhpArray>(),
    );
    for pattern in [
        Value::from("/a/"),
        list([Value::from("/a/"), Value::from("/b/")]),
        list([]),
        list([Value::from("/a/"), Value::from("/(/"), Value::from("/b/")]),
    ] {
        for replacement in [
            Value::from("b"),
            list([Value::from("b"), Value::from("c")]),
            list([]),
        ] {
            for subject in [Value::from("ab"), keyed.clone(), list([])] {
                for name in ["preg_replace", "preg_filter"] {
                    matrix.case(
                        name,
                        vec![
                            pattern.clone(),
                            replacement.clone(),
                            subject.clone(),
                            Value::Int(-1),
                            reference(),
                        ],
                    );
                }
            }
        }
    }
    for delimiter in [
        Value::Null,
        Value::from("/"),
        Value::from("ab"),
        Value::from(""),
        Value::from("\0"),
    ] {
        matrix.case(
            "preg_quote",
            vec![Value::from((0..=255).collect::<Vec<u8>>()), delimiter],
        );
    }
    for pattern in ["/^a+$/", "/a{99999}/", "/b/", "/a$/", "/(?<x>a+)/"] {
        let subject = Value::from("a".repeat(100_000));
        matrix.case(
            "preg_match",
            vec![Value::from(pattern), subject.clone(), reference()],
        );
        matrix.case(
            "preg_replace",
            vec![
                Value::from(pattern),
                Value::from("b"),
                subject.clone(),
                Value::Int(1),
                reference(),
            ],
        );
        matrix.case(
            "preg_split",
            vec![Value::from(pattern), subject, Value::Int(2)],
        );
    }
    matrix.compare("edges and arrays");
}

#[test]
fn callbacks_matrix() {
    let mut matrix = Matrix::new();
    for pattern in [
        "/a/",
        "/(a)(b)?/",
        "/(?<x>a)|(?<x>b)/J",
        "//",
        "/(?:|a)/",
        "/x*/",
        "/./u",
        "/(/",
    ] {
        for subject in subjects().into_iter().step_by(3) {
            for callback in [
                "upper",
                "reverse",
                "length",
                "inspect",
                "null_result",
                "array_result",
                "fail",
            ] {
                for flags in [0, 256, 512, 768, -1] {
                    matrix.case(
                        "preg_replace_callback",
                        vec![
                            Value::from(pattern),
                            Value::from(callback),
                            Value::from(subject.clone()),
                            Value::Int(-1),
                            reference(),
                            Value::Int(flags),
                        ],
                    );
                    let patterns = [(ArrayKey::str(pattern), Value::from(callback))]
                        .into_iter()
                        .collect::<PhpArray>();
                    matrix.case(
                        "preg_replace_callback_array",
                        vec![
                            Value::from(patterns),
                            Value::from(subject.clone()),
                            Value::Int(2),
                            reference(),
                            Value::Int(flags),
                        ],
                    );
                }
            }
        }
    }
    matrix.compare("callbacks matrix");
}

#[test]
fn catastrophic_pattern_is_bounded() {
    let mut matrix = Matrix::new();
    let start = std::time::Instant::now();
    matrix.case(
        "preg_match",
        vec![
            Value::from("/(a+)+$/"),
            Value::from(format!("{}b", "a".repeat(30))),
            reference(),
        ],
    );
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
    for pattern in [
        "/(*LIMIT_MATCH=2000000)(a+)+$/",
        "/(*LIMIT_MATCH=100)(a+)+$/",
        "/(*NO_JIT)(a+)+$/",
        "/(?:|(a+)+$)/",
    ] {
        matrix.case(
            "preg_match",
            vec![
                Value::from(pattern),
                Value::from(format!("{}b", "a".repeat(30))),
            ],
        );
        matrix.case(
            "preg_match",
            vec![
                Value::from(pattern),
                Value::from(format!("{}b", "a".repeat(30))),
                reference(),
            ],
        );
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
    matrix.compare("catastrophic pattern");
}

#[test]
fn binary_scoped_and_callback_edges() {
    let mut matrix = Matrix::new();
    support::edge_cases(&mut matrix);
    matrix.compare("binary scoped callback edges");
}

#[test]
fn split_and_replace_greedy_classes() {
    let mut matrix = Matrix::new();
    for pattern in [
        r"/\s+/",
        r"/[\s,]+/",
        r"/[^,;\s]+/",
        r"/[A-Z\s0-9]+/",
        r"/[a-z]+/u",
        r"/[\s,]+/u",
        r"/\s+/u",
        r"/\W+/u",
        r"/\d+/u",
        // General matcher: captures, unsupported escapes and modifiers.
        r"/([\s,]+)/",
        r"/[\\s]+/",
        r"/[\s\x20]+/",
        r"/[\s,]+/A",
        r"/[\s,]+/U",
        r"/[\s,a]+/i",
    ] {
        for subject in [
            b"".as_slice(),
            b"nothing",
            b" ,\t \n,",
            b"\0A, ,\tB;\nC,,0 9\r\nD\x0b\x0c ",
            b"\\ss, 12, 34",
            "A\u{a0}B\u{2003}C café ١२".as_bytes(),
            b"\xffa ,b\xc3",
        ] {
            for limit in [-2, -1, 0, 1, 2, 3, 10] {
                for flags in 0..=7 {
                    matrix.case(
                        "preg_split",
                        vec![
                            Value::from(pattern),
                            Value::from(subject),
                            Value::Int(limit),
                            Value::Int(flags),
                        ],
                    );
                }
                matrix.case(
                    "preg_replace",
                    vec![
                        Value::from(pattern),
                        Value::from("<$0>"),
                        Value::from(subject),
                        Value::Int(limit),
                        reference(),
                    ],
                );
            }
        }
    }
    matrix.compare("split and replace greedy classes");
}

#[test]
fn literal_replacements_over_byte_runs() {
    let mut matrix = Matrix::new();
    let bytes = Value::from((0..=255u8).collect::<Vec<_>>());
    for pattern in [
        r"/\d+/",
        r"/\D+/",
        r"/\w+/",
        r"/\W+/",
        r"/\s+/",
        r"/\S+/",
        "/[0-9A-Za-z_]+/",
        "/[^a-f0-9]+/",
        "/[a-cX-Z]+/",
        "/[+-9]+/",
        // These require the ordinary matcher.
        "/[a-z]+/U",
        "/[a-z]+/A",
        "/[a-z]+/i",
        "/[a-z]+/u",
        "/[a-z]+?/",
        "/[[:space:]]+/",
        "/[a-z]+[A-Z]+/",
        r"/[\x1f-\x80]+/",
        "/[^]]+/",
    ] {
        for replacement in ["", "x", "a\0b", "($0)", r"\$0"] {
            for limit in [-1, 0, 1, 2] {
                for function in ["preg_replace", "preg_filter"] {
                    matrix.case(
                        function,
                        vec![
                            Value::from(pattern),
                            Value::from(replacement),
                            bytes.clone(),
                            Value::Int(limit),
                            reference(),
                        ],
                    );
                }
            }
        }
    }
    matrix.compare("literal replacements over byte runs");
}

#[test]
fn anchored_literals_and_alternatives() {
    let mut matrix = Matrix::new();
    for pattern in [
        "/^ab/",
        "/^ab$/",
        "/^ab$/D",
        r"/\Aab\z/",
        "/^(ab|a)/",
        "/^(a|ab)/",
        "/^(a|ab)$/",
        "/^(?:a|ab)$/",
        "/^(x|ab|a|AB|xw)/",
        r"/\A(a|ab)\z/",
        "/^a b$/",
        // An anchor on only one branch, an empty alternative, metacharacters
        // and modes that change the meaning of an anchor or group.
        "/^ab|cd$/",
        "/^(a|)$/",
        "/^a.b$/",
        r"/^a\|b$/",
        "/^ab$/m",
        "/^ab$/i",
        "/^ab$/u",
        "/^(ab)$/n",
        "/^a b$/x",
        "/ab/A",
        "/^(?<word>ab)$/",
    ] {
        for subject in [
            "", "a", "ab", "abc", "ab\n", "ab\r\n", "ab\n\n", "x\nab", "AB", "xcd", "a|b", "a b",
            "a\0b",
        ] {
            matrix.case(
                "preg_match",
                vec![Value::from(pattern), Value::from(subject)],
            );
            for offset in [0, 1, -1, -5] {
                for flags in [0, 256, 512, 768] {
                    matrix.case(
                        "preg_match",
                        vec![
                            Value::from(pattern),
                            Value::from(subject),
                            reference(),
                            Value::Int(flags),
                            Value::Int(offset),
                        ],
                    );
                }
            }
        }
    }
    matrix.compare("anchored literals and alternatives");
}

#[test]
fn single_digits_and_repeated_bytes() {
    let mut matrix = Matrix::new();
    for pattern in [
        r"/\d/",
        r"/\D/",
        r"/\d/u",
        r"/\D/u",
        r"/[\t]+/",
        r"/[\r\n\t ]+/",
        r"/[A-F\t\s]/",
        r"/[\f\r]+/",
        r"/\n+/",
        r"/ +/u",
        r"#/+#",
        r"/\/+/",
        r"/\++/",
        r"/\\+/",
        r"/\-+/",
        r"/,{2,}/",
        r"/x{3,}/",
        r"/x{01,}/",
        r"/\t{2,}/",
        r"/[^\r\n]+/u",
        // Other single classes, quantifiers, escapes, options and captures.
        r"/\w/",
        r"/[0-9]/",
        r"/[^a-c]/",
        r"/x{0,}/",
        r"/x{2,3}/",
        r"/x+?/",
        r"/x+/U",
        r"/x+/A",
        r"/x+/i",
        r"/ x+/x",
        r"/(x)+/",
        r"/\v+/",
        r"/[\v]/",
        r"/\R+/",
        r"/.+/",
        r"/[[:alpha:]]/",
        r"/[\x09-\x20]/",
    ] {
        for subject in [
            b"".as_slice(),
            b"x xx xxx xxxx,12,,,34,,5, X",
            b"\0A, ,\t\tB;\n\nC,,0 9\r\nD\x0b\x0c ///++--\\\\",
            "x  café ١२\u{2028}x".as_bytes(),
            b"\xffx , x\x80\xc3",
        ] {
            for limit in [-1, 0, 1, 3] {
                for flags in [0, 1, 4, 7] {
                    matrix.case(
                        "preg_split",
                        vec![
                            Value::from(pattern),
                            Value::from(subject),
                            Value::Int(limit),
                            Value::Int(flags),
                        ],
                    );
                }
                for (function, template) in [
                    ("preg_replace", ""),
                    ("preg_replace", r"<$0:\1:${0}>"),
                    ("preg_filter", "ok"),
                ] {
                    matrix.case(
                        function,
                        vec![
                            Value::from(pattern),
                            Value::from(template),
                            Value::from(subject),
                            Value::Int(limit),
                            reference(),
                        ],
                    );
                }
            }
        }
    }
    matrix.compare("single digits and repeated bytes");
}
