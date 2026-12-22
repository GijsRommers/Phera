use phera_extension_api::testing::scripts::{Comparison, php_scripts};

#[test]
fn callback_expressions_match_php() {
    let Some(comparison) = Comparison::from_environment("callback-expressions") else {
        return;
    };
    let scripts = php_scripts("tests/scripts".as_ref(), "callback-expressions");
    assert!(!scripts.is_empty());
    comparison.compare_all(&scripts, |_, _, _| {});
}
