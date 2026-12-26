//! A string remembers whether it is ASCII, UTF-8 or neither, and the UTF-8
//! functions take short cuts on that: ASCII is sliced by byte, valid UTF-8
//! is not validated again. Each case runs three times — on a string seen
//! for the first time, on the same string once its kind is known, and on
//! an interned string — and every run must match PHP.

use phera_ext_mbstring::Mbstring;
use phera_extension_api::testing::{TestContext, call, oracle};
use phera_extension_api::{Extension, PhpString, Registry, Value};

/// The strings, by kind and around the 38-byte inline limit of `PhpString`.
fn subjects() -> Vec<Vec<u8>> {
    let mut subjects: Vec<Vec<u8>> = [
        &b""[..],
        b"a",
        b"ab",
        b"Hello World",
        b"2026-12-01T23:59:59.000000Z",
        "aéz".as_bytes(),
        "Straße ΣΑΣ σας".as_bytes(),
        "日本語テキスト".as_bytes(),
        b"\xFF",
        b"ab\xFFcd",
        b"\xC3",
        b"\xC3\xA9\xE2\x82",
        b"Hello \x80 World",
    ]
    .iter()
    .map(|subject| subject.to_vec())
    .collect();
    subjects.push(b"x".repeat(38));
    subjects.push(b"Lorem ipsum dolor sit amet, consectet".to_vec()); // 37
    subjects.push(b"Lorem ipsum dolor sit amet, consectetur".to_vec()); // 39
    subjects.push("é".repeat(40).into_bytes());
    subjects.push("aé東京😀".repeat(12).into_bytes());
    let mut long = b"long text ".repeat(100);
    long.extend_from_slice("é".as_bytes());
    subjects.push(long);
    subjects
}

/// A PHP expression for an argument.
fn literal(value: &Value) -> String {
    oracle::php_literal(value)
}

/// The calls made on `subject`, written as PHP function name and arguments.
fn calls(subject: &Value) -> Vec<(&'static str, Vec<Value>)> {
    let int = Value::Int;
    let mut calls = vec![("mb_strlen", vec![subject.clone()])];
    for start in [-50, -5, -1, 0, 1, 2, 5, 37, 38, 39, 1000] {
        for length in [
            None,
            Some(-3),
            Some(0),
            Some(1),
            Some(2),
            Some(10),
            Some(50),
        ] {
            let length = length.map_or(Value::Null, int);
            calls.push(("mb_substr", vec![subject.clone(), int(start), length]));
        }
    }
    calls.push((
        "mb_substr",
        vec![subject.clone(), int(1), int(3), Value::from("utf-8")],
    ));
    for name in ["mb_strtoupper", "mb_strtolower"] {
        calls.push((name, vec![subject.clone()]));
    }
    for length in [1, 3] {
        calls.push(("mb_str_split", vec![subject.clone(), int(length)]));
    }
    calls.push(("mb_strcut", vec![subject.clone(), int(1), int(4)]));
    for needle in ["é", "éé", "東京", "x", ""] {
        calls.push((
            "mb_substr_count",
            vec![subject.clone(), Value::from(needle)],
        ));
    }
    for name in ["mb_strpos", "mb_strrpos", "mb_stripos", "mb_strripos"] {
        for needle in ["l", "L", "o W", "é", "", "\u{FF}", "zz"] {
            for offset in [0, 2, -2, -1, 12] {
                calls.push((
                    name,
                    vec![subject.clone(), Value::from(needle), int(offset)],
                ));
            }
        }
    }
    for name in ["mb_strstr", "mb_stristr", "mb_strrchr", "mb_strrichr"] {
        for before in [false, true] {
            calls.push((
                name,
                vec![subject.clone(), Value::from("L"), Value::Bool(before)],
            ));
        }
    }
    calls
}

#[test]
fn known_ascii_and_utf8_give_what_php_gives() {
    let mut registry = Registry::new();
    Mbstring.register(&mut registry);

    let mut script = format!("<?php\n{}\n", oracle::PHP_PREAMBLE);
    let mut rust = Vec::new();
    let mut labels = Vec::new();
    for bytes in subjects() {
        // The same dynamic string for the first two runs: the first finds
        // its kind, the second uses what the first found.
        let dynamic = Value::String(PhpString::from(bytes.clone()));
        let runs = [
            ("fresh", dynamic.clone()),
            ("known", dynamic),
            ("interned", Value::interned(&bytes)),
        ];
        for (run, subject) in runs {
            for (index, (name, arguments)) in calls(&subject).into_iter().enumerate() {
                let tag = format!("{run}{index}");
                let php_arguments: Vec<String> = arguments.iter().map(literal).collect();
                script.push_str(&format!(
                    "run('{tag}', fn() => {name}({}));\n",
                    php_arguments.join(", ")
                ));
                let mut ctx = TestContext::default();
                let result = call(&registry, &mut ctx, name, arguments);
                rust.push(oracle::encode_case(
                    &tag,
                    &result,
                    &ctx.output,
                    &ctx.diagnostics,
                ));
                labels.push(format!("{name}({})", php_arguments.join(", ")));
            }
        }
    }
    let Some(php) = oracle::run_php("mbstring-known-text", &script) else {
        return;
    };
    oracle::compare("mbstring on strings of known kind", &labels, &php, &rust);
}
