use phera_ext_json::frameless::*;
use phera_extension_api::Value;

#[test]
fn associative_defaults_round_trip_and_surface_errors() {
    let Value::Array(array) = json_decode(r#"{"a":[true,null,"é"]}"#.as_bytes()).unwrap() else {
        panic!("expected array")
    };
    assert_eq!(
        json_encode(&array).unwrap().unwrap(),
        br#"{"a":[true,null,"\u00e9"]}"#
    );
    assert!(matches!(json_decode(b""), Err(Error::Syntax)));
    assert!(matches!(json_decode(b"[1,]"), Err(Error::Syntax)));
    assert!(matches!(json_decode(b"\"\xff\""), Err(Error::Utf8)));
}
