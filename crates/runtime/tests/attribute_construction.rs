//! What `ReflectionAttribute::newInstance()` makes, and what PHP code sees
//! while the attribute's constructor runs and when it fails.
//!
//! `attribute_construction/instances.out` was recorded with PHP 8.5 in the
//! directory of the script (`php -n instances.php`), without the path of
//! that directory. A web worker answers the script several times: a later
//! request finds the code of the arguments that an earlier one compiled.

use phera_runtime::{HttpRequest, Runtime};
use tempfile::tempdir;

const SCRIPT: &str = include_str!("attribute_construction/instances.php");
const EXPECTED: &str = include_str!("attribute_construction/instances.out");

fn request() -> HttpRequest {
    HttpRequest {
        method: "GET".to_string(),
        target: "/instances.php".to_string(),
        path: "/instances.php".to_string(),
        query: String::new(),
        protocol: "HTTP/1.1".to_string(),
        headers: vec![("Host".to_string(), b"example.test".to_vec())],
        body: Vec::new(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: "127.0.0.1:8080".parse().expect("address"),
        https: false,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn attributes_are_constructed_as_in_php() {
    let dir = tempdir().expect("directory");
    let root = dir.path().canonicalize().expect("path");
    let script = root.join("instances.php");
    std::fs::write(&script, SCRIPT).expect("write");
    let prefix = format!("{}/", root.display());
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let runtime = Runtime::new();
            let worker = runtime.web_worker(0);
            for round in 0..3 {
                let response = worker.handle_request(&script, &root, request()).await;
                let output = String::from_utf8_lossy(&response.body).replace(&prefix, "");
                for (number, (got, want)) in output.lines().zip(EXPECTED.lines()).enumerate() {
                    assert_eq!(got, want, "round {round}, line {}", number + 1);
                }
                let (got, want) = (output.lines().count(), EXPECTED.lines().count());
                let rest = output.lines().skip(want.saturating_sub(5));
                assert_eq!(got, want, "round {round}, {:?}", rest.collect::<Vec<_>>());
            }
        })
        .await;
}
