//! URL parsing and form encoding compared byte for byte with PHP.

use std::{cell::RefCell, fmt::Write};

use phera_ext_standard::Standard;
use phera_extension_api::{
    ArrayKey, PhpArray, Registry, Value,
    testing::{TestContext, call, oracle},
};

#[test]
fn url_and_query_calls_match_php() {
    let mut registry = Registry::new();
    registry.load(&Standard);
    let mut script = format!("<?php\n{}", oracle::PHP_PREAMBLE);
    let mut labels = Vec::new();
    let mut actual = Vec::new();
    let mut case = |name: &str, arguments: Vec<Value>| {
        let tag = format!("q{}", labels.len());
        let php_arguments = arguments
            .iter()
            .map(oracle::php_literal)
            .collect::<Vec<_>>();
        let parse = name == "parse_str" && arguments.len() == 2;
        if parse {
            writeln!(
                script,
                "run('{tag}', function () {{ $out = {}; $ret = parse_str({}, $out); \
                 return [$ret, $out]; }});",
                php_arguments[1], php_arguments[0]
            )
            .unwrap();
        } else {
            writeln!(
                script,
                "run('{tag}', fn () => {name}({}));",
                php_arguments.join(", ")
            )
            .unwrap();
        }
        labels.push(format!("{name}({})", php_arguments.join(", ")));
        let mut arguments = arguments;
        let reference = parse
            .then(|| phera_extension_api::value::Shared::new(RefCell::new(arguments[1].clone())));
        if let Some(reference) = &reference {
            arguments[1] = Value::Reference(reference.clone());
        }
        let mut context = TestContext::default();
        let result = call(&registry, &mut context, name, arguments).map(|value| {
            if let Some(reference) = reference {
                let mut result = PhpArray::new();
                result.push(value).unwrap();
                result.push(reference.borrow().clone()).unwrap();
                Value::from(result)
            } else {
                value
            }
        });
        actual.push(oracle::encode_case(
            &tag,
            &result,
            &context.output,
            &context.diagnostics,
        ));
    };

    for left in [
        b"".as_slice(),
        b"/",
        b"//",
        b":",
        b"x:",
        b"http://",
        b"file://",
        b"user:pass@",
        b"http://user@host:",
        b"http://[::1]:",
        b"/with\0bad\xff?",
        b"./a:",
    ] {
        for right in [
            b"".as_slice(),
            b"/a?#",
            b"?a#b?c",
            b"#",
            b"host",
            b"00",
            b"65535",
            b"65536",
            b"123456",
            b"1\0xy",
            b" 12!",
            b"-1",
            b"a:2",
            b"/C:/hello",
            b"foo@bar@host",
            b"\x01\x7f\xff",
        ] {
            let url = Value::from([left, right].concat());
            case("parse_url", vec![url.clone()]);
            for component in [-10, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, i64::MAX] {
                case("parse_url", vec![url.clone(), Value::Int(component)]);
            }
        }
    }
    for key in [
        "",
        "a",
        "01",
        "-1",
        "a b.",
        " a",
        "%09a",
        "%00a",
        "a%00b",
        "a[b]",
        "a[]",
        "a[x][y][]",
        "a[ ",
        "a[b.c]",
        "a[][",
        "a[x][",
        "..Host-x",
        "a[__Host-x]",
        "a[9223372036854775807][]",
    ] {
        for value in ["", "2=3", "%zz+", "%FF%00", "abc\0discard=yes", "x&&c=3"] {
            case(
                "parse_str",
                vec![Value::from(format!("a=0&{key}={value}")), Value::Int(9)],
            );
        }
    }
    for depth in [63, 64, 65, 129] {
        case(
            "parse_str",
            vec![
                Value::from(format!("a=1&a{}=deep&b=2", "[x]".repeat(depth))),
                Value::Null,
            ],
        );
    }
    case(
        "parse_str",
        vec![Value::from("a=1&".repeat(1001)), Value::Null],
    );

    let mut nested = PhpArray::new();
    for (key, value) in [
        (
            ArrayKey::str("a[[]+& "),
            Value::from(b"\x00\xff~+ ".as_slice()),
        ),
        (ArrayKey::int(-4), Value::Float(1e23)),
        (ArrayKey::int(0), Value::Bool(false)),
        (ArrayKey::str("skip"), Value::Null),
    ] {
        nested.insert(key, value);
    }
    let mut outer = nested.clone();
    outer.insert(ArrayKey::int(14), Value::from(nested));
    for data in [
        Value::from(PhpArray::new()),
        Value::from(outer),
        Value::Int(2),
        Value::Null,
    ] {
        for prefix in ["", "index_", "~ &\0"] {
            for separator in [Value::Null, Value::from(""), Value::from(";\0")] {
                for encoding in [1, 2, 3, 4_294_967_298, i64::MAX] {
                    case(
                        "http_build_query",
                        vec![
                            data.clone(),
                            Value::from(prefix),
                            separator.clone(),
                            Value::Int(encoding),
                        ],
                    );
                }
            }
        }
    }
    // Empty names still introduce brackets. Exercise every byte as both
    // a key and a value, including spaces, tildes and percent signs.
    let bytes: Vec<_> = (0..=u8::MAX).collect();
    let mut fields = PhpArray::new();
    fields.insert(
        ArrayKey::str(bytes.as_slice()),
        Value::from(bytes.as_slice()),
    );
    fields.insert(ArrayKey::int(i64::MIN), Value::Int(i64::MAX));
    fields.insert(ArrayKey::int(i64::MAX), Value::Int(i64::MIN));
    fields.insert(ArrayKey::interned(b"skip"), Value::Null);
    fields.insert(ArrayKey::str(""), Value::Bool(true));
    let fields = Value::from(fields);
    let mut data = PhpArray::new();
    data.insert(ArrayKey::str(""), fields.clone());
    data.insert(ArrayKey::int(-9), fields.clone());
    data.insert(ArrayKey::str("end"), Value::from("a~b + %"));
    for input in [fields, Value::from(data)] {
        for separator in [Value::Null, Value::from(""), Value::from(b"|\0".as_slice())] {
            for mode in [1, 2] {
                case(
                    "http_build_query",
                    vec![
                        input.clone(),
                        Value::from("index +"),
                        separator.clone(),
                        Value::Int(mode),
                    ],
                );
            }
        }
    }
    case("parse_url", Vec::new());
    case("parse_url", vec![Value::from(PhpArray::new())]);
    case("parse_url", vec![Value::from("x"), Value::from("port")]);
    case("parse_str", vec![Value::from("")]);
    case("parse_str", vec![Value::from(PhpArray::new()), Value::Null]);
    case("http_build_query", Vec::new());

    let Some(php) = oracle::run_php("web-basics-url", &script) else {
        eprintln!("php binary not found; skipping");
        return;
    };
    oracle::compare("URL and query functions", &labels, &php, &actual);
}

#[test]
fn query_skips_ancestors_but_visits_shared_children_again() {
    use phera_extension_api::value::Shared;

    let mut registry = Registry::new();
    registry.load(&Standard);
    // $a = ['v' => 42]; $a['self'] =& $a; $a['end'] = false;
    // Serialize the same $a before and after the stack spills.
    let cycle = Shared::new(RefCell::new(Value::Null));
    let mut child = PhpArray::new();
    child.insert(ArrayKey::str("v"), Value::Int(42));
    child.insert(ArrayKey::str("self"), Value::Reference(cycle.clone()));
    child.insert(ArrayKey::str("end"), Value::Bool(false));
    let child = Value::from(child);
    *cycle.borrow_mut() = child.clone();
    let mut branch = child.clone();
    for depth in 0..=8 {
        let mut input = PhpArray::new();
        input.insert(ArrayKey::str("a"), branch.clone());
        input.insert(ArrayKey::str("b"), child.clone());
        let result = call(
            &registry,
            &mut TestContext::default(),
            "http_build_query",
            vec![Value::from(input)],
        )
        .unwrap();
        let key = format!("a{}", "%5Bk%5D".repeat(depth));
        let expected = format!("{key}%5Bv%5D=42&{key}%5Bend%5D=0&b%5Bv%5D=42&b%5Bend%5D=0");
        assert_eq!(result.as_str_bytes(), Some(expected.as_bytes()));
        let mut parent = PhpArray::new();
        parent.insert(ArrayKey::str("k"), branch);
        branch = Value::from(parent);
    }
    *cycle.borrow_mut() = Value::Null;
}
