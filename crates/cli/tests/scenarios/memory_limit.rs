//! Per-request `memory_limit` aborts only the offending request on a single worker.

use super::super::Served;

#[test]
fn memory_limit_aborts_request_and_keeps_worker_healthy() {
    let served = Served::start_in(
        "php-memory-limit",
        1,
        &[
            (
                "repeat.php",
                r#"<?php
ini_set('memory_limit', '8M');
register_shutdown_function(fn () => print "shutdown\n");
$s = str_repeat('a', 16 * 1024 * 1024);
echo "after\n";
"#,
            ),
            (
                "grow_array.php",
                r#"<?php
ini_set('memory_limit', '8M');
$a = [];
while (true) {
    $a[] = str_repeat('x', 1024);
}
echo "after\n";
"#,
            ),
            (
                "grow_objects.php",
                r#"<?php
ini_set('memory_limit', '8M');
class Item { public int $x = 1; public string $y = 'hello'; }
$a = [];
while (true) {
    $a[] = new Item();
}
echo "after\n";
"#,
            ),
            (
                "healthy.php",
                r#"<?php
ini_set('memory_limit', '8M');
$s = str_repeat('b', 6 * 1024 * 1024);
echo strlen($s);
"#,
            ),
        ],
        ".",
        &["--dev", "-d", "html_errors=0"],
    );

    let (status, body) = served.get("/repeat.php");
    assert_eq!(status, 200);
    assert!(
        body.contains("Fatal error: Allowed memory size of 8388608 bytes exhausted"),
        "unexpected body: {body}"
    );
    assert!(body.contains("shutdown\n"), "unexpected body: {body}");
    assert!(!body.contains("after\n"), "unexpected body: {body}");

    assert_eq!(served.get("/healthy.php"), (200, "6291456".to_owned()));

    let (_, body) = served.get("/grow_array.php");
    assert!(
        body.contains("Fatal error: Allowed memory size of 8388608 bytes exhausted"),
        "unexpected body: {body}"
    );
    assert!(!body.contains("after\n"), "unexpected body: {body}");

    assert_eq!(served.get("/healthy.php"), (200, "6291456".to_owned()));

    let (_, body) = served.get("/grow_objects.php");
    assert!(
        body.contains("Fatal error: Allowed memory size of 8388608 bytes exhausted"),
        "unexpected body: {body}"
    );
    assert!(!body.contains("after\n"), "unexpected body: {body}");

    assert_eq!(served.get("/healthy.php"), (200, "6291456".to_owned()));
}

#[test]
fn hidden_memory_limit_sets_http_500() {
    let served = Served::start_in(
        "hidden-php-memory-limit",
        1,
        &[
            (
                "oom.php",
                "<?php ini_set('memory_limit', '8M'); str_repeat('a', 16 * 1024 * 1024); echo 'nope';",
            ),
            ("ok.php", "<?php echo 'ok';"),
        ],
        ".",
        &["-d", "display_errors=0"],
    );

    assert_eq!(served.get("/oom.php").0, 500);
    assert_eq!(served.get("/ok.php"), (200, "ok".to_owned()));
}
