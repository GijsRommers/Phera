//! A warm server keeps compiled PHP by real path and rechecks include
//! selection when an entry's timestamp interval ends.

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use phera_extension_api::testing::{oracle::find_php, serve::Server};

use super::super::Served;

const FRONT: &str = r#"<?php
chdir(__DIR__);
set_include_path('preferred:.');
set_error_handler(static function ($number, $message) { echo $message, "\n"; });
try {
    require_once 'item.php';
    require_once './src/../item.php';
} catch (Error $error) {
    echo $error->getMessage();
}
"#;

#[test]
fn development_mode_rechecks_entry_and_includes_on_the_next_request() {
    let served = Served::start_in(
        "development-cache",
        1,
        &[
            ("index.php", "<?php require __DIR__ . '/part.php';"),
            ("part.php", "<?php echo 'original';"),
        ],
        ".",
        &[
            "--dev",
            "-d",
            "opcache.validate_timestamps=0",
            "-d",
            "opcache.revalidate_freq=60",
        ],
    );
    assert_eq!(served.get("/route"), (200, "original".into()));
    std::fs::write(served.root.join("part.php"), "<?php echo 'edited';").unwrap();
    assert_eq!(served.get("/route"), (200, "edited".into()));
    std::fs::write(served.root.join("index.php"), "<?php echo 'new entry';").unwrap();
    assert_eq!(served.get("/route"), (200, "new entry".into()));
}

#[test]
fn edited_added_and_deleted_includes_are_rechecked() {
    let served = Served::start_in(
        "revalidate-includes",
        1,
        &[
            ("index.php", FRONT),
            ("item.php", "<?php echo 'original';"),
            ("src/.keep", ""),
            ("preferred/.keep", ""),
        ],
        ".",
        &["-d", "opcache.revalidate_freq=1"],
    );
    assert_eq!(served.get("/route"), (200, "original".into()));
    assert_eq!(served.get("/route"), (200, "original".into()));

    let item = served.root.join("item.php");
    std::fs::write(&item, "<?php echo 'edited content';").unwrap();
    eventually(&served, "edited content");

    let preferred = served.root.join("preferred/item.php");
    std::fs::write(&preferred, "<?php echo 'preferred ';").unwrap();
    eventually(&served, "preferred edited content");

    std::fs::remove_file(preferred).unwrap();
    std::fs::remove_file(item).unwrap();
    let missing = "require_once(item.php): Failed to open stream: No such file or directory\n\
                   Failed opening required 'item.php' (include_path='preferred:.')";
    if let Some(php) = find_php() {
        let script = served.root.join("index.php");
        assert_eq!(php_output(&php, &script), missing);
    }
    eventually(&served, missing);

    std::fs::write(served.root.join("index.php"), "<?php echo 'new entry';").unwrap();
    eventually(&served, "new entry");
}

fn php_output(php: &Path, script: &Path) -> String {
    let result = Command::new(php).arg("-n").arg(script).output().unwrap();
    assert!(result.status.success());
    String::from_utf8(result.stdout).unwrap()
}

fn eventually(served: &Served, expected: &str) {
    let start = Instant::now();
    loop {
        let (status, body) = served.get("/route");
        assert_eq!(status, 200, "{body}");
        if expected == body {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(4),
            "expected {expected:?}, got {body:?}"
        );
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[test]
fn relative_includes_key_on_caller_cwd_and_include_path() {
    let served = Served::start_in(
        "contextual-includes",
        1,
        &[
            (
                "index.php",
                r#"<?php
chdir(__DIR__ . '/a'); include './item.php';
chdir(__DIR__ . '/b'); include './item.php';
set_include_path(__DIR__ . '/a'); include 'item.php';
set_include_path(__DIR__ . '/b'); include 'item.php';
set_include_path(__DIR__ . '/empty');
include __DIR__ . '/a/caller.php';
include __DIR__ . '/b/caller.php';
"#,
            ),
            ("a/caller.php", "<?php include 'item.php';"),
            ("b/caller.php", "<?php include 'item.php';"),
            ("a/item.php", "<?php echo 'a';"),
            ("b/item.php", "<?php echo 'b';"),
            ("empty/.keep", ""),
        ],
        ".",
        &["-d", "opcache.validate_timestamps=0"],
    );
    let expected = "ababab";
    if let Some(php) = find_php() {
        assert_eq!(php_output(&php, &served.root.join("index.php")), expected);
    }
    assert_eq!(served.get("/route"), (200, expected.into()));
    std::fs::write(served.root.join("a/item.php"), "<?php echo 'changed';").unwrap();
    assert_eq!(served.get("/route"), (200, expected.into()));
}

/// How long an edited file keeps its first code is the same as in PHP's
/// opcache, also for the files that a worker no longer runs in each request
/// because it starts from a checkpoint. What the script itself asks the
/// filesystem is asked in every request.
#[test]
fn an_edited_file_shows_when_opcache_shows_it() {
    let mut boot = String::from("<?php\n");
    let mut files = vec![("config.php".to_owned(), "<?php $value = 1;".to_owned())];
    for part in 0..10 {
        files.push((
            format!("part{part}.php"),
            format!("<?php class P{part} {{}}"),
        ));
        boot += &format!("require __DIR__ . '/part{part}.php';\n");
    }
    boot += "require __DIR__ . '/config.php';\n\
             $flag = file_exists(__DIR__ . '/flag') ? 'on' : 'off';\n\
             echo $value, $flag, $_GET['q'];";
    files.push(("index.php".to_owned(), boot));
    let files: Vec<_> = files
        .iter()
        .map(|(name, code)| (name.as_str(), code.as_str()))
        .collect();
    // The settings, and what requests 1 to 5 answer: 3 follows an edit, 4 a
    // new file, 5 the end of the interval.
    let cases = [
        ("2", "1", ["1off1", "1off2", "1off3", "1on4", "2on5"]),
        ("0", "1", ["1off1", "1off2", "2off3", "2on4", "2on5"]),
        ("2", "0", ["1off1", "1off2", "1off3", "1on4", "1on5"]),
    ];
    let sites: Vec<_> = cases
        .iter()
        .map(|(interval, validate, expected)| {
            let interval = format!("opcache.revalidate_freq={interval}");
            let validate = format!("opcache.validate_timestamps={validate}");
            let options = ["-d", interval.as_str(), "-d", validate.as_str()];
            let name = format!("opcache-interval-{}", expected.concat());
            let served = Served::start_in(&name, 1, &files, ".", &options);
            // opcache does not keep a file that is only just written.
            let past = std::time::SystemTime::now() - Duration::from_secs(3600);
            for (name, _) in &files {
                let file = std::fs::File::options()
                    .write(true)
                    .open(served.root.join(name))
                    .unwrap();
                file.set_modified(past).unwrap();
            }
            let php = find_php().map(|php| Server::start_php_with(&php, &served.root, &options));
            (served, php, expected)
        })
        .collect();
    let started = Instant::now();
    for request in 1..=5 {
        for (served, php, expected) in &sites {
            // A slow machine can pass the interval early.
            if matches!(request, 2..=4) && started.elapsed() > Duration::from_millis(1500) {
                continue;
            }
            let path = format!("/index.php?q={request}");
            let expected = expected[request - 1];
            assert_eq!(served.get(&path), (200, expected.to_owned()), "Phera");
            if let Some(php) = php {
                let answer = php.get_one(&path);
                assert!(answer.ends_with(expected), "PHP, not {expected}: {answer}");
            }
        }
        for (served, ..) in &sites {
            match request {
                2 => std::fs::write(served.root.join("config.php"), "<?php $value = 2;").unwrap(),
                3 => std::fs::write(served.root.join("flag"), "").unwrap(),
                _ => {}
            }
        }
        if request == 4 {
            std::thread::sleep(Duration::from_millis(3300));
        }
    }
}
