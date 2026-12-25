//! SQLite under concurrent HTTP requests: 200 requests that write to one WAL
//! database through two workers all succeed, in PHP's built-in server and in
//! `phera serve`; and on one Phera worker a quick request is answered while a
//! slow query is still running on another thread, or while another request
//! waits for a lock to end the cursor that it let go of.

use std::path::Path;
use std::time::{Duration, Instant};

use phera_extension_api::testing::oracle::{find_php, run_php};
use phera_extension_api::testing::serve::Server;

/// The body of a response, after its headers.
fn body(response: &str) -> &str {
    response.split_once("\r\n\r\n").map_or("", |(_, body)| body)
}

fn wal_database(directory: &Path) -> String {
    std::fs::create_dir_all(directory).unwrap();
    let database = directory
        .join("shared.db")
        .display()
        .to_string()
        .replace('\'', "''");
    run_php(
        "sqlite-wal-init",
        &format!(
            "<?php $p=new PDO('sqlite:{database}');\
             $p->exec('PRAGMA journal_mode=WAL; CREATE TABLE a(id INTEGER PRIMARY KEY, v)');"
        ),
    )
    .expect("PHP 8.5 oracle");
    // Server::get_all retries a reset connection even when SQLite already
    // committed the write. Give each logical request a stable primary key.
    std::fs::write(
        directory.join("index.php"),
        format!(
            "<?php $p=new PDO('sqlite:{database}');$p->setAttribute(PDO::ATTR_TIMEOUT,10);\
             $id=(int)$_GET['id'];$p->exec(\"INSERT OR REPLACE INTO a(id,v) VALUES($id,$id)\");\
             $s=$p->prepare('SELECT v FROM a WHERE id=?');\
             $s->execute([$p->lastInsertId()]);echo $s->fetchColumn();"
        ),
    )
    .unwrap();
    database
}

#[test]
fn sqlite_wal_concurrency_and_worker_responsiveness() {
    let Some(phera) = std::env::var_os("PHERA_BIN") else {
        eprintln!("SKIP: set PHERA_BIN for SQLite HTTP concurrency");
        return;
    };
    let php = find_php().expect("PHP 8.5 oracle");
    let root = std::env::temp_dir().join(format!("phera-sqlite-http-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for runtime in ["php", "phera"] {
        let directory = root.join(runtime);
        let database = wal_database(&directory);
        let server = match runtime {
            "php" => Server::start_php(&php, &directory, 2),
            _ => Server::start(phera.as_ref(), &directory, 2, &[]),
        };
        let responses = server.get_all((1..=200).map(|id| format!("/index.php?id={id}")));
        for (index, response) in responses.iter().enumerate() {
            assert_eq!(
                body(response),
                (index + 1).to_string(),
                "{runtime}: {response}"
            );
        }
        let rows = run_php(
            "sqlite-wal-count",
            &format!("<?php echo (new PDO('sqlite:{database}'))->query('SELECT count(*) FROM a')->fetchColumn();"),
        )
        .unwrap();
        assert_eq!(rows, ["200"], "{runtime}: every request wrote its row");
    }

    std::fs::write(
        root.join("slow.php"),
        "<?php $p=new PDO('sqlite::memory:');$p->query('WITH RECURSIVE n(x) AS (VALUES(0) \
         UNION ALL SELECT x+1 FROM n WHERE x<5000000) SELECT sum(x) FROM n');echo 'slow';",
    )
    .unwrap();
    std::fs::write(
        root.join("quick.php"),
        "<?php $p=new PDO('sqlite::memory:');echo $p->query('SELECT 42')->fetchColumn();",
    )
    .unwrap();
    let server = Server::start(phera.as_ref(), &root, 1, &[]);
    assert_eq!(body(&server.get_one("/quick.php")), "42");
    std::thread::scope(|scope| {
        let slow = scope.spawn(|| server.get_one("/slow.php"));
        std::thread::sleep(Duration::from_millis(100));
        let started = Instant::now();
        assert_eq!(body(&server.get_one("/quick.php")), "42");
        let quick = started.elapsed();
        assert!(
            !slow.is_finished(),
            "the quick request waited for the slow query"
        );
        assert!(
            quick < Duration::from_millis(500),
            "quick request took {quick:?}"
        );
        assert_eq!(body(&slow.join().unwrap()), "slow");
        eprintln!("one worker: quick request in {quick:?} while the slow query ran");
    });
    drop(server);
    let _ = std::fs::remove_dir_all(root);
}

/// Each lets go of the cursor of an `INSERT ... RETURNING`, whose end is the
/// commit. `$p` is a connection to the file `$f`.
const RELEASES: &[(&str, &str)] = &[
    ("temporary", "echo $p->query($insert)->fetchColumn();"),
    (
        "statement",
        "$s = $p->query($insert); echo $s->fetchColumn(); unset($s);",
    ),
    (
        "connection",
        "$s = $p->query($insert); echo $s->fetchColumn(); $s = $p = null;",
    ),
    (
        "loop",
        "foreach ($p->query($insert) as $row) { echo $row[0]; break; }",
    ),
    (
        "function",
        "(function () use ($f, $insert) {
            $p = new PDO(\"sqlite:$f\");
            $s = $p->prepare($insert);
            $s->execute();
            echo $s->fetchColumn();
        })();",
    ),
    (
        "exception",
        "try {
            (function () use ($p, $insert) {
                $s = $p->query($insert);
                throw new Exception($s->fetchColumn());
            })();
        } catch (Exception $e) {
            echo $e->getMessage();
        }",
    ),
    (
        "single",
        "$d = new SQLite3($f); $d->busyTimeout(20000); echo $d->querySingle($insert);",
    ),
    (
        "result",
        "$d = new SQLite3($f); $d->busyTimeout(20000);
         $r = $d->prepare($insert)->execute(); echo $r->fetchArray()[0]; $r = $d = null;",
    ),
    (
        "destructor",
        "$o = new class($p->query($insert)) {
            function __construct(public $s) {}
            function __destruct() { echo $this->s->fetchColumn(); }
         };
         $o = null;",
    ),
    (
        "fiber",
        "$fiber = new Fiber(function () use ($p, $insert) {
            $s = $p->query($insert); Fiber::suspend($s->fetchColumn()); $s = null; echo ' done';
         });
         echo $fiber->start(); $fiber->resume();",
    ),
    (
        "generator",
        "foreach ((function () use ($p, $insert) {
            $s = $p->query($insert);
            try { yield $s->fetchColumn(); } finally { $s = null; echo ' closed'; }
         })() as $id) { echo $id; break; }",
    ),
    (
        "shutdown",
        "register_shutdown_function(function () use ($p, $insert) {
            $s = $p->query($insert); echo ' and ', $s->fetchColumn(); $s = null;
         });",
    ),
    (
        "end",
        "$GLOBALS['kept'] = [$p->query($insert)]; exit('kept');",
    ),
];

/// The lock that such a commit waits for can be that of another request of
/// the same worker, which has to go on.
#[test]
fn the_end_of_a_cursor_does_not_block_the_worker() {
    let Some(phera) = std::env::var_os("PHERA_BIN") else {
        eprintln!("SKIP: set PHERA_BIN for SQLite HTTP concurrency");
        return;
    };
    let php = find_php().expect("PHP 8.5 oracle");
    let root = std::env::temp_dir().join(format!("phera-sqlite-release-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let answers = ["php", "phera"].map(|runtime| {
        let directory = root.join(runtime);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("init.php"),
            "<?php $p = new PDO('sqlite:' . __DIR__ . \"/$_GET[name].db\");
             $p->exec('CREATE TABLE d (id INTEGER PRIMARY KEY, a);
                CREATE TABLE t (id INTEGER PRIMARY KEY); INSERT INTO t VALUES (1), (2), (3)');",
        )
        .unwrap();
        std::fs::write(
            directory.join("read.php"),
            "<?php $s = (new PDO('sqlite:' . __DIR__ . \"/$_GET[name].db\"))->query('SELECT id FROM t');
             $s->fetch(); usleep(1000000); echo count($s->fetchAll());",
        )
        .unwrap();
        std::fs::write(directory.join("ping.php"), "pong").unwrap();
        std::fs::write(
            directory.join("count.php"),
            "<?php echo (new PDO('sqlite:' . __DIR__ . \"/$_GET[name].db\"))
                ->query('SELECT count(*) FROM d')->fetchColumn();",
        )
        .unwrap();
        for (name, code) in RELEASES {
            std::fs::write(
                directory.join(format!("{name}.php")),
                format!(
                    "<?php $f = __DIR__ . '/{name}.db'; $p = new PDO(\"sqlite:$f\");
                     $insert = \"INSERT INTO d (a) VALUES ('x') RETURNING id\";
                     {code}
                     echo ' of ', (new PDO(\"sqlite:$f\"))->query('SELECT count(*) FROM d')
                        ->fetchColumn();"
                ),
            )
            .unwrap();
        }
        let server = match runtime {
            "php" => Server::start_php(&php, &directory, 2 * RELEASES.len()),
            _ => Server::start(phera.as_ref(), &directory, 1, &[]),
        };
        let names = || RELEASES.iter().map(|(name, _)| *name);
        server.get_all(names().map(|name| format!("/init.php?name={name}")));
        let (written, longest) = std::thread::scope(|scope| {
            let readers =
                scope.spawn(|| server.get_all(names().map(|name| format!("/read.php?name={name}"))));
            std::thread::sleep(Duration::from_millis(300));
            let writers =
                scope.spawn(|| server.get_all(names().map(|name| format!("/{name}.php"))));
            let mut longest = Duration::ZERO;
            while !readers.is_finished() || !writers.is_finished() {
                let started = Instant::now();
                assert_eq!(body(&server.get_one("/ping.php")), "pong");
                longest = longest.max(started.elapsed());
                std::thread::sleep(Duration::from_millis(5));
            }
            for response in readers.join().unwrap() {
                assert_eq!(body(&response), "2", "{runtime}: {response}");
            }
            (writers.join().unwrap(), longest)
        });
        if runtime == "phera" {
            assert!(
                longest < Duration::from_millis(500),
                "another request took {longest:?}"
            );
        }
        let counts = server.get_all(names().map(|name| format!("/count.php?name={name}")));
        names()
            .zip(written.iter().zip(&counts))
            .map(|(name, (written, count))| {
                format!("{name}: {}, then {}", body(written), body(count))
            })
            .collect::<Vec<_>>()
    });
    let [expected, found] = answers;
    assert_eq!(found, expected);
    assert_eq!(expected[0], "temporary: 1 of 1, then 1");
    let _ = std::fs::remove_dir_all(root);
}
