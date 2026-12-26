//! What `exit` lets go of while a constructor or a built-in's callback runs:
//! an object whose constructor did not finish gets no destructor, as after an
//! exception, and a built-in gives its caller what it does then. The expected
//! output is what PHP 8.5 prints (`php -n`).

use phera_runtime::Runtime;

const SCRIPTS: &[(&str, &str, &str)] = &[
    (
        "new",
        r#"class L { function __construct() { echo "leaving\n"; exit; } function __destruct() { echo "destructed\n"; } }
new L;"#,
        "leaving\n",
    ),
    (
        "returned new",
        r#"class L { public function __construct($a) { echo "leaving\n"; exit; } function __destruct() { echo "destructed\n"; } }
function f() { return new L(1); } f();"#,
        "leaving\n",
    ),
    (
        "an argument of new",
        r#"class L { public function __construct($a) {} function __destruct() { echo "destructed\n"; } }
function q() { echo "leaving\n"; exit; } new L(q());"#,
        "leaving\n",
    ),
    (
        "ReflectionClass::newInstance",
        r#"class L { public function __construct($a) { echo "leaving $a\n"; if ($a > 1) { exit; } } function __destruct() { echo "destructed\n"; } }
$c = (new ReflectionClass('L')); $x = $c->newInstance(1); $c->newInstance(2);"#,
        "leaving 1\nleaving 2\ndestructed\n",
    ),
    (
        "ReflectionAttribute::newInstance",
        r#"#[Attribute] class L { public static $n = 0; public function __construct($a) { echo "leaving $a\n"; if (++self::$n > 1) { exit; } } function __destruct() { echo "destructed\n"; } }
#[L(1)] class T {} $a = (new ReflectionClass('T'))->getAttributes()[0]; $a->newInstance(); $a->newInstance();"#,
        "leaving 1\ndestructed\nleaving 1\n",
    ),
    (
        "call_user_func",
        r#"class D { function __construct(public $n) {} function __destruct() { echo "destructed $this->n\n"; } }
function f($a) { $x = new D("local"); echo "leaving\n"; exit; } $g = new D('global'); call_user_func('f', new D('argument'));"#,
        "leaving\ndestructed argument\ndestructed local\ndestructed global\n",
    ),
    (
        "usort",
        r#"class D { public $list = [3, 1, 2]; function __destruct() { echo json_encode($this->list), "\n"; } }
$d = new D; register_shutdown_function(function () use ($d) { echo "shutdown ", json_encode($d->list), "\n"; });
$n = 0; usort($d->list, function ($a, $b) use (&$n) { if (++$n > 1) { echo "leaving\n"; exit; } return $a <=> $b; });"#,
        "leaving\nshutdown [1,3,2]\n[1,3,2]\n",
    ),
    (
        "array_walk",
        r#"class D { public $list = [3, 1, 2]; function __destruct() { echo json_encode($this->list), "\n"; } }
$d = new D; array_walk($d->list, function (&$v, $k) { $v *= 2; if ($k > 0) { echo "leaving\n"; exit; } });"#,
        "leaving\n[6,2,2]\n",
    ),
    (
        "new in array_map",
        r#"class L { public $l; public function __construct($a) { $this->l = $a; echo "leaving\n"; exit; } function __destruct() { echo "destructed\n"; } }
class Done { function __destruct() { echo "done\n"; } }
array_map(fn ($it) => new L(new Done), [1, 2]);"#,
        "leaving\ndone\n",
    ),
    (
        "parent::__construct",
        r#"class P { function __construct() { echo "leaving\n"; exit; } function __destruct() { echo "destructed\n"; } }
class Q extends P { function __construct() { $GLOBALS['kept'] = $this; parent::__construct(); } }
register_shutdown_function(function () { echo get_class($GLOBALS['kept']), "\n"; }); new Q;"#,
        "leaving\nQ\n",
    ),
];

#[test]
fn exit_releases_what_php_releases() {
    let dir = tempfile::tempdir().expect("directory");
    for (name, code, expected) in SCRIPTS {
        let script = dir.path().join("exit.php");
        std::fs::write(&script, format!("<?php\n{code}\n")).expect("write");
        let result = Runtime::new()
            .run_file_blocking(&script, &[], None)
            .expect("run");
        assert_eq!(String::from_utf8_lossy(&result.output), *expected, "{name}");
    }
}
