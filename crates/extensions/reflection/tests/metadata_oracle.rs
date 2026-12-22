use phera_extension_api::testing::scripts::{Comparison, php_scripts};

#[test]
fn metadata_matches_php() {
    let Some(comparison) = Comparison::from_environment("reflection-metadata") else {
        return;
    };
    let scripts = php_scripts("tests/scripts".as_ref(), "");
    comparison.compare_all(&scripts, |_, _, _| {});
}
