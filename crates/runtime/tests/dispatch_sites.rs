//! The interpreter loop's call and class sites answer as PHP 8.5 does
//! (each `.out` was recorded with `php -n` on the `.php` beside it):
//!
//! - unqualified calls in a namespace: a site keeps the function it bound
//!   first, a site that first runs after `App\strlen` is declared calls it
//!   (`ns_calls`), also in requests forked from a snapshot (`fork`);
//! - `instanceof` with `self`, `static`, `parent`, interfaces, aliases and
//!   names no class has, which never autoload (`instance_of`);
//! - static calls and static properties with late static binding, private
//!   and protected methods, `__callStatic` and trait methods (`statics`,
//!   `statics2`);
//! - native calls under `set_error_handler`, with exact, converted and
//!   invalid arguments and callables, with and without `strict_types`
//!   (`natives_lax`, `natives_strict`).

use std::net::SocketAddr;

use phera_runtime::{BootReport, HttpRequest, Runtime};
use tempfile::tempdir;

/// The output of `code` run as `test.php`, with the script's directory
/// left out of messages.
fn run(code: &str) -> String {
    let dir = tempdir().unwrap();
    // The path PHP reports: on macOS the temporary directory is a link.
    let path = dir.path().canonicalize().unwrap();
    let script = path.join("test.php");
    std::fs::write(&script, code).unwrap();
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    String::from_utf8(result.output)
        .unwrap()
        .replace(&format!("{}/", path.display()), "")
}

/// Compares `output` with `expected` line by line.
fn assert_same(output: &str, expected: &str) {
    let differences = output
        .lines()
        .zip(expected.lines())
        .enumerate()
        .filter(|(_, (got, want))| got != want)
        .map(|(line, (got, want))| format!("line {}:\n  got  {got}\n  want {want}", line + 1))
        .collect::<Vec<_>>();
    assert!(
        differences.is_empty() && output.lines().count() == expected.lines().count(),
        "{}\n\nfull output:\n{output}",
        differences.join("\n")
    );
}

macro_rules! matches_php {
    ($test:ident, $name:literal) => {
        #[test]
        fn $test() {
            assert_same(
                &run(include_str!(concat!("dispatch_sites/", $name, ".php"))),
                include_str!(concat!("dispatch_sites/", $name, ".out")),
            );
        }
    };
}

matches_php!(namespaced_calls_keep_what_each_site_bound, "ns_calls");
matches_php!(
    instance_of_resolves_names_without_autoloading,
    "instance_of"
);
matches_php!(static_calls_and_properties_bind_late, "statics");
matches_php!(static_calls_check_scope_and_visibility, "statics2");
matches_php!(native_arguments_without_strict_types, "natives_lax");
matches_php!(native_arguments_with_strict_types, "natives_strict");

fn request(target: &str) -> HttpRequest {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let address: SocketAddr = "127.0.0.1:8080".parse().expect("address");
    HttpRequest {
        method: "GET".to_string(),
        target: target.to_string(),
        path: path.to_string(),
        query: query.to_string(),
        protocol: "HTTP/1.1".to_string(),
        headers: vec![("Host".to_string(), b"example.test".to_vec())],
        body: Vec::new(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: address,
        https: false,
    }
}

/// The boot binds `strlen` at one site and resolves static calls before
/// the snapshot. A fork that declares `App\strlen` sees it at a site that
/// first runs then, the site bound in the boot keeps `\strlen`, and the
/// next fork sees none of it. Recorded with PHP 8.5, with
/// `Phera\snapshot()` a function that returns true.
#[tokio::test(flavor = "current_thread")]
async fn forks_keep_the_sites_the_snapshot_bound() {
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let script = root.join("index.php");
    std::fs::write(&script, include_str!("dispatch_sites/fork.php")).unwrap();
    let declared = "3 ns:4 App\\Kid/App\\Kid/14 App\\Base/App\\Base/16\n\
                    3 ns:4 App\\Kid/App\\Kid/18 App\\Base/App\\Base/20\n";
    let plain = "3 4 App\\Kid/App\\Kid/14 App\\Base/App\\Base/16\n\
                 3 4 App\\Kid/App\\Kid/18 App\\Base/App\\Base/20\n";
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let worker = Runtime::new().web_worker(0);
            assert!(matches!(
                worker.boot(&script, &root).await,
                BootReport::Snapshot { .. }
            ));
            for (target, expected) in [
                ("/?declare=1", declared),
                ("/", plain),
                ("/?declare=1", declared),
                ("/", plain),
            ] {
                let response = worker.handle_request(&script, &root, request(target)).await;
                assert_eq!(
                    String::from_utf8_lossy(&response.body),
                    expected,
                    "{target}"
                );
            }
        })
        .await;
}
