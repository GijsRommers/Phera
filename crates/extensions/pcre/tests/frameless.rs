use phera_ext_pcre::frameless::*;
use phera_extension_api::PhpArray;

#[test]
fn captures_share_empty_only_after_a_successful_compile() {
    let settings = Settings::default();
    let mut row = PhpArray::empty_rc();
    assert!(preg_match(b"/(a)/", b"aa", Some(&mut row), settings).unwrap());
    assert_eq!(row.len(), 2);
    assert!(matches!(
        preg_match(b"/[/", b"", Some(&mut row), settings),
        Err(Failure::Compile(_))
    ));
    assert_eq!(row.len(), 2);
    assert!(!preg_match(b"/a/", b"", Some(&mut row), settings).unwrap());
    assert!(row.is_shared_empty());
    assert!(matches!(
        preg_match(b"/./u", b"\xff", None, settings),
        Err(Failure::Scan(Error::Utf8))
    ));
    let mut count = 0;
    let result = preg_replace(b"/(a)/", b"[$1]", b"aa", 1, &mut count, settings)
        .unwrap()
        .unwrap();
    assert_eq!(result.as_bytes(), b"[a]a");
    assert_eq!(count, 1);
}
