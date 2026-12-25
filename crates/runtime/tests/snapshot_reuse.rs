//! Many requests, one after the other, from one snapshot, against real PHP.
//!
//! A request gets the objects that earlier requests left unchanged (see
//! `phera_value::RecyclePlan`), and PHP code must not be able to tell. Each
//! script in `snapshot_reuse/` builds a graph, calls `Phera\snapshot()` and
//! then changes the graph in the way `$_GET['n']` asks for. PHP runs the
//! whole script for each request, with a `Phera\snapshot()` that does
//! nothing, so what it prints is what the request must print whatever the
//! requests before it did.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_runtime::{BootReport, HttpRequest, Runtime};

/// The requests for a script whose changes go up to `last`: every change
/// comes after an unchanged request, itself, and another.
fn order(last: u8) -> Vec<u8> {
    let after_unchanged = (1..=last).flat_map(|n| [0, n]);
    let after_itself = (1..=last).flat_map(|n| [n, n]);
    let backwards = (1..=last).rev();
    std::iter::once(0)
        .chain(after_unchanged)
        .chain(after_itself)
        .chain(backwards)
        .chain([0])
        .collect()
}

/// The highest `n` a script knows: 3, or as its second line says (`// n <= 9`).
fn last_change(script: &Path) -> u8 {
    let source = std::fs::read_to_string(script).expect("read the script");
    let mut lines = source.lines().skip(1);
    let declared = lines.next().and_then(|line| line.strip_prefix("// n <= "));
    declared.map_or(3, |last| last.parse().expect("a number"))
}

fn request(n: u8) -> HttpRequest {
    HttpRequest {
        method: "GET".to_string(),
        target: format!("/?n={n}"),
        path: "/".to_string(),
        query: format!("n={n}"),
        protocol: "HTTP/1.1".to_string(),
        headers: Vec::new(),
        body: Vec::new(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: "127.0.0.1:8080".parse().expect("address"),
        https: false,
    }
}

/// What PHP prints for each `n`; `None` without a PHP to ask.
fn php_answers(script: &Path, prelude: &Path, last: u8) -> Option<Vec<String>> {
    let php = std::env::var_os("PHERA_PHP")?;
    let answers = (0..=last).map(|n| {
        let output = Command::new(&php)
            .args(["-d", "display_errors=0", "-d", "log_errors=0", "-d"])
            .arg(format!("auto_prepend_file={}", prelude.display()))
            .arg(script)
            .env("SNAPSHOT_REUSE_N", n.to_string())
            .output()
            .expect("run PHP");
        String::from_utf8_lossy(&output.stdout).into_owned()
    });
    Some(answers.collect())
}

async fn phera_answers(script: &Path, root: &Path, order: &[u8]) -> Vec<String> {
    let worker = Runtime::new().web_worker(0);
    match worker.boot(script, root).await {
        BootReport::Snapshot { .. } => {}
        BootReport::Classic => panic!("{}: no snapshot", script.display()),
        BootReport::Failed(message) => panic!("{}: {message}", script.display()),
    }
    let mut answers = Vec::new();
    for &n in order {
        let response = worker.handle_request(script, root, request(n)).await;
        answers.push(String::from_utf8_lossy(&response.body).into_owned());
    }
    answers
}

#[tokio::test(flavor = "current_thread")]
async fn every_request_prints_what_php_prints() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/snapshot_reuse");
    let prelude = std::env::temp_dir().join(format!("phera-reuse-{}.php", std::process::id()));
    std::fs::write(
        &prelude,
        "<?php namespace Phera; function snapshot() { return false; }
        $_GET['n'] = getenv('SNAPSHOT_REUSE_N'); unset($GLOBALS['argv'], $GLOBALS['argc']);",
    )
    .expect("write the prelude");
    let only = std::env::var("SNAPSHOT_REUSE_CASE").ok();
    let mut scripts: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("the scripts")
        .map(|entry| entry.expect("a script").path())
        .filter(|path| only.as_ref().is_none_or(|only| path.ends_with(only)))
        .collect();
    scripts.sort();
    let mut failures = Vec::new();
    tokio::task::LocalSet::new()
        .run_until(async {
            for script in &scripts {
                let name = script.file_name().unwrap().to_string_lossy();
                let last = last_change(script);
                let order = order(last);
                let answers = phera_answers(script, &root, &order).await;
                let expected = php_answers(script, &prelude, last);
                for (position, (&n, answer)) in order.iter().zip(&answers).enumerate() {
                    // Without PHP: at least what the first such request printed.
                    let first = order.iter().position(|&other| other == n).unwrap();
                    let expected = match &expected {
                        Some(expected) => &expected[usize::from(n)],
                        None => &answers[first],
                    };
                    if answer != expected {
                        failures.push(format!(
                            "{name}, request {position} (n={n})\n--- expected\n{expected}\n--- phera\n{answer}"
                        ));
                        break;
                    }
                }
            }
        })
        .await;
    let _ = std::fs::remove_file(&prelude);
    assert!(
        failures.is_empty(),
        "{} of {} scripts differ:\n{}",
        failures.len(),
        scripts.len(),
        failures.join("\n\n")
    );
}
