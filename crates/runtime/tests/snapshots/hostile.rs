//! Concurrent and sequential requests must match independent PHP processes.

use std::path::Path;
use std::process::Command;

use crate::{BootReport, Runtime, Site, WebWorker, request};

async fn check(worker: &WebWorker, root: &Path, id: &str, expected: &[u8]) {
    let mut input = request("/index.php");
    if id != "clean" {
        input = request(&format!("/index.php?q=query-{id}"));
        input.method = "POST".into();
        input.headers.extend([
            (
                "Content-Type".into(),
                b"application/x-www-form-urlencoded".to_vec(),
            ),
            ("X-Case".into(), id.as_bytes().to_vec()),
            ("Cookie".into(), format!("test=cookie-{id}").into_bytes()),
        ]);
        input.body = format!("body=post-{id}").into_bytes();
    }
    let response = worker
        .handle_request(&root.join("index.php"), root, input)
        .await;
    assert_eq!(response.status, 200);
    let mut headers = response
        .headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("X-Changed"))
        .map(|(_, value)| value.as_slice());
    assert_eq!(headers.next(), (id != "clean").then_some(id.as_bytes()));
    assert_eq!(headers.next(), None);
    assert_eq!(response.body, expected, "request {id}");
}

#[tokio::test(flavor = "current_thread")]
async fn mutations_and_shutdown_stay_with_their_request() {
    let Some(php) = phera_extension_api::testing::oracle::find_php() else {
        eprintln!("skipped: no PHP to compare with");
        return;
    };
    let site = Site::new("hostile");
    let script = site.root.join("index.php");
    std::fs::write(&script, include_str!("hostile.php")).unwrap();
    let cases = ["clean", "red", "blue"].map(|id| {
        let output = Command::new(&php)
            .arg("-n")
            .arg(&script)
            .arg(id)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(output.stdout.ends_with(b"]\n"));
        (id, output.stdout)
    });

    tokio::task::LocalSet::new()
        .run_until(async {
            let worker = Runtime::new()
                .with_max_concurrent_requests_per_worker(Some(8))
                .web_worker(0);
            assert!(matches!(
                worker.boot(&script, &site.root).await,
                BootReport::Snapshot { .. }
            ));
            let probe = |index: usize| {
                let (id, expected) = &cases[index];
                check(&worker, &site.root, id, expected)
            };
            for index in [0, 1, 0, 2, 1, 2, 0] {
                probe(index).await;
            }
            let mut pending = [1, 2, 0, 1, 0, 2, 2, 1].map(|index| Box::pin(probe(index)));
            // Each request must suspend before we let the first one complete.
            for future in &mut pending {
                assert!(futures_util::poll!(future.as_mut()).is_pending());
            }
            futures_util::future::join_all(pending).await;
            probe(0).await;
            // A fallback to starting from the top could mask a broken fork.
            assert_eq!(std::fs::read(site.root.join("boots")).unwrap(), b"x");
        })
        .await;
}
