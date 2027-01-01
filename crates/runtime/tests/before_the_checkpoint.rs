//! What may run before the automatic checkpoint, and what ends it. Each
//! script answers what PHP answers, in the request that makes the checkpoint
//! and in the ones that start from it.
#![cfg(unix)]
use phera_runtime::{HttpRequest, Runtime, WebWorker};
use std::path::Path;

/// `code` runs before `after.php` is loaded and leaves its answer in `$r`.
/// Reading the clock then ends the checkpoint.
fn site(code: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, code: &str| {
        std::fs::write(dir.path().join(name), format!("<?php {code}")).unwrap();
    };
    write(
        "index.php",
        "require __DIR__.'/boot.php'; require __DIR__.'/after.php'; microtime();
         echo json_encode($r), ' ', $_GET['q'] ?? getenv('Q');",
    );
    let mut parts = String::new();
    for part in 0..7 {
        let name = format!("part{part}.php");
        write(&name, &format!("class Part{part} {{}}"));
        parts.push_str(&format!("require __DIR__.'/{name}'; "));
    }
    write("boot.php", &format!("{parts}{code}"));
    write("after.php", "");
    dir
}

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
                headers: vec![
                    ("X-Id".into(), n.to_string().into_bytes()),
                    ("Cookie".into(), format!("secret=s{n}").into_bytes()),
                ],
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

/// Whether the worker's checkpoint is one that `after.php` is part of.
fn covers(worker: &WebWorker, root: &Path) -> bool {
    worker
        .fork_snapshot(&root.join("index.php"))
        .is_some_and(|fork| {
            let files = fork.unwrap().included_files();
            files.iter().any(|file| file.ends_with("/after.php"))
        })
}

/// Every request answers what PHP does, and the checkpoint covers `code`.
async fn kept(code: &str) {
    let dir = site(code);
    let worker = Runtime::new().web_worker(0);
    let mut first = String::new();
    for n in 1..=4 {
        let got = answer(&worker, dir.path(), n).await;
        if let Some(php) = php(dir.path(), n) {
            assert_eq!(got, php, "PHP, request {n}: {code}");
        }
        let text = got.strip_suffix(&format!(" {n}")).expect(&got).to_owned();
        if n == 1 {
            first = text;
        } else {
            assert_eq!(text, first, "request {n}: {code}");
        }
        assert!(covers(&worker, dir.path()), "request {n}: {code}");
    }
}

/// The checkpoint, if there is one, ends before `code` does, and `code` runs.
async fn ends(code: &str) {
    let dir = site(code);
    let worker = Runtime::new().web_worker(0);
    for n in 1..=3 {
        let got = answer(&worker, dir.path(), n).await;
        assert!(got.ends_with(&format!(" {n}")), "{got}: {code}");
        assert!(!covers(&worker, dir.path()), "request {n}: {code}");
    }
}

/// Built-in functions that say `DependsOn::Arguments`, `Worker` or `Success`.
#[tokio::test]
async fn functions_of_their_arguments() {
    kept(
        "$list = ['b' => 2, 'a' => 1, 0 => 'x', 1 => 'x'];
         $stack = [3, 4]; $queue = [5, 6];
         $r = [
             array_values($list), array_key_first($list), array_key_last($list),
             array_first($list), array_last($list), array_is_list($list),
             array_key_exists('a', $list), key_exists('c', $list), array_unique($list),
             array_push($stack, 7, 8), array_pop($stack), array_shift($queue),
             array_unshift($queue, 1), $stack, $queue,
             implode('-', $list), join(',', [1, 2.5, true, null]), explode('.', 'a.b.c', 2),
             str_repeat('ab', 2), strrchr('a/b/c', '/'), ucfirst('abc'), lcfirst('ABC'),
         ];",
    )
    .await;
    kept(
        "$r = [
             mb_strlen('h\u{e9}'), mb_substr('h\u{e9}llo', 1, 2), mb_strpos('h\u{e9}llo', 'x'),
             mb_strrpos('h\u{e9}llo', 'l'), preg_quote('a.b'),
             preg_match('/(\\\\d+)/', 'ab 12', $m), $m, preg_match('/x/', 'ab'),
             preg_match_all('/\\\\d/', '1 2', $all), $all,
             filter_var('12', FILTER_VALIDATE_INT), filter_var('no', FILTER_VALIDATE_INT),
             filter_var('ab', FILTER_VALIDATE_REGEXP, ['options' => ['regexp' => '/^a/']]),
         ];",
    )
    .await;
}

/// PHP code that a built-in calls is judged one instruction at a time, and a
/// built-in that it calls by its own declaration.
#[tokio::test]
async fn callbacks_of_built_in_functions() {
    for call in [
        "array_map(fn ($n) => getcwd() !== '' ? $n * 2 : 0, [1, 2])",
        "array_map('trim', [' a ', 'b '])",
        "array_map(trim(...), [' c '])",
        "array_map(null, [1], [2])",
        "array_filter([1, 0, 2])",
        "array_filter([1, 2, 3], fn ($n) => $n % 2)",
        "array_reduce([1, 2, 3], function ($sum, $n) { return $sum + $n; }, 10)",
        "implode(',', [new Text, 'x'])",
        "array_unique([new Text, 'text'])",
    ] {
        kept(&format!(
            "class Text {{ function __toString() {{ return strtolower('TEXT'); }} }} $r = {call};"
        ))
        .await;
    }
    for callback in [
        "'hrtime'",
        "hrtime(...)",
        "fn ($n) => hrtime(true)",
        "'uniqid'",
    ] {
        ends(&format!("$r = array_map({callback}, [false]);")).await;
        // The general call, as from a namespace.
        ends(&format!(
            "$map = 'array_map'; $r = $map({callback}, [false]);"
        ))
        .await;
    }
    ends("$r = array_reduce([1], fn ($carry, $n) => $_GET['q']);").await;
    ends("$now = hrtime(...); $r = $now(true);").await;
    ends("$now = Closure::fromCallable('hrtime'); $r = $now(true);").await;
    ends("$r = call_user_func('hrtime', true);").await;
}

/// What ends the checkpoint can be inside a call that the copy cannot hold.
/// The second request then takes the copy just before that call.
#[tokio::test]
async fn an_end_inside_a_call_keeps_the_steps_before_it() {
    for code in [
        "$now = array_map('hrtime', [true]);",
        "$now = array_map(fn ($n) => hrtime($n), [true]);",
        "$now = array_map(function ($n) { return array_map('hrtime', [$n]); }, [true]);",
        "spl_autoload_register(function ($name) {
             hrtime(true);
             if ($name === 'Late') { class_alias('Part1', $name); }
         });
         $r[] = get_class(new Late);",
        // Two loads in each other, and the second loader for both.
        "spl_autoload_register(function ($name) use (&$r) { $r[] = \"asked for $name\"; });
         spl_autoload_register(function ($name) {
             if ($name === 'Outer') { new Inner; class_alias('Part1', $name); return; }
             hrtime(true);
             class_alias('Part2', $name);
         });
         $r[] = get_class(new Outer);",
        "$zero = 0;
         try { $r[] = 1 % $zero; } catch (DivisionByZeroError $e) { $r[] = $e->getMessage(); }",
    ] {
        let dir = site("$r = ['boot'];");
        std::fs::write(dir.path().join("after.php"), format!("<?php {code}")).unwrap();
        let worker = Runtime::new().web_worker(0);
        let mut first = String::new();
        for n in 1..=4 {
            let got = answer(&worker, dir.path(), n).await;
            if let Some(php) = php(dir.path(), n) {
                assert_eq!(got, php, "PHP, request {n}: {code}");
            }
            let text = got.strip_suffix(&format!(" {n}")).expect(&got).to_owned();
            if n == 1 {
                first = text;
            } else {
                assert_eq!(text, first, "request {n}: {code}");
                assert!(covers(&worker, dir.path()), "request {n}: {code}");
            }
        }
    }
}

/// A failure of a `DependsOn::Success` function is also in the extension's
/// state, which the checkpoint does not have.
#[tokio::test]
async fn a_failure_that_leaves_a_trace_ends_it() {
    let dir = site("$r = preg_match('/./u', \"\\xff\");");
    std::fs::write(
        dir.path().join("after.php"),
        "<?php $r = [$r, preg_last_error_msg()];",
    )
    .unwrap();
    let worker = Runtime::new().web_worker(0);
    for n in 1..=3 {
        let got = answer(&worker, dir.path(), n).await;
        assert!(got.starts_with("[false,\"Malformed UTF-8"), "{got}");
        assert!(!covers(&worker, dir.path()));
    }
    ends("preg_match('/a/', 'a'); $r = 1;").await;
}

#[tokio::test]
async fn values_places_and_calls() {
    kept(
        "class Base {
             const NAME = 'base'; public static $made = 0; public $list = ['a' => [1]]; private $n = 1;
             static function make(...$more) { static::$made++; return new static(...$more); }
             function __construct(public int $x = 1, public ?Base $next = null) {}
             function __clone() { $this->x += 10; }
             function __get($name) { return \"no $name\"; }
             function __call($name, $values) { return [$name, $values]; }
             static function __callStatic($name, $values) { return [static::class, $name]; }
             function add() { $this->n++; $this->list['a'][] = $this->n; unset($this->list['b']); return $this; }
             function &place() { return $this->list; }
             function name() { return static::NAME; }
         }
         class Child extends Base { const NAME = 'child'; }
         function counter() { static $n = 5; return ++$n; }
         function named(int $a, int $b = 2, int ...$c) { return [$a, $b, $c, func_num_args()]; }
         $one = Child::make(x: 3); $two = clone $one; $two->add()->add();
         $place = &$two->place(); $place['z'] = 1;
         $a = ['k' => ['v' => 1]]; $b = &$a['k']['v']; $b++; $c = [&$b, 'r' => &$b]; $b .= 'x';
         foreach ($a as &$row) { $row['w'] = (string) 1.5; } unset($row);
         $i = 3; $i--; $i += 2.5; $sum = 0; for ($j = 0; $j < 5; $j++) { $sum += $j; }
         $name = $one->name(...);
         $r = [
             $one, $two, $one->missing, $one->call(1, 2), Child::other(), Base::$made, $a, $c, $i, $sum,
             counter() + counter(), named(b: 4, a: 1), named(...[1, 2], ...[3, 4]), [...[1, 2], ...['q' => 3]],
             isset($a['k']['v'], $a['x']), isset($sum), $name(), (int) '12', (array) 'a', (bool) $one,
             get_object_vars($one), call_user_func([$one, 'name']),
             Closure::fromCallable([$one, 'name'])(), (fn () => $this->n)->bindTo($two, Base::class)(),
         ];",
    )
    .await;
}

/// The fork copies the state of these, and their constructors and methods say
/// what they depend on.
#[tokio::test]
async fn objects_of_built_in_classes() {
    kept(
        "class Pipe extends SplStack { public $name = 'p'; }
         $queue = new SplQueue; $queue->enqueue('a'); $queue->enqueue('b'); $queue[] = 'c';
         $pipe = new Pipe; $pipe->push(1); $pipe->push(2);
         $class = new ReflectionClass($pipe);
         $r = [$queue->dequeue(), count($queue), $pipe->top(), $pipe->isEmpty(), $class->getShortName()];",
    )
    .await;
    for made in [
        "new DateTime",
        "new ArrayObject([1])",
        "new Exception('x')",
        "new Random\\Randomizer",
    ] {
        ends(&format!("$object = {made}; $r = 1;")).await;
    }
}

/// Handlers and settings are the VM's: each request has them once.
#[tokio::test]
async fn handlers_and_settings() {
    let dir = site(
        "$seen = [];
         set_error_handler(function ($level, $text) use (&$seen) { $seen[] = $text; return true; });
         set_exception_handler(function ($error) { echo 'caught ', $error->getMessage(); });
         register_shutdown_function(function (string $name) use (&$seen) { echo ' ', $name, count($seen); }, 'end');
         $old = [ini_set('display_errors', '0'), ini_set('precision', '5'), ini_set('no.such', '1')];
         error_reporting(E_ALL & ~E_NOTICE);
         $r = 1;",
    );
    std::fs::write(
        dir.path().join("index.php"),
        "<?php require __DIR__.'/boot.php'; require __DIR__.'/after.php';
         microtime(); echo $undefined, ini_get('display_errors'), ini_get('precision'), 1 / 3,
             $old[2] === false ? 'f' : 't', error_reporting(), ' ';
         throw new Exception('q' . ($_GET['q'] ?? getenv('Q')));",
    )
    .unwrap();
    let worker = Runtime::new().web_worker(0);
    for n in 1..=3 {
        let expected = format!("050.33333f30711 caught q{n} end1");
        if let Some(php) = php(dir.path(), n) {
            assert_eq!(php, expected);
        }
        assert_eq!(answer(&worker, dir.path(), n).await, expected);
        assert!(covers(&worker, dir.path()));
    }
    for setting in [
        "max_execution_time",
        "memory_limit",
        "mbstring.language",
        "pcre.jit",
    ] {
        ends(&format!("ini_set('{setting}', '0'); $r = 1;")).await;
    }
    ends("trigger_error('x'); $r = 1;").await;
}

/// `$_ENV` and the keys of `$_SERVER` that no request can fill are the
/// worker's environment. Nothing of the request stays in the checkpoint.
#[tokio::test]
async fn the_environment_but_not_the_request() {
    kept(
        "$_ENV['APP_MADE'] = 'env'; $key = 'APP_KEY'; $exists = 'array_key_exists';
         $r = [
             $_ENV['APP_MADE'], $_ENV['APP_NONE'] ?? 'none', isset($_ENV['APP_NONE']),
             $_SERVER['APP_NONE'] ?? 'none', isset($_SERVER['APP_NONE']), $_SERVER[$key] ?? 'none',
             $exists('APP_NONE', $_SERVER), $exists('APP_MADE', $_ENV),
         ];",
    )
    .await;
    for read in [
        "$_SERVER['HTTP_X_ID'] ?? 0",
        "isset($_SERVER['HTTP_NOT_SENT'])",
        "$_SERVER['REQUEST_METHOD'] ?? 0",
        "$_SERVER['REMOTE_ADDR'] ?? 0",
        "$_SERVER['CONTENT_TYPE'] ?? 0",
        "count($_SERVER)",
        "$exists('HTTP_X_ID', $_SERVER)",
        "$last('APP_NONE', $_SERVER)",
        "array_key_last($_SERVER)",
        "$_GET['q'] ?? 0",
        "isset($_COOKIE['secret'])",
        "$GLOBALS['_GET']",
    ] {
        ends(&format!(
            "$exists = 'array_key_exists'; $last = 'in_array'; $r = {read};"
        ))
        .await;
    }
    ends("$_SERVER['APP_NONE'] = 1; $r = 1;").await;
    ends("$all = &$_SERVER; $r = 1;").await;
}

/// The read of an allowed key goes through a register that then holds all of
/// `$_SERVER`. Debug builds check that the copy does not have it.
#[tokio::test]
async fn no_input_stays_in_a_register() {
    let dir = site(
        "function read() { $r = $_SERVER['APP_NONE'] ?? 'none'; require __DIR__.'/after.php'; $now = microtime(); return $r; } $r = read();",
    );
    let worker = Runtime::new().web_worker(0);
    for n in 1..=3 {
        assert_eq!(
            answer(&worker, dir.path(), n).await,
            format!("\"none\" {n}")
        );
        assert!(covers(&worker, dir.path()));
    }
}
