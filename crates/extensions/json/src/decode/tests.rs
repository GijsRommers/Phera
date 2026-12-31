//! Object-mode decoding against PHP. The parser is called directly with a
//! factory that makes test stdClass objects, because the test context of
//! the extension API has no real classes.
use super::parser::parse;
use crate::flags::DecodeFlags;
use phera_extension_api::testing::oracle;
use phera_extension_api::value::ClassHandle;
use phera_extension_api::value::Shared;
use phera_extension_api::{Object, PhpArray, Value};
use std::{any::Any, rc::Rc};

struct StandardClass;
impl ClassHandle for StandardClass {
    fn name(&self) -> &str {
        "stdClass"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn factory(properties: PhpArray) -> Value {
    let object = Object::new(1, Rc::new(StandardClass));
    for (key, value) in properties.iter() {
        object.set(key, value.clone());
    }
    Value::Object(Shared::new(object))
}

#[test]
fn object_parser_matches_php() {
    // The preamble's enc() casts an object to an array, which in PHP turns
    // the property "0" into the key 0, while the Rust side encodes property
    // names as stored. A foreach over the object shows them as stored.
    let mut script = format!(
        "<?php\n{}",
        oracle::PHP_PREAMBLE.replace("foreach ((array) $v as", "foreach ($v as")
    );
    let mut labels = Vec::new();
    let mut rust = Vec::new();
    for document in [
        "{}",
        "{\"\":1,\"0\":2,\"-0\":3,\"01\":4}",
        "{\"a\":{},\"b\":[{},{}],\"a\":2}",
        "{\"\\u0000\":1}",
        "{\"\\u0000\":}",
        "{\"\\u0000\":[[]]}",
        "[{}]",
        "[-0,999999999999999999,-999999999999999999,1000000000000000000]",
        "[9223372036854775807,-9223372036854775808,9223372036854775808]",
        "[1234567890123456789012345e-24,-0.0,1.25]",
        r#"[{"a":1,"b":2}, {"\u0061":3,"b":[{"x":4},{"x":5}]},{"a":6,"b":7}]"#,
        r#"[{"a":1,"b":2},{"a":3},{"b":4}]"#,
        r#"[{"a":1,"b":2},{"a":3,"a":4,"b":5}]"#,
        r#"[{"a":1},{"a":2,"a":3},{"a":4}]"#,
        r#"[{"a":1},{"a":2,"\u0000":[]}]"#,
        r#"[{"a":1},{"a":2,"\u0000":}]"#,
        r#"[{"0":"a","01":"b"},{"0":"c","01":"d"}]"#,
        r#"[{"a":1},{"a":2},{},null,{"a":3}]"#,
        r#"[{"a":1},{"a":2,"b":3},{"a":4}]"#,
        "{\"é\":\"😀\"}",
    ] {
        for depth in 1..=5 {
            for associative in [false, true] {
                let expression = format!(
                    "json_decode({}, {}, {depth})",
                    oracle::php_literal(&Value::from(document)),
                    if associative { "true" } else { "false" }
                );
                script.push_str(&format!(
                    "run('case',fn()=> [{expression},json_last_error()]);\n"
                ));
                let flags = DecodeFlags {
                    associative,
                    ..DecodeFlags::default()
                };
                let result = parse(document.as_bytes(), depth, flags, Some(&mut factory));
                let code = result.as_ref().err().map_or(0, |error| *error as i64);
                let mut values = PhpArray::new();
                values.push(result.unwrap_or(Value::Null)).unwrap();
                values.push(Value::Int(code)).unwrap();
                rust.push(format!("case={}", oracle::encode(&Value::from(values))));
                labels.push(expression);
            }
        }
    }
    let php = oracle::run_php("json-objects", &script).unwrap();
    oracle::compare("object parser", &labels, &php, &rust);
}
