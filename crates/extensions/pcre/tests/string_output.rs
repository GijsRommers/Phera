use std::cell::RefCell;

use phera_ext_pcre::Pcre;
use phera_ext_pcre::frameless::Error;
use phera_extension_api::{ArrayKey, Extension, Registry, RequestState, Value};

#[test]
fn exact_output_keeps_the_ordinary_handler_and_declines_before_warnings() {
    let mut registry = Registry::new();
    Pcre.register(&mut registry);
    let id = registry
        .functions()
        .find(|f| f.name == "preg_match")
        .unwrap()
        .id;
    assert!(registry.window_body(id).is_some());
    assert!(registry.string_window_body(id).is_none());
    let run = registry.string_output_body(id).unwrap();
    let mut state = RequestState::default();
    let out = RefCell::new(Value::Int(42));
    let call = |state: &mut RequestState, pattern: &str, subject: &[u8]| {
        run(
            state,
            Value::from(pattern).str_ref().unwrap(),
            Value::from_bytes(subject).str_ref().unwrap(),
            &out,
        )
    };
    *state.slot_or_default::<Error>() = Error::Backtrack;
    assert_eq!(call(&mut state, "/[/", b"abc"), None);
    assert_eq!(*state.slot_or_default::<Error>(), Error::Backtrack);
    assert_eq!(*out.borrow(), Value::Int(42));
    assert_eq!(
        call(&mut state, "/(?<letter>b)/", b"abc"),
        Some(Value::Int(1))
    );
    assert_eq!(*state.slot_or_default::<Error>(), Error::None);
    let Value::Array(previous) = out.borrow().clone() else {
        panic!("missing captures")
    };
    assert_eq!(call(&mut state, "/./u", b"\xff"), Some(Value::Bool(false)));
    assert_eq!(*state.slot_or_default::<Error>(), Error::Utf8);
    assert_eq!(*out.borrow(), Value::empty_array());
    assert_eq!(
        previous.get(&ArrayKey::str("letter")),
        Some(&Value::from("b"))
    );
    assert_eq!(call(&mut state, "/z/", b"abc"), Some(Value::Int(0)));
    assert_eq!(*state.slot_or_default::<Error>(), Error::None);
}
