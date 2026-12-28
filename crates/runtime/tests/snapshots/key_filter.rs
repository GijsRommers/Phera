use crate::{BootReport, Runtime, Site, answer, php_output};

#[tokio::test(flavor = "current_thread")]
async fn filtered_keys_keep_the_last_binding_and_all_observable_iterations() {
    let site = Site::new("key-filter");
    let script = site.root.join("index.php");
    std::fs::write(&script, include_str!("key_filter.php")).unwrap();
    let (Some(plain), Some(shadow)) = (php_output(&script, false), php_output(&script, true))
    else {
        eprintln!("skipped: no PHP to compare with");
        return;
    };
    assert!(plain.ends_with("key type error\n") && plain.contains("reference type error\n"));
    assert!(shadow.contains("shadow miss2\n"));
    tokio::task::LocalSet::new()
        .run_until(async {
            let worker = Runtime::new().web_worker(0);
            assert!(matches!(
                worker.boot(&script, &site.root).await,
                BootReport::Snapshot { .. }
            ));
            for mutate in [false, true, true, false, true, false] {
                let expected = if mutate { &shadow } else { &plain };
                assert_eq!(
                    &answer(&worker, &site.root, &script, mutate).await,
                    expected
                );
            }
        })
        .await;
}
