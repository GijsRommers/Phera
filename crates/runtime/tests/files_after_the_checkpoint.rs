//! A worker keeps what the call and property sites of a file found for the
//! next request that loads the file. No request may notice: each scenario
//! answers what PHP answers, in every order of requests.
#![cfg(unix)]
use phera_runtime::{HttpRequest, Runtime, WebWorker};
use std::path::Path;

/// A site whose requests share a checkpoint: `boot.php` runs before it, and
/// `rest` after it, with the request's number in `$n`.
fn site(boot: &str, rest: &str, files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |name: &str, code: &str| {
        std::fs::write(root.join(name), format!("<?php {code}")).unwrap();
    };
    write(
        "index.php",
        &format!("require __DIR__.'/boot.php'; $n = (int) ($_GET['q'] ?? getenv('Q')); {rest}"),
    );
    let mut bootstrap = String::new();
    for part in 0..7 {
        write(
            &format!("part{part}.php"),
            &format!("class Part{part} {{}}"),
        );
        bootstrap.push_str(&format!("require __DIR__.'/part{part}.php'; "));
    }
    write("boot.php", &format!("{bootstrap}{boot}"));
    for (name, code) in files {
        write(name, code);
    }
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
        .args([
            "-n",
            "-d",
            "display_errors=1",
            "-d",
            "html_errors=0",
            "index.php",
        ])
        .env("Q", n.to_string())
        .current_dir(root)
        .output()
        .unwrap();
    Some(String::from_utf8(output.stdout).unwrap())
}

/// Requests in an order that lets each of them follow each other one.
const ORDER: [u32; 14] = [1, 1, 2, 2, 1, 3, 1, 2, 3, 3, 2, 1, 1, 2];

/// Runs the requests one after the other, then together.
async fn check(dir: &tempfile::TempDir, expected: [&str; 3]) {
    let root = dir.path();
    let expected = |n: u32| expected[n as usize - 1];
    for n in 1..=3 {
        if let Some(php) = php(root, n) {
            assert_eq!(php, expected(n), "PHP, request {n}");
        }
    }
    let worker = Runtime::new().web_worker(0);
    for n in ORDER {
        assert_eq!(answer(&worker, root, n).await, expected(n), "request {n}");
    }
    assert!(
        worker.fork_snapshot(&root.join("index.php")).is_some(),
        "the requests share a checkpoint"
    );
    let answers =
        futures_util::future::join_all(ORDER.map(async |n| (n, answer(&worker, root, n).await)));
    for (n, got) in answers.await {
        assert_eq!(got, expected(n), "request {n} among others");
    }
}

#[tokio::test]
async fn two_files_that_declare_one_name_keep_their_own_answers() {
    let dir = site(
        "function early($t) { return $t->value.$t->name().$t->text; }",
        "require __DIR__.'/late.php';
         require __DIR__.($n === 1 ? '/one.php' : ($n === 2 ? '/two.php' : '/three.php'));
         $t = new Thing;
         for ($i = 0; $i < 3; $i++) echo early($t), late($t), ' ';
         echo $t instanceof Named ? 'named' : 'plain';",
        &[
            (
                "late.php",
                "interface Named {}
                function late(Thing $t) { $t->value++; return $t->value.$t->name().$t->text; }",
            ),
            (
                "one.php",
                "class Thing implements Named { public $value = 1; public $text = 'a';
                function name() { return 'one'; } }",
            ),
            (
                "two.php",
                "class Thing { public $text = 'b'; public $value = 20;
                function name() { return $this->text; } }",
            ),
            (
                "three.php",
                "class Thing { public $text = 'c'; private $values = ['value' => 300];
                function __get($name) { return $this->values[$name]; }
                function __set($name, $value) { $this->values[$name] = $value; }
                function __call($name, $arguments) { return \"<$name>\"; } }",
            ),
        ],
    );
    check(
        &dir,
        [
            "1onea2onea 2onea3onea 3onea4onea named",
            "20bb21bb 21bb22bb 22bb23bb plain",
            "300<name>c301<name>c 301<name>c302<name>c 302<name>c303<name>c plain",
        ],
    )
    .await;
}

#[tokio::test]
async fn classes_of_one_request_leave_nothing_behind() {
    let dir = site(
        "function early($o) { return $o->v.$o->get(); }",
        "require __DIR__.'/late.php';
         if ($n === 1) eval('class E { public $v = 1; public $w = 2; function get() { return $this->w; } }');
         if ($n === 2) eval('class E { public $w = 3; public $v = 4; function get() { return \"two\"; } }');
         if ($n === 3) eval('class E { public $u; public $w = 5; private $v = 6;
             function get() { return peek($this, fn($o) => $o->v); } function __get($name) { return \"hidden\"; } }');
         echo early(new E), late(new E), ' ';
         $o = $n === 1
             ? new class { public $v = 7; function get() { return 'x'; } }
             : new class { public $w = 8; public $v = 9; function get() { return $this->w; } };
         echo early($o), late($o), ' ', early(boxed($n)), late(boxed($n));",
        &[(
            "late.php",
            "function late($o) { $s = ''; for ($i = 0; $i < 3; $i++) $s .= $o->v.$o->get(); return $s; }
             function peek($o, $f) { return $f->call($o, $o); }
             function boxed($n) {
                 return $n === 2
                     ? new class($n) { function __construct(public $v) {} function get() { return 'P'; } }
                     : new class($n) { public $a = 1; public $v; function __construct($v) { $this->v = $v * 2; }
                           function get() { return $this->a; } };
             }",
        )],
    );
    check(
        &dir,
        [
            "12121212 7x7x7x7x 21212121",
            "4two4two4two4two 98989898 2P2P2P2P",
            "hidden6hidden6hidden6hidden6 98989898 61616161",
        ],
    )
    .await;
}

#[tokio::test]
async fn statics_and_constants_start_fresh() {
    let dir = site(
        "class Counter { static $n = 0; static function up() { return ++static::$n; } }",
        "define('LEVEL', $n * 10);
         $files = $n === 2 ? ['b', 'a'] : ['a', 'b'];
         foreach ($files as $file) require __DIR__.\"/$file.php\";
         for ($i = 0; $i < 3; $i++) echo A::next(), B::next(), tick(), level(), Suit::first()->name, ' ';
         echo A::$list['k'] ?? '-', B::$list['k'] ?? '-', Counter::up();
         A::$list['k'] = $n;",
        &[
            ("a.php", "class A { static $x = 5; static $list = []; const STEP = LEVEL;
                static function next() { self::$x += self::STEP; return static::$x; } }
                function tick() { static $t = 0; static $made = new ArrayObject; $made[] = 1; return ++$t + count($made); }"),
            ("b.php", "class B extends Counter { static $pad = 'p'; static $x = 'q'; static $list = [];
                static function next() { return self::up().self::$x.static::$pad; } }
                enum Suit { case Hearts; const TOP = self::Hearts;
                    static function first() { return self::TOP; } }
                function level() { return LEVEL; }"),
        ],
    );
    check(
        &dir,
        [
            "151qp210Hearts 252qp410Hearts 353qp610Hearts --4",
            "251qp220Hearts 452qp420Hearts 653qp620Hearts --4",
            "351qp230Hearts 652qp430Hearts 953qp630Hearts --4",
        ],
    )
    .await;
}

#[tokio::test]
async fn a_name_means_what_this_request_declared() {
    let dir = site(
        "require __DIR__.'/early.php';",
        "require __DIR__.'/late.php';
         if ($n === 2) require __DIR__.'/functions.php';
         if ($n === 3) class_alias('Real', 'Other');
         for ($i = 0; $i < 2; $i++) {
             echo App\\early('abc'), App\\late('abc'), ' ';
             echo App\\kind(new Real), class_exists('Other', false) ? 'y' : 'n', ' ';
         }
         if ($n !== 1 && !class_exists('Other', false)) require __DIR__.'/other.php';
         echo App\\kind(new Real);
         if ($n > 1) echo App\\make();",
        &[
            (
                "early.php",
                "namespace App; function early($s) { return strlen($s); }",
            ),
            (
                "late.php",
                "namespace App; function late($s) { return strlen($s); }
                function kind($o) { return ($o instanceof \\Other ? 'other' : 'real').$o->tag(); }
                function make() { $o = new \\Other; return get_class($o).$o->tag(); }",
            ),
            (
                "functions.php",
                "namespace App; function strlen($s) { return 'mine'; }",
            ),
            (
                "other.php",
                "class Other { function tag() { return '?'; } }",
            ),
            ("real.php", ""),
        ],
    );
    std::fs::write(
        dir.path().join("part0.php"),
        "<?php class Real { function tag() { return '!'; } }",
    )
    .unwrap();
    check(
        &dir,
        [
            "33 real!n 33 real!n real!",
            "minemine real!n minemine real!n real!Other?",
            "33 other!y 33 other!y other!Real!",
        ],
    )
    .await;
}

#[tokio::test]
async fn a_request_that_ends_early_leaves_only_finished_answers() {
    let dir = site(
        "",
        "require __DIR__.'/late.php';
         $a = new Node('a', $n); $b = new Node('b', $n);
         echo $a->go(3), $b->go(3), ' ';
         unset($a);
         echo 'end ';",
        &[(
            "late.php",
            "class Node {
                private $child;
                function __construct(public string $name, private int $n) {}
                function go(int $depth) {
                    if ($depth === 0) return $this->leave();
                    $this->child ??= new Node($this->name.$depth, $this->n);
                    return $this->child->go($depth - 1);
                }
                private function leave() {
                    if ($this->n === 2) { echo 'exit '; exit; }
                    if ($this->n === 3) { try { throw new Exception($this->name); } finally { echo 'thrown '; } }
                    return $this->name;
                }
                function __destruct() { echo '~', $this->name, ' '; }
             }
             set_exception_handler(function ($e) { echo 'caught ', $e->getMessage(), ' '; });",
        )],
    );
    check(
        &dir,
        [
            "a321b321 ~a ~a3 ~a32 ~a321 end ~b ~b3 ~b32 ~b321 ",
            "exit ~b ~a ~a3 ~a32 ~a321 ",
            "thrown caught a321 ~b ~a ~a3 ~a32 ~a321 ",
        ],
    )
    .await;
}

#[tokio::test]
async fn a_class_that_warns_when_it_is_declared_warns_every_time() {
    let dir = site(
        "set_error_handler(function ($code, $text) { echo 'D'; return true; });",
        "require __DIR__.'/late.php';
         if ($n === 2) { require __DIR__.'/base2.php'; } else { require __DIR__.'/base.php'; }
         require __DIR__.'/child.php';
         $c = new Child; $c['k'] = $n;
         for ($i = 0; $i < 2; $i++) echo use_it($c), ' ';",
        &[
            ("late.php", "trait Tells { public $told = 't'; function tell() { return $this->told; } }
                function use_it($c) { return $c['k'].$c->own().$c->tell().$c->extra; }"),
            ("base.php", "class Base implements ArrayAccess { use Tells; private $d = []; public $extra = 'one';
                function offsetGet($k) { return $this->d[$k]; } function offsetSet($k, $v) { $this->d[$k] = $v; }
                function offsetExists($k) { return true; } function offsetUnset($k) {} }"),
            ("base2.php", "class Base implements ArrayAccess { public $extra = 'two'; use Tells; private $d = [];
                function offsetGet($k) { return -$this->d[$k]; } function offsetSet($k, $v) { $this->d[$k] = $v; }
                function offsetExists($k) { return true; } function offsetUnset($k) {}
                function tell() { return 'T'; } }"),
            ("child.php", "class Child extends Base { function own() { return parent::tell().$this->extra; } }"),
        ],
    );
    check(
        &dir,
        [
            "DDDD1tonetone 1tonetone ",
            "DDDD-2TtwoTtwo -2TtwoTtwo ",
            "DDDD3tonetone 3tonetone ",
        ],
    )
    .await;
}

#[tokio::test]
async fn one_class_below_different_parents_is_a_class_of_its_own() {
    let dir = site(
        "",
        "require __DIR__.\"/base$n.php\"; require __DIR__.'/late.php';
         $a = new Leaf; $b = new Other;
         for ($i = 0; $i < 3; $i++) echo $a->all(), ' ', $b->read(), ' ';",
        &[
            ("base1.php", "class Base { public $x = '1'; function id() { return 'A'; } }"),
            ("base2.php", "class Base { public $p = 0; public $x = '2'; public $q = 0;
                function id() { return 'B'.++$this->q; } }"),
            ("base3.php", "class Base { private $v = ['x' => '3']; function __get($n) { return $this->v[$n]; }
                static function id() { return 'C'.static::class; } }"),
            ("late.php", "abstract class Mid extends Base { public $m = 'm';
                    function read() { return $this->m.$this->x.$this->own().parent::id(); }
                    private function own() { return 'o'; }
                    function add() { $this->m .= '+'; return fn() => $this->m; } }
                class Leaf extends Mid { public $l = 'l';
                    function all() { return $this->l.$this->read().($this->add())(); } }
                class Other extends Mid { public $o = 5; private function own() { return 'never'; } }"),
        ],
    );
    check(
        &dir,
        [
            "lm1oAm+ m1oA lm+1oAm++ m1oA lm++1oAm+++ m1oA ",
            "lm2oB1m+ m2oB1 lm+2oB2m++ m2oB2 lm++2oB3m+++ m2oB3 ",
            "lm3oCLeafm+ m3oCOther lm+3oCLeafm++ m3oCOther lm++3oCLeafm+++ m3oCOther ",
        ],
    )
    .await;
}

/// One file declares its class below another parent, next to an `eval()` or
/// not at all, and its methods keep to the class of the request.
#[tokio::test]
async fn methods_belong_to_the_class_of_this_request() {
    let dir = site(
        "class First { private $s = 'first'; function load($f) { return include $f; } }
         class Second { private $s = 'second'; function load($f) { return include $f; } }",
        "if ($n === 2) eval('class Moved { function at() { return __CLASS__; } }');
         require __DIR__.\"/base$n.php\"; require __DIR__.'/late.php'; require_once __DIR__.'/./late.php';
         if ($n === 3) { eval('function other() { return new class { private $h = 9; function at() { return $this->h; } }; }'); }
         echo $n === 2 ? (new Moved)->at() : '', $n === 3 ? other()->at() : '', ' ';
         for ($i = 0; $i < 3; $i++) echo (new Leaf)->go($i), ' ';
         echo $n === 3 ? pick() : (new Pick)->pick(), ' ';
         $scoped = __DIR__.'/scoped.php';
         echo $n === 2 ? (include $scoped) : (new ($n === 1 ? 'First' : 'Second'))->load($scoped), ' ';
         echo (new Second)->load($scoped), ' ', count(get_included_files());",
        &[
            ("base1.php", "class Base { private $own = 'A'; protected function up() { return $this->own; } }"),
            ("base2.php", "class Base { protected $own = 'B'; private static $c = 0;
                protected function up() { return $this->own.++self::$c; } }"),
            ("base3.php", "trait Ups { private $own = 'T'; protected function up() { return $this->own.self::class; } }
                class Base { use Ups; }"),
            ("late.php", "class Leaf extends Base { private $v = 'v'; private static $made = 0;
                    public $twice { get => $this->v.$this->v.self::$made; }
                    function go($i) { self::$made++; $sum = 0;
                        for ($j = 0; $j < 300; $j++) $sum += $this->step($j);
                        return parent::up().$this->twice.(fn() => $this->v)().$sum; }
                    private function step($j) { return $j & 1; } }
                if ($n !== 3) { class Pick { private $p = 'picked'; function pick() { return $this->p; } } }
                else { function pick() { return isset($this) ? 'this' : 'function'; } }"),
            ("scoped.php", "return isset($this) ? $this->s.self::class : 'none';"),
        ],
    );
    check(
        &dir,
        [
            " Avv1v150 Avv2v150 Avv3v150 picked firstFirst secondSecond 12",
            "Moved B1vv1v150 B2vv2v150 B3vv3v150 picked none secondSecond 12",
            "9 TBasevv1v150 TBasevv2v150 TBasevv3v150 function secondSecond secondSecond 12",
        ],
    )
    .await;
}

#[tokio::test]
async fn an_edited_file_takes_its_old_answers_with_it() {
    let dir = site(
        "function early($o) { return $o->b.$o->get(); }",
        "require __DIR__.'/late.php'; require __DIR__.'/model.php';
         echo early(new Model), late(new Model);",
        &[
            ("late.php", "function late($o) { return $o->b.$o->get(); }"),
            ("model.php", ""),
        ],
    );
    let root = dir.path();
    let worker = Runtime::new()
        .with_startup_ini(vec![("opcache.revalidate_freq".into(), "0".into())])
        .web_worker(0);
    for version in 0..6 {
        // Another place for `$b`, and other functions before `get()`.
        let padding: String = (0..version)
            .map(|i| format!("public $p{i} = 'p'; function f{i}() {{ return 'f'; }} "))
            .collect();
        std::fs::write(
            root.join("model.php"),
            format!("<?php class Model {{ {padding} public $b = {version}; function get() {{ return 'g{version}'; }} }}"),
        )
        .unwrap();
        for _ in 0..3 {
            let expected = format!("{version}g{version}").repeat(2);
            assert_eq!(answer(&worker, root, 1).await, expected);
        }
        let together = futures_util::future::join_all((0..4).map(|_| answer(&worker, root, 1)));
        for got in together.await {
            assert_eq!(got, format!("{version}g{version}").repeat(2));
        }
    }
}

#[tokio::test]
async fn files_are_included_from_every_place() {
    let dir = site(
        "final class Alive { function __construct(public string $name) {}
             function __destruct() { echo \"~{$this->name} \"; } }
         function value($file) { $v = 'local'; return [include $file, $v, $added ?? 'none']; }
         function each($files) { foreach ($files as $file) yield $file => include $file; }",
        "if ($n > 1) $alive = new Alive('last');
         spl_autoload_register(function ($class) use ($n) {
             if ($n === 3) $local = new Alive(\"loading-$class\");
             include __DIR__.\"/$class.php\";
         });
         $files = [__DIR__.'/line.php', __DIR__.'/value.php'];
         echo json_encode(value($files[1])), ' ';
         echo json_encode([include_once $files[1], include_once __DIR__.'/once.php',
             include_once __DIR__.'/once.php', require_once __DIR__.'/once.php']), ' ';
         foreach (each($files) as $file => $v) echo basename($file), json_encode($v), ' ';
         echo json_encode(array_map(fn ($f) => include $f, $files)), \"\\n\";
         try { value(__DIR__.'/throws.php'); } catch (Exception $e) {
             echo $e->getMessage(), ' ', basename($e->getFile()), ':', $e->getLine(), ' ';
             foreach ($e->getTrace() as $f) echo $f['function'], isset($f['args']) ? count($f['args']) : '', ' ';
         }
         try { new Broken; } catch (Error $e) {
             echo $e->getMessage(), ' ', basename($e->getFile()), ':', $e->getLine(), \"\\n\";
         }
         echo (new Child)->name(), ' ', Child::LIMIT, ' ', $n === 2 ? Other::$count++ : 'no', ' ',
             $n === 2 ? Other::$count : '', \"\\n\";
         if (!function_exists('helper')) include __DIR__.'/helper.php';
         echo helper(), ' ', @include __DIR__.'/missing.php', \"\\n\";
         echo implode(',', array_slice(array_map('basename', get_included_files()), 9)), \"\\n\";",
        &[
            ("value.php", "$v = 'changed'; $added = __LINE__; return basename(__FILE__);"),
            ("once.php", "static $calls = 0; return ++$calls;"),
            ("line.php", "\n\nreturn [__LINE__, basename(__DIR__) !== '', isset($v)];"),
            ("throws.php", "\n$x = new Alive('in-file');\nthrow new Exception('thrown');"),
            ("Broken.php", "\nclass Broken extends Nowhere {}"),
            ("Nowhere.php", "class Elsewhere {} echo 'nowhere ';"),
            ("Child.php", "class Child extends Base implements Named {
                const LIMIT = self::ONE + 1;
                function name(): string { return parent::name().'-child'; } }"),
            ("Base.php", "abstract class Base { const ONE = 1;
                function name(): string { return static::class; } }"),
            ("Named.php", "interface Named { function name(): string; }"),
            ("Other.php", "class Other { static $count = Child::LIMIT; }"),
            ("helper.php", "function helper() { return __FUNCTION__.__LINE__; }"),
        ],
    );
    let page = |loading: [&str; 2], count: &str, other: &str, last: &str| {
        format!(
            "[\"value.php\",\"changed\",1] [true,1,true,true] line.php[3,true,false] \
             value.php\"value.php\" [[3,true,false],\"value.php\"]\n\
             ~in-file thrown throws.php:3 include value1 nowhere {}\
             Class \"Nowhere\" not found Broken.php:2\n\
             {}Child-child 2 {count}\nhelper1 \n\
             value.php,once.php,line.php,throws.php,Broken.php,Nowhere.php,\
             Child.php,Base.php,Named.php,{other}helper.php\n{last}",
            loading[0], loading[1],
        )
    };
    let loading = [
        "~loading-Nowhere ~loading-Broken ",
        "~loading-Base ~loading-Named ~loading-Child ",
    ];
    check(
        &dir,
        [
            &page(["", ""], "no ", "", ""),
            &page(["", ""], "2 3", "Other.php,", "~last "),
            &page(loading, "no ", "", "~last "),
        ],
    )
    .await;
}

/// Tells every warning and error with its place and the calls around it. Left
/// out are three things in which Phera differs from PHP wherever a file comes
/// from: the line that a failed `include` has in the trace of its own warning,
/// the default `include_path`, and the words of a `ParseError`.
const TELLING: &str = "function told($frames) { $told = '';
        foreach ($frames as $f) $told .= ' '.$f['function'].'@'.basename($f['file'] ?? '-').':'.($f['line'] ?? 0)
            .(isset($f['args']) ? '('.count($f['args']).')' : '');
        return str_replace(__DIR__.'/', '', $told); }
    function caught(Throwable $e) { return get_class($e).' '.($e instanceof ParseError ? '' : $e->getMessage()).' '
        .basename($e->getFile()).':'.$e->getLine().told($e->getTrace()); }
    set_error_handler(function ($code, $text, $file, $line) {
        $frames = array_slice(debug_backtrace(), 1);
        if (str_starts_with($text, 'include(') && $frames[0]['function'] === 'include') array_shift($frames);
        $text = str_replace(__DIR__.'/', '', explode(' (include_path', $text)[0]);
        echo \"[$text \", basename($file), \":$line\", told($frames), \"]\\n\";
        return true; });";

#[tokio::test]
async fn an_included_file_fails_at_its_own_line() {
    let dir = site(
        TELLING,
        "spl_autoload_register(function ($class) use ($n) {
             $file = $class === 'Shared' ? \"Shared\".($n % 2) : $class;
             echo \"($file) \";
             include __DIR__.\"/$file.php\";
         });
         function load($file) { return include $file; }
         register_shutdown_function(function () { echo 'shutdown ', count(get_included_files()) - 9, \"\\n\"; });
         echo load(__DIR__.'/warns.php'), \"\\n\";
         foreach (['divides', 'broken', 'divides'] as $file) {
             try { load(__DIR__.\"/$file.php\"); } catch (Error $e) { echo caught($e), \"\\n\"; }
         }
         var_dump(load(__DIR__.'/gone.php'));
         for ($i = 0; $i < 2; $i++) {
             try { new Throws; } catch (Exception $e) { echo caught($e), ' ', class_exists('Half', false), \"\\n\"; }
         }
         echo load(__DIR__.'/maybe.php'), load(__DIR__.'/maybe.php'), ' ', Maybe::V, ' ',
             (new Shared)->from(), \"\\n\";
         if ($n === 3) new Exits;
         echo implode(',', array_slice(array_map('basename', get_included_files()), 9)), \"\\n\";",
        &[
            ("warns.php", "\necho $nowhere;\nreturn implode(',', [__LINE__, basename(__FILE__), basename(__DIR__) === basename(getcwd())]);"),
            ("divides.php", "\n\n$zero = 0;\nreturn 1 % $zero;"),
            ("broken.php", "\n\n$x = ;"),
            ("Throws.php", "\nif (!class_exists('Half', false)) { class Half {} }\nthrow new Exception('half');"),
            ("maybe.php", "if (!class_exists('Maybe', false)) {
                 if ($GLOBALS['n'] === 2) { class Maybe extends Part1 { const V = __LINE__; } }
                 else { class Maybe { const V = __LINE__; } }
                 return 'new';
             }"),
            ("Shared0.php", "class Shared { public $a = 1; function from() { return basename(__FILE__).$this->a; } }"),
            ("Shared1.php", "class Shared { public $b = 1; public $a = 2; function from() { return basename(__FILE__).$this->a; } }"),
            ("Exits.php", "class Unused {} echo 'bye '; exit(0); class Exits {}"),
        ],
    );
    let page = |kind: &str, last: &str| {
        let undefined = "[Undefined variable $nowhere warns.php:2 include@index.php:6(1) load@index.php:8(1)]\n3,warns.php,1\n";
        let divides = "DivisionByZeroError Modulo by zero divides.php:4 include@index.php:6 load@index.php:10(1)\n";
        let half = "(Throws) Exception half Throws.php:3 include@index.php:4 {closure:index.php:1}@index.php:14(1) 1\n";
        format!(
            "{undefined}{divides}ParseError  broken.php:3 load@index.php:10(1)\n{divides}\
             [include(gone.php): Failed to open stream: No such file or directory index.php:6 load@index.php:12(1)]\n\
             [include(): Failed opening 'gone.php' for inclusion index.php:6 load@index.php:12(1)]\n\
             bool(false)\n{half}{half}{kind}\n{last}"
        )
    };
    let files = "warns.php,divides.php,Throws.php,maybe.php";
    check(
        &dir,
        [
            &page(
                "new1 3 (Shared1) Shared1.php2",
                &format!("{files},Shared1.php\nshutdown 5\n"),
            ),
            &page(
                "new1 2 (Shared0) Shared0.php1",
                &format!("{files},Shared0.php\nshutdown 5\n"),
            ),
            &page("new1 3 (Shared1) Shared1.php2", "(Exits) bye shutdown 6\n"),
        ],
    )
    .await;
}

#[tokio::test]
async fn a_file_that_changes_or_disappears_is_noticed() {
    let dir = site(
        TELLING,
        "spl_autoload_register(function ($class) { include __DIR__.\"/$class.php\"; });
         function load($file) { return include $file; }
         for ($i = 0; $i < 2; $i++) echo json_encode(load(__DIR__.'/value.php')), \"\\n\";
         try { echo (new Model)->name, \"\\n\"; } catch (Error $e) { echo caught($e), \"\\n\"; }",
        &[],
    );
    let root = dir.path();
    let write = |name: &str, code: &str| std::fs::write(root.join(name), code).unwrap();
    let gone = |file: &str, place: &str| {
        format!(
            "[include({file}): Failed to open stream: No such file or directory {place}]\n\
             [include(): Failed opening '{file}' for inclusion {place}]\n"
        )
    };
    let missing = format!(
        "{0}false\n{0}false\n{1}Error Class \"Model\" not found index.php:4\n",
        gone("value.php", "index.php:2 load@index.php:3(1)"),
        gone(
            "Model.php",
            "index.php:1 {closure:index.php:1}@index.php:4(1)"
        ),
    );
    for freq in ["0", "1"] {
        let worker = Runtime::new()
            .with_startup_ini(vec![("opcache.revalidate_freq".into(), freq.into())])
            .web_worker(0);
        for step in 0..4 {
            let there = step != 2;
            if there {
                write("value.php", &format!("<?php return 'value {step}';"));
                write(
                    "Model.php",
                    &format!("<?php class Model {{ public $name = 'model {step}'; }}"),
                );
            } else {
                std::fs::remove_file(root.join("value.php")).unwrap();
                std::fs::remove_file(root.join("Model.php")).unwrap();
            }
            if freq == "1" {
                tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
            }
            let expected = if there {
                format!("\"value {step}\"\n\"value {step}\"\nmodel {step}\n")
            } else {
                missing.clone()
            };
            if let Some(php) = php(root, 1) {
                assert_eq!(php, expected, "PHP, step {step}");
            }
            for _ in 0..3 {
                assert_eq!(
                    answer(&worker, root, 1).await,
                    expected,
                    "step {step}, {freq}"
                );
            }
        }
    }
}
