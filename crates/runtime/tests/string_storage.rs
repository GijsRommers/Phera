//! How a string keeps its bytes — inline or in a buffer of its own, with
//! its ASCII or UTF-8 kind remembered — must not show: growing, sharing,
//! changing in place, one-byte and empty strings and array keys, compared
//! with PHP.

use std::path::Path;

use phera_extension_api::testing::oracle;
use phera_runtime::Runtime;

#[test]
fn strings_behave_the_same_whatever_their_storage() {
    check(
        "string_storage.php",
        "string-storage-vm",
        include_str!("string_storage.php"),
    );
}

#[test]
fn sliced_subjects_and_capture_writes_match_php() {
    check(
        "string_slices.php",
        "string-slices-vm",
        include_str!("string_slices.php"),
    );
}

fn check(file: &str, name: &str, source: &str) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(file);
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .unwrap();
    let output = String::from_utf8_lossy(&result.output);
    assert_eq!(result.status, 0, "{output}");
    let Some(php) = oracle::run_php(name, source) else {
        return;
    };
    assert_eq!(output.lines().collect::<Vec<_>>(), php);
}
