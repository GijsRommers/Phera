//! The code of attribute arguments and parameter defaults is compiled once
//! for all requests, but what it evaluates to belongs to each request.
//!
//! `attribute_code/arguments.php` reads the same expressions in requests
//! that declare other constants, classes and handlers, and reads the one
//! expression of a trait for its two classes in either order. Each `.out`
//! was recorded with PHP 8.5 (`MODE=a php -n arguments.php`), so whatever a
//! worker answered before, a request must print what PHP prints.

use std::path::Path;

use phera_runtime::{BootReport, HttpRequest, Runtime, WebWorker};
use tempfile::tempdir;

const SCRIPT: &str = include_str!("attribute_code/arguments.php");
const MODES: [(&str, &str); 3] = [
    ("a", include_str!("attribute_code/mode_a.out")),
    ("b", include_str!("attribute_code/mode_b.out")),
    ("c", include_str!("attribute_code/mode_c.out")),
];

fn request(mode: &str) -> HttpRequest {
    HttpRequest {
        method: "GET".to_string(),
        target: format!("/arguments.php?mode={mode}"),
        path: "/arguments.php".to_string(),
        query: format!("mode={mode}"),
        protocol: "HTTP/1.1".to_string(),
        headers: vec![("Host".to_string(), b"example.test".to_vec())],
        body: Vec::new(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: "127.0.0.1:8080".parse().expect("address"),
        https: false,
    }
}

fn assert_same(what: &str, output: &str, expected: &str) {
    for (number, (got, want)) in output.lines().zip(expected.lines()).enumerate() {
        assert_eq!(got, want, "{what}, line {}\n\n{output}", number + 1);
    }
    assert_eq!(output.lines().count(), expected.lines().count(), "{what}");
}

/// Asks each of the workers for the three modes in changing order.
async fn answer_as_php(workers: &[WebWorker], script: &Path, root: &Path) {
    for (round, order) in [[0, 1, 2], [1, 0, 2], [2, 2, 1]].into_iter().enumerate() {
        for mode in order {
            let (name, expected) = MODES[mode];
            for (number, worker) in workers.iter().enumerate() {
                let response = worker.handle_request(script, root, request(name)).await;
                let output = String::from_utf8_lossy(&response.body);
                let what = format!("mode {name}, round {round}, worker {number}");
                assert_same(&what, &output, expected);
            }
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn each_request_evaluates_the_shared_code_itself() {
    let dir = tempdir().expect("directory");
    let root = dir.path().canonicalize().expect("path");
    let script = root.join("arguments.php");
    std::fs::write(&script, SCRIPT).expect("write");
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let runtime = Runtime::new();
            // Two workers share the compiled files, and so the expressions.
            let workers = [runtime.web_worker(0), runtime.web_worker(1)];
            answer_as_php(&workers, &script, &root).await;
        })
        .await;
}

/// The same in forks of a snapshot that has the classes, but not yet what
/// their expressions refer to. A fork keeps what the call sites of the
/// request before it found.
#[tokio::test(flavor = "current_thread")]
async fn forks_evaluate_the_shared_code_themselves() {
    // On the same lines, so that the script reports the same ones.
    let source = SCRIPT
        .replacen(
            "$mode = $_GET",
            "function start() { global $mode; $mode = $_GET",
            1,
        )
        .replacen("#[Attribute(Attribute::", "} #[Attribute(Attribute::", 1)
        .replacen(
            "set_error_handler(",
            "\\Phera\\snapshot(); start(); set_error_handler(",
            1,
        );
    let dir = tempdir().expect("directory");
    let root = dir.path().canonicalize().expect("path");
    let script = root.join("arguments.php");
    std::fs::write(&script, source).expect("write");
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let runtime = Runtime::new();
            let workers = [runtime.web_worker(0), runtime.web_worker(1)];
            for worker in &workers {
                let report = worker.boot(&script, &root).await;
                assert!(matches!(report, BootReport::Snapshot { .. }));
            }
            answer_as_php(&workers, &script, &root).await;
        })
        .await;
}
