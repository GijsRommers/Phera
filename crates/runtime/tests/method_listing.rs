//! `get_class_methods()` and `ReflectionClass::getMethods()`, against real
//! PHP: the order of the methods, and which of them the caller may see.

use std::path::PathBuf;

use phera_extension_api::testing::oracle::run_php;
use phera_runtime::Runtime;

fn compare(name: &str) {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/method_listing")
        .join(name)
        .with_extension("php");
    let source = std::fs::read_to_string(&script).expect("read the script");
    let Some(expected) = run_php(&format!("method-listing-{name}"), &source) else {
        eprintln!("SKIP: PHP 8.5 is not available");
        return;
    };
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    let output = String::from_utf8_lossy(&result.output);
    let got: Vec<&str> = output.lines().collect();
    assert_eq!(got, expected.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn methods_are_listed_in_php_order() {
    compare("order");
}

#[test]
fn the_calling_scope_decides_which_methods_are_listed() {
    compare("visibility");
}
