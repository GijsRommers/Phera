//! Classes named by a string, against real PHP: every operation that looks
//! a class up by name, with the name in every spelling.

use std::path::PathBuf;

use phera_extension_api::testing::oracle::run_php;
use phera_runtime::Runtime;

#[test]
fn a_string_names_the_same_class_as_in_php() {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/class_names/spellings.php");
    let source = std::fs::read_to_string(&script).expect("read the script");
    let Some(expected) = run_php("class-names-spellings", &source) else {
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
