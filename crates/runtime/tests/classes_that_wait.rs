//! A class whose method names a class that is not loaded yet waits for it:
//! PHP autoloads that class before the declaration is finished. A worker
//! links such a class once, and each request still loads the same classes in
//! the same order.
#![cfg(unix)]
use phera_runtime::{HttpRequest, Runtime, WebWorker};
use std::path::Path;

const FILES: [(&str, &str); 10] = [
    (
        "index",
        "$log = [];
         spl_autoload_register(function ($name) {
             $GLOBALS['log'][] = $name;
             if (is_file(__DIR__ . \"/$name.php\")) require __DIR__ . \"/$name.php\";
         });
         $n = (int) ($_GET['q'] ?? getenv('Q'));
         if ($n == 3) class_exists('Driver');
         if ($n == 4) class_exists('Pool');
         $c = new Connection;
         $r = [get_class($c->driver()), $c->greet(), $c instanceof Base];
         $p = new Pool;
         array_push($r, get_class($p->make()), $p::made(), $p::made());
         if ($n == 5) { ini_set('display_errors', '1'); new Broken; }
         echo implode(',', $log), '|', json_encode($r);",
    ),
    (
        "Base",
        "class Base {
             function driver(): ?Base { return null; }
             function late(): iterable { return []; }
         }",
    ),
    (
        "Greets",
        "trait Greets {
             function greet() { return static::class . self::class; }
             function late(): Rows { return new Rows; }
         }",
    ),
    (
        "Connection",
        "class Connection extends Base {
             use Greets;
             function driver(): Driver { return new Driver; }
         }",
    ),
    ("Driver", "class Driver extends Base {}"),
    ("Rows", "class Rows extends ArrayObject {}"),
    (
        "Maker",
        "class Maker {
             function make(): Maker { return $this; }
             static function made() { static $n = 0; return ++$n; }
         }",
    ),
    // `Pooled` needs `Pool` while `Pool` waits for it.
    (
        "Pool",
        "class Pool extends Maker { function make(): Pooled { return new Pooled; } }",
    ),
    ("Pooled", "class Pooled extends Pool { public $x = 1; }"),
    (
        "Broken",
        "class Broken extends Base { function driver(): Nowhere {} }",
    ),
];

async fn answer(worker: &WebWorker, root: &Path, n: u32) -> String {
    let response = worker
        .handle_request(
            &root.join("index.php"),
            root,
            HttpRequest {
                method: "GET".into(),
                target: format!("/?q={n}"),
                path: "/".into(),
                query: format!("q={n}"),
                protocol: "HTTP/1.1".into(),
                headers: Vec::new(),
                body: Vec::new(),
                remote_addr: "203.0.113.9:51000".parse().unwrap(),
                local_addr: "127.0.0.1:8080".parse().unwrap(),
                https: false,
            },
        )
        .await;
    String::from_utf8(response.body).unwrap()
}

/// What PHP prints for request `n`, when `PHERA_PHP` names one.
fn php(root: &Path, n: u32) -> Option<String> {
    let output = std::process::Command::new(std::env::var_os("PHERA_PHP")?)
        .args(["-n", "-d", "display_errors=1", "-d", "html_errors=0"])
        .arg("index.php")
        .env("Q", n.to_string())
        .current_dir(root)
        .output()
        .unwrap();
    Some(String::from_utf8(output.stdout).unwrap())
}

#[tokio::test]
async fn each_request_loads_what_a_waiting_class_needs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for (name, code) in FILES {
        std::fs::write(root.join(format!("{name}.php")), format!("<?php {code}")).unwrap();
    }
    let answers = "[\"Driver\",\"ConnectionConnection\",true,\"Pooled\",1,2]";
    let usual = "Connection,Base,Greets,Driver,Rows,Pool,Maker,Pooled";
    let expected = |n: u32| match n {
        1 | 2 => format!("{usual}|{answers}"),
        3 => format!("Driver,Base,Connection,Greets,Rows,Pool,Maker,Pooled|{answers}"),
        4 => format!("Pool,Maker,Pooled,Connection,Base,Greets,Driver,Rows|{answers}"),
        _ => "Could not check compatibility between Broken::driver(): Nowhere and \
              Base::driver(): ?Base, because class Nowhere is not available"
            .into(),
    };
    let check = |got: String, n: u32| match n {
        5 => assert!(got.contains(&expected(n)), "{got}"),
        _ => assert_eq!(got, expected(n), "request {n}"),
    };
    for n in 1..=5 {
        if let Some(php) = php(root, n) {
            check(php, n);
        }
    }
    let worker = Runtime::new().web_worker(0);
    for n in [1, 1, 2, 3, 3, 1, 4, 4, 1, 5, 1, 5, 3, 2, 4, 1] {
        check(answer(&worker, root, n).await, n);
    }
}
