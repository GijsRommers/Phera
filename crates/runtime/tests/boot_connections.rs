//! A connection made before `Phera\snapshot()` is set up in each request as
//! the boot left it, however the boot did that.
//!
//! ```php
//! $pdo = new PDO('sqlite:app.db');
//! $pdo->prepare('PRAGMA foreign_keys = 1')->execute();
//! Phera\snapshot();
//! $pdo->exec('INSERT INTO child VALUES (99)');   // refused in each request
//! ```
//!
//! PHP runs every request from the top, so its output is the expected one.
//! What a new connection cannot have refuses the snapshot, and requests
//! then run from the top as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle;
use phera_runtime::{BootReport, HttpRequest, Runtime};

/// A directory of PHP files that is removed when the test ends.
struct Site {
    root: PathBuf,
}

impl Site {
    fn new(name: &str) -> Site {
        let root = std::env::temp_dir().join(format!("phera-boot-{name}-{}", std::process::id()));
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

fn request() -> HttpRequest {
    HttpRequest {
        method: "GET".to_string(),
        target: "/index.php".to_string(),
        path: "/index.php".to_string(),
        query: String::new(),
        protocol: "HTTP/1.1".to_string(),
        headers: vec![("Host".to_string(), b"example.test".to_vec())],
        body: Vec::new(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: "127.0.0.1:8080".parse().expect("address"),
        https: false,
    }
}

fn php(script: &Path) -> String {
    let output = Command::new(oracle::find_php().expect("PHP 8.5 required"))
        .arg("-n")
        .arg(script)
        .output()
        .expect("run PHP");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("UTF-8")
}

/// PHP's output for `source`, and that of three requests in one worker. The
/// boot has to end with a snapshot, or to be refused with `refused`.
async fn three_requests(site: &Site, source: &str, refused: Option<&str>) -> (String, [String; 3]) {
    let script = site.root.join("index.php");
    std::fs::write(&script, source).expect("write script");
    let expected = php(&script);
    let answers = tokio::task::LocalSet::new()
        .run_until(async {
            let worker = Runtime::new().web_worker(0);
            match (worker.boot(&script, &site.root).await, refused) {
                (BootReport::Snapshot { .. }, None) => {}
                (BootReport::Failed(message), Some(reason)) => {
                    assert!(message.contains(reason), "{reason}: {message}");
                }
                (BootReport::Failed(message), None) => panic!("no snapshot: {message}"),
                (_, reason) => panic!("the snapshot was not refused: {reason:?}\n{source}"),
            }
            let mut answers = [const { String::new() }; 3];
            for answer in &mut answers {
                let response = worker.handle_request(&script, &site.root, request()).await;
                *answer = String::from_utf8_lossy(&response.body).into_owned();
            }
            answers
        })
        .await;
    (expected, answers)
}

#[tokio::test(flavor = "current_thread")]
async fn sqlite_settings_hold_in_every_request() {
    let site = Site::new("sqlite");
    let source = include_str!("boot_connections/sqlite.php");
    let (expected, answers) = three_requests(&site, source, None).await;
    let refused = "SQLSTATE[23000]: Integrity constraint violation: 19 FOREIGN KEY";
    assert_eq!(expected.matches(refused).count(), 14, "{expected}");
    for answer in answers {
        assert_eq!(answer, expected);
    }
    // Once by PHP and once by the boot, and never by a request.
    let count = site.root.join("count.php");
    std::fs::write(
        &count,
        "<?php echo (new PDO('sqlite:' . __DIR__ . '/keys.db'))
            ->query('SELECT count(*) FROM runs')->fetchColumn();",
    )
    .expect("write script");
    assert_eq!(php(&count), "4");
}

#[tokio::test(flavor = "current_thread")]
async fn sqlite_state_that_ends_with_its_connection_refuses_the_snapshot() {
    for (name, boot, reason) in [
        ("temp", "CREATE TEMP TABLE t (id)", "temporary table"),
        ("begin", "BEGIN", "transaction"),
        ("memory", "ATTACH ':memory:' AS o", "lives only in"),
        ("locked", "PRAGMA locking_mode = exclusive", "locking_mode"),
    ] {
        let site = Site::new(name);
        // Prepared: the text log saw only exec().
        let source = format!(
            r#"<?php
            $pdo = new PDO('sqlite:' . __DIR__ . '/a.db');
            $pdo->prepare("{boot}")->execute();
            if (function_exists('Phera\snapshot')) {{ Phera\snapshot(); }}
            echo $pdo->query('PRAGMA locking_mode')->fetchColumn(), "\n";
            foreach ($pdo->query('PRAGMA database_list') as $row) {{ echo $row['name'], "\n"; }}
            echo json_encode($pdo->query('SELECT name FROM temp.sqlite_schema')->fetchAll());
            "#
        );
        let (expected, answers) = three_requests(&site, &source, Some(reason)).await;
        for answer in answers {
            assert_eq!(answer, expected, "{boot}");
        }
    }
}

/// `SQLite3` objects cannot be forked at all.
#[tokio::test(flavor = "current_thread")]
async fn a_sqlite3_object_refuses_the_snapshot() {
    let site = Site::new("sqlite3");
    let source = r#"<?php
        $db = new SQLite3(__DIR__ . '/a.db');
        $db->enableExceptions(true);
        $db->busyTimeout(5);
        $db->exec('CREATE TABLE IF NOT EXISTS parent (id INTEGER PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS child (parent INTEGER REFERENCES parent (id))');
        $db->prepare('PRAGMA foreign_keys = 1')->execute();
        if (function_exists('Phera\snapshot')) { Phera\snapshot(); }
        echo $db->querySingle('PRAGMA busy_timeout'), "\n";
        try { $db->exec('INSERT INTO child VALUES (99)'); }
        catch (Exception $error) { echo $error->getMessage(), "\n"; }
        "#;
    let (expected, answers) = three_requests(&site, source, Some("SQLite3")).await;
    assert_eq!(expected, "5\nFOREIGN KEY constraint failed\n");
    for answer in answers {
        assert_eq!(answer, expected);
    }
}

/// Whether PHP and the database servers of CONTRIBUTING.md are there; a
/// test without them skips.
fn servers_available() -> bool {
    let probe = "<?php
        try {
            new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test', 'phera', 'phera');
            new PDO('pgsql:host=127.0.0.1;port=54329;dbname=phera_test', 'phera', 'phera');
            echo 'ok';
        } catch (Throwable) {}";
    let available =
        oracle::run_php("boot-databases", probe).is_some_and(|lines| lines.concat() == "ok");
    if !available {
        eprintln!("SKIP: PHP 8.5 or the test databases are unavailable");
    }
    available
}

#[tokio::test(flavor = "current_thread")]
async fn server_sessions_hold_in_every_request() {
    if !servers_available() {
        return;
    }
    for (name, source) in [
        ("mysql", include_str!("boot_connections/mysql.php")),
        ("pgsql", include_str!("boot_connections/pgsql.php")),
    ] {
        let site = Site::new(name);
        let (expected, answers) = three_requests(&site, source, None).await;
        for answer in answers {
            assert_eq!(answer, expected, "{name}");
        }
    }
}
