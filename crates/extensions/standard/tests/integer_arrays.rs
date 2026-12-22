use phera_extension_api::testing::scripts::Comparison;

#[test]
fn integer_arrays_match_php() {
    let Some(comparison) = Comparison::from_environment("integer-arrays") else {
        return;
    };
    comparison
        .compare("tests/scripts/integer-arrays.php".as_ref(), |_, _| {})
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn data_builtins_match_php() {
    let Some(comparison) = Comparison::from_environment("data-builtins") else {
        return;
    };
    comparison
        .compare("tests/scripts/data-builtins.php".as_ref(), |_, _| {})
        .unwrap_or_else(|error| panic!("{error}"));
}
