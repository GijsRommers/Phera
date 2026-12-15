use phera_ext_mbstring::frameless::*;
use std::borrow::Cow;

#[test]
fn utf8_boundaries_and_substitution() {
    let sub = Substitute::default();
    let input = "aé😃z".as_bytes();
    assert_eq!(mb_strlen_utf8(input, None), 4);
    let part = mb_substr_utf8(input, None, -3, Some(-1), &sub).unwrap();
    assert!(matches!(part, Cow::Borrowed(_)));
    assert_eq!(&*part, "é😃".as_bytes());
    assert_eq!(mb_strpos_utf8(input, b"", -1).unwrap(), Some(3));
    assert!(mb_strpos_utf8(input, b"", 5).is_err());
    assert!(mb_substr_utf8(input, None, i64::MIN, None, &sub).is_err());
    let invalid = b"a\xf0\x90";
    assert!(!mb_check_encoding_utf8(invalid));
    assert!(mb_convert_encoding_utf8(invalid).is_none());
    assert_eq!(mb_strlen_utf8(invalid, None), 2);
    assert_eq!(
        &*mb_substr_utf8(invalid, None, -1, None, &sub).unwrap(),
        b"?"
    );
    assert_eq!(
        mb_strtoupper_utf8(b"a\xff", &Substitute::None)
            .unwrap()
            .as_bytes(),
        b"A"
    );
    assert_eq!(
        mb_strtolower_utf8("ΣΑΣ".as_bytes(), &sub)
            .unwrap()
            .as_bytes(),
        "σας".as_bytes()
    );
    assert_eq!(
        mb_strtoupper_utf8("Straße".as_bytes(), &sub)
            .unwrap()
            .as_bytes(),
        b"STRASSE"
    );
}
