//! Files that only declare classes and functions, included in several
//! requests of one worker, against real PHP.
//!
//! The first request links the classes; the ones after it find them linked
//! and do without a frame for such a file (`Vm::declares_without_running`).
//! PHP code must not be able to tell: each request prints what PHP prints.

use std::path::Path;
use std::process::Command;

use phera_runtime::{HttpRequest, Runtime};

fn request() -> HttpRequest {
    HttpRequest {
        method: "GET".to_string(),
        target: "/".to_string(),
        path: "/".to_string(),
        query: String::new(),
        protocol: "HTTP/1.1".to_string(),
        headers: Vec::new(),
        body: Vec::new(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: "127.0.0.1:8080".parse().expect("address"),
        https: false,
    }
}

fn lines(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    let lines = output.lines().filter(|line| !line.is_empty());
    lines.map(str::to_owned).collect()
}

#[tokio::test]
async fn every_request_sees_class_files_as_php_does() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/class_files");
    let script = root.join("index.php");
    let Some(php) = std::env::var_os("PHERA_PHP") else {
        eprintln!("SKIP: PHP 8.5 is not available");
        return;
    };
    let php = Command::new(php)
        .args(["-d", "display_errors=0", "-d", "log_errors=0"])
        .arg(&script)
        .output()
        .expect("run PHP");
    let expected = lines(&php.stdout);
    assert_eq!(expected.len(), 11, "{expected:#?}");
    let worker = Runtime::new().web_worker(0);
    for number in 1..=4 {
        let response = worker.handle_request(&script, &root, request()).await;
        assert_eq!(lines(&response.body), expected, "request {number}");
    }
}
