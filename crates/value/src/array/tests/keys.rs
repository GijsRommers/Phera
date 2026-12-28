//! `$a[$key]` normalises the key: `$a["5"]` and `$a[5]` are the same entry.

use super::{k, ks};
use crate::Shared;
use crate::array::{ArrayKey, KeyRef, PhpArray};
use crate::error::CollectDiagnostics;
use crate::intern::InternedStr;
use crate::object::{ClassHandle, Object};
use crate::string::PhpString;
use crate::value::Value;
use std::rc::Rc;

/// Canonical decimal strings become integer keys; other strings stay strings,
/// and arrays and objects cannot be keys at all.
#[test]
fn key_normalisation() {
    assert_eq!(ks("5"), k(5));
    assert_eq!(ks("-5"), k(-5));
    assert_eq!(ks("0"), k(0));
    assert_eq!(ks("9223372036854775807"), k(i64::MAX));
    assert_eq!(ks("-9223372036854775808"), k(i64::MIN));
    for s in [
        "05",
        "5.0",
        " 5",
        "+5",
        "-0",
        " 5 ",
        "08",
        "1e3",
        "9223372036854775808",
        "-",
        "",
    ] {
        assert_eq!(ks(s), ArrayKey::str(s), "key {s:?} must stay a string");
    }
    assert_eq!(ArrayKey::from_value(&Value::Int(-7)).unwrap(), k(-7));
    assert_eq!(ArrayKey::from_value(&Value::Bool(true)).unwrap(), k(1));
    assert_eq!(ArrayKey::from_value(&Value::Bool(false)).unwrap(), k(0));
    assert_eq!(ArrayKey::from_value(&Value::Null).unwrap(), ks(""));
    assert_eq!(ArrayKey::from_value(&Value::Float(5.0)).unwrap(), k(5));
    assert_eq!(ArrayKey::from_value(&Value::Float(-5.9)).unwrap(), k(-5));
    let arr = Value::Array(Shared::new(PhpArray::new()));
    assert_eq!(
        ArrayKey::from_value(&arr).unwrap_err().message,
        "Cannot access offset of type array on array"
    );
    let class: Rc<dyn ClassHandle> = Rc::new(DummyClass {
        name: "stdClass".into(),
    });
    let obj = Value::Object(Shared::new(Object::new(1, class)));
    assert_eq!(
        ArrayKey::from_value(&obj).unwrap_err().message,
        "Cannot access offset of type stdClass on array"
    );
}

struct DummyClass {
    name: String,
}
impl ClassHandle for DummyClass {
    fn name(&self) -> &str {
        &self.name
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `$a[null]` is `$a[""]`, with a deprecation since PHP 8.5.
#[test]
fn null_key_deprecation() {
    let mut d = CollectDiagnostics::default();
    ArrayKey::from_value_diag(&Value::Null, &mut d).unwrap();
    assert_eq!(
        d.messages(),
        vec!["Using null as an array offset is deprecated, use an empty string instead"]
    );
}

#[test]
fn dynamic_keys_match_borrowed_and_interned_keys_after_mutation() {
    let bytes = b"name\0\xff";
    let interned = InternedStr::try_intern(bytes).unwrap();
    for indexed in [false, true] {
        let mut array = PhpArray::new();
        let mut key = PhpString::from(bytes.as_slice());
        array.insert(ArrayKey::from_string(key.clone()), Value::Int(1));
        array.insert(ks("5"), Value::Int(5));
        array.insert(ks("05"), Value::Int(50));
        if indexed {
            for i in 10..42 {
                array.insert(k(i), Value::Int(i));
            }
        }

        assert!(array.contains_str(&key));
        assert!(matches!(array.get_str_bytes(bytes), Some(Value::Int(1))));
        assert!(matches!(array.get_interned(interned), Some(Value::Int(1))));
        assert!(matches!(
            array.get_str(&PhpString::from("5")),
            Some(Value::Int(5))
        ));
        assert!(matches!(
            array.get_str(&PhpString::from("05")),
            Some(Value::Int(50))
        ));

        key.make_mut_bytes()[0] = b'N';
        assert!(!array.contains_str(&key));
        array.insert(ArrayKey::interned_str(key.as_bytes()), Value::Int(2));
        *array.get_mut_str(&key).unwrap() = Value::Int(3);
        assert!(matches!(
            array.get(&ArrayKey::from_string(key.clone())),
            Some(Value::Int(3))
        ));
        assert!(matches!(array.remove_str(&key), Some(Value::Int(3))));
        assert!(!array.contains_str(&key));
        assert!(matches!(array.get_interned(interned), Some(Value::Int(1))));
    }
}

/// `$a["5"]` and `$a[5]` are one element for a borrowed key too, and a key
/// is found however it and the stored one are held.
#[test]
fn borrowed_keys_name_the_same_elements() {
    let five = PhpString::from("5");
    let long = "a key that is long enough to be kept on the heap";
    let text = PhpString::from(long);
    let interned = InternedStr::try_intern(long.as_bytes()).unwrap();
    // A list, a scanned map and an indexed one.
    for filler in [0, 3, 40] {
        let mut array = PhpArray::from_values((0..6).map(Value::Int), 6);
        for index in 0..filler {
            array.insert(ArrayKey::str(format!("filler {index}")), Value::Null);
        }
        for key in [
            KeyRef::Int(5),
            KeyRef::Str(&five),
            KeyRef::Interned(InternedStr::try_intern(b"5").unwrap()),
        ] {
            assert_eq!(array.element_or_null(key), (&mut Value::Int(5), false));
        }
        let before = array.len();
        assert_eq!(
            array.element_or_null(KeyRef::Str(&text)),
            (&mut Value::Null, true)
        );
        assert!(!array.element_or_null(KeyRef::Interned(interned)).1);
        assert_eq!(array.len(), before + 1);
        assert_eq!(array.remove_ref(KeyRef::Str(&five)), Some(Value::Int(5)));
        assert!(array.element_or_null(KeyRef::Str(&five)).1);
        assert_eq!(array.iter().last().unwrap().0, ArrayKey::Int(5));
        assert_eq!(array.push(Value::Null).unwrap(), ArrayKey::Int(6));
    }
}
