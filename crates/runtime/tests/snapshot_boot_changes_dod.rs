//! Per-request application of what the boot wrote into the superglobals, and
//! isolation of those writes between forks: the boot's changes are made on
//! top of each request's own values, and one request's changes never reach
//! the next one. Covers every request superglobal (`_SERVER`, `_GET`,
//! `_POST`, `_COOKIE`, `_REQUEST`, `_FILES`), keys the boot added, changed
//! or removed, and the rule that a key the boot added yields to the
//! request's own value.

use std::path::PathBuf;

use phera_runtime::{BootReport, HttpRequest, Runtime};

/// A directory of PHP files that is removed when the test ends.
struct Site {
    root: PathBuf,
}

impl Site {
    fn new(name: &str) -> Site {
        let root =
            std::env::temp_dir().join(format!("phera-boot-changes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create site directory");
        Site {
            root: root.canonicalize().expect("canonical site directory"),
        }
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn request(target: &str, method: &str, headers: &[(&str, &[u8])], body: &[u8]) -> HttpRequest {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    HttpRequest {
        method: method.to_string(),
        target: target.to_string(),
        path: path.to_string(),
        query: query.to_string(),
        protocol: "HTTP/1.1".to_string(),
        headers: headers
            .iter()
            .map(|(name, value)| (name.to_ascii_lowercase(), value.to_vec()))
            .collect(),
        body: body.to_vec(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: "127.0.0.1:8080".parse().expect("address"),
        https: false,
    }
}

/// Boots `source` as a site's index.php, then answers `requests` from forks
/// of the snapshot.
async fn boot_and_answer(name: &str, source: &str, requests: &[HttpRequest]) -> Vec<String> {
    let site = Site::new(name);
    let script = site.root.join("index.php");
    std::fs::write(&script, source).expect("write script");
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            let worker = Runtime::new().web_worker(0);
            match worker.boot(&script, &site.root).await {
                BootReport::Snapshot { .. } => {}
                BootReport::Classic => panic!("the boot ended without a snapshot"),
                BootReport::Failed(message) => panic!("the boot failed: {message}"),
            }
            let mut answers = Vec::new();
            for request in requests {
                let response = worker
                    .handle_request(&script, &site.root, request.clone())
                    .await;
                answers.push(String::from_utf8_lossy(&response.body).into_owned());
            }
            answers
        })
        .await
}

/// The boot changed all six request superglobals; every request gets the
/// boot's values on top of its own, and a later request sees none of an
/// earlier request's writes.
#[tokio::test(flavor = "current_thread")]
async fn boot_changes_reach_every_superglobal_and_no_request_leaks_into_the_next() {
    let source = r#"<?php
        $_SERVER['BOOT_SERVER'] = 'boot';
        $_SERVER['REQUEST_URI'] = '/boot-uri';   // added by the boot: yields to the request's
        unset($_SERVER['SERVER_SOFTWARE']);    // removed by the boot
        $_GET['BOOT_GET'] = 'boot';
        $_POST['BOOT_POST'] = 'boot';
        $_COOKIE['BOOT_COOKIE'] = 'boot';
        $_REQUEST['BOOT_REQUEST'] = 'boot';
        $_FILES['BOOT_FILE'] = ['name' => 'boot.txt'];
        Phera\snapshot();
        if (isset($_GET['mutate'])) {
            $_SERVER['BOOT_SERVER'] = 'mutated';
            $_SERVER['REQUEST_ONLY'] = 'mutated';
            $_GET['BOOT_GET'] = 'mutated';
            $_POST['BOOT_POST'] = 'mutated';
            $_COOKIE['BOOT_COOKIE'] = 'mutated';
            $_REQUEST['BOOT_REQUEST'] = 'mutated';
            $_FILES['BOOT_FILE'] = 'mutated';
        }
        echo json_encode([
            $_SERVER['BOOT_SERVER'] ?? 'missing',
            $_SERVER['REQUEST_URI'] ?? 'missing',
            isset($_SERVER['SERVER_SOFTWARE']) ? 'set' : 'unset',
            $_SERVER['REQUEST_ONLY'] ?? 'none',
            $_GET['BOOT_GET'] ?? 'missing',
            $_GET['q'] ?? 'none',
            $_POST['BOOT_POST'] ?? 'missing',
            $_POST['p'] ?? 'none',
            $_COOKIE['BOOT_COOKIE'] ?? 'missing',
            $_COOKIE['c'] ?? 'none',
            $_REQUEST['BOOT_REQUEST'] ?? 'missing',
            $_REQUEST['q'] ?? 'none',
            $_FILES['BOOT_FILE'] ?? 'missing',
        ], JSON_UNESCAPED_SLASHES);
    "#;
    let plain = request("/index.php?q=1", "GET", &[("host", b"example.test")], b"");
    let mutating = request(
        "/index.php?mutate=1&q=2",
        "POST",
        &[
            ("host", b"example.test"),
            ("content-type", b"application/x-www-form-urlencoded"),
            ("cookie", b"c=3"),
        ],
        b"p=4",
    );
    let answers = boot_and_answer(
        "all-superglobals",
        source,
        &[plain.clone(), mutating.clone(), plain, mutating],
    )
    .await;
    let expected_plain = r#"["boot","/index.php?q=1","unset","none","boot","1","boot","none","boot","none","boot","1",{"name":"boot.txt"}]"#;
    let expected_mutated = r#"["mutated","/index.php?mutate=1&q=2","unset","mutated","mutated","2","mutated","4","mutated","3","mutated","2","mutated"]"#;
    assert_eq!(answers[0], expected_plain);
    assert_eq!(answers[1], expected_mutated);
    // No leak: the requests after a mutating one see the boot's values again.
    assert_eq!(answers[2], expected_plain);
    assert_eq!(answers[3], expected_mutated);
}

/// A key the boot removed stays removed in every request, even when the
/// request itself set it... it does not: the request's own value wins only
/// for keys the boot added. Removed keys are removed again.
#[tokio::test(flavor = "current_thread")]
async fn a_key_the_boot_removed_is_removed_again_in_every_request() {
    let answers = boot_and_answer(
        "removed",
        r#"<?php
            unset($_SERVER['SERVER_SOFTWARE'], $_SERVER['DOCUMENT_ROOT']);
            Phera\snapshot();
            echo isset($_SERVER['SERVER_SOFTWARE']) ? 'set' : 'unset', ' ',
                 isset($_SERVER['DOCUMENT_ROOT']) ? 'set' : 'unset', ' ',
                 $_SERVER['REQUEST_URI'];
        "#,
        &[
            request("/a", "GET", &[("host", b"example.test")], b""),
            request("/b?x=1", "GET", &[("host", b"example.test")], b""),
        ],
    )
    .await;
    assert_eq!(answers, ["unset unset /a", "unset unset /b?x=1"]);
}

/// A boot value that is an object stays the fork's own copy: changing it in
/// one request does not change the next one's.
#[tokio::test(flavor = "current_thread")]
async fn an_object_the_boot_left_in_a_superglobal_is_each_forks_own() {
    let answers = boot_and_answer(
        "object",
        r#"<?php
            $_SERVER['BOOT_OBJ'] = (object) ['n' => 1];
            Phera\snapshot();
            if (isset($_GET['mutate'])) { $_SERVER['BOOT_OBJ']->n = 99; }
            echo $_SERVER['BOOT_OBJ']->n;
        "#,
        &[
            request("/index.php", "GET", &[("host", b"example.test")], b""),
            request(
                "/index.php?mutate=1",
                "GET",
                &[("host", b"example.test")],
                b"",
            ),
            request("/index.php", "GET", &[("host", b"example.test")], b""),
        ],
    )
    .await;
    assert_eq!(answers, ["1", "99", "1"]);
}

/// `_REQUEST` is the request's own GET+POST merged, with the boot's changed
/// keys on top; a boot change to `_REQUEST` itself applies too.
#[tokio::test(flavor = "current_thread")]
async fn request_merges_the_requests_own_values_and_the_boots_changes() {
    let answers = boot_and_answer(
        "request-merge",
        r#"<?php
            $_REQUEST['BOOT_ONLY'] = 'boot';
            Phera\snapshot();
            echo json_encode([$_REQUEST['q'] ?? 'none', $_REQUEST['p'] ?? 'none', $_REQUEST['BOOT_ONLY'] ?? 'missing']);
        "#,
        &[
            request(
                "/index.php?q=1",
                "POST",
                &[
                    ("host", b"example.test"),
                    ("content-type", b"application/x-www-form-urlencoded"),
                ],
                b"p=2",
            ),
            request("/index.php", "GET", &[("host", b"example.test")], b""),
        ],
    )
    .await;
    assert_eq!(
        answers,
        [r#"["1","2","boot"]"#, r#"["none","none","boot"]"#]
    );
}
