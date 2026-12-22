use phera_ext_standard::frameless::*;
use phera_extension_api::{ArrayKey, PhpArray, Value, value::CollectDiagnostics};

#[test]
fn binary_strings_ranges_and_offsets() {
    assert_eq!(
        trim(b"\0 \x0b\x0c\xff\t", CharMask::WHITESPACE),
        b"\x0c\xff"
    );
    let mask = charmask(b"a..c\xfe..\xff", |_| panic!("valid range"));
    assert_eq!(ltrim(b"\xffb!a", mask), b"!a");
    assert_eq!(rtrim(b"\xffb!a", mask), b"\xffb!");
    assert_eq!(strtolower(b"\xffA").as_bytes(), b"\xffa");
    assert_eq!(substr(b"abc", i64::MIN, Some(-1)), b"ab");
    assert_eq!(strpos(b"abc", b"", -1).unwrap(), Some(2));
    assert_eq!(strrpos(b"ababa", b"aba", -3).unwrap(), Some(2));
    assert!(stripos(b"", b"", -1).is_err());
    let parts = explode(b",", b",a,,", -2).unwrap();
    assert_eq!(implode(b"|", &parts).unwrap().unwrap().as_bytes(), b"|a");
    assert!(explode(b"", b"", 0).is_err());
    let mut count = 0;
    assert!(
        str_replace(b"", b"x", b"abc", &mut count)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        str_replace(b"aa", b"x", b"aaaaa", &mut count)
            .unwrap()
            .unwrap()
            .as_bytes(),
        b"xxa"
    );
    assert_eq!(count, 2);
}

#[test]
fn formatting_falls_back_before_conversion() {
    use FormatArg::{Bytes, Int};
    assert_eq!(
        sprintf(b"%s:%d:%u%%", [Bytes(b"\xff"), Int(i64::MIN), Int(-1)])
            .unwrap()
            .as_bytes(),
        b"\xff:-9223372036854775808:18446744073709551615%"
    );
    assert!(sprintf(b"%d", [Bytes(b"1")]).is_none());
    assert_eq!(sprintf(b"%03d", [Int(1)]).unwrap().as_bytes(), b"001");
    assert_eq!(
        sprintf(b"%s", [Bytes(&[1; 257])]).unwrap().as_bytes(),
        &[1; 257]
    );
    assert!(sprintf(b"%03.2f", [Int(1)]).is_none());
}

#[test]
fn comparisons_and_reverse_preserve_keys() {
    let mut a = PhpArray::new();
    a.insert(ArrayKey::Int(7), Value::from("01"));
    a.insert(ArrayKey::Int(11), Value::Null);
    let mut diagnostics = CollectDiagnostics::default();
    assert!(!in_array(&Value::Int(1), &a, true, &mut diagnostics).unwrap());
    assert_eq!(
        array_search(&Value::Int(1), &a, false, &mut diagnostics).unwrap(),
        Some(ArrayKey::Int(7))
    );
    assert!(array_key_exists(&Value::from("11"), &a, &mut diagnostics).unwrap());
    assert_eq!(
        array_reverse(&a, true).unwrap().keys().next(),
        Some(ArrayKey::Int(11))
    );
    assert!(array_reverse(&a, false).unwrap().is_list());
}
