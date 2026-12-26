--TEST--
Values that a constructor stores, replaces or leaves are released when PHP does
--FILE--
<?php
// Prints what `$body` writes on the first round, and how many of 300 rounds wrote it.
function rounds(callable $body) {
    $same = 0;
    for ($i = 0; $i < 300; $i++) {
        ob_start();
        try { $body(); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' on line ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
        $text = ob_get_clean();
        $first ??= $text;
        $same += $text === $first;
    }
    echo $first, "-- $same\n";
}

class D { function __construct(public $n) {} function __destruct() { echo "~{$this->n} "; } }
class One { public $a; function __construct($x, $y) { $this->a = $x; } }
class Last { public $a; function __construct($x, $y) { $this->a = $x; $this->a = $y; } }
class Both { function __construct(public $a, public $b) {} }
class Made { function __construct(public $a) {} function __destruct() { echo 'made '; } }
rounds(function () { $o = new One(new D('x'), new D('y')); echo "made\n"; });
rounds(function () { $o = new Last(new D('x'), new D('y')); echo "made\n"; });
rounds(function () { $o = new Both(new D('x'), new D('y')); echo "first\n"; $o = new Both(1, new D('z')); echo "second\n"; $o = null; echo "none\n"; });
rounds(function () { $d = new D('kept'); $o = new Both($d, $d); unset($o); echo "still\n"; $d = null; echo "\n"; });
rounds(function () { $o = new Made(new Made(1)); echo "-\n"; });
rounds(function () { new Both(new D('unused'), 1); echo "after\n"; });
rounds(function () { $o = new Both(new D('a'), 1); $o->a = 5; echo "int\n"; $o->a = new D('b'); $o->a = 1.5; echo "float\n"; $o->a = new D('c'); $o->a = null; echo "null\n"; });
function ids() { $a = new D('i'); $b = new Both($a, 2); $x = spl_object_id($b) - spl_object_id($a); unset($b); $c = new Both(1, 2); return [$x, spl_object_id($c) - spl_object_id($a)]; }
rounds(function () { echo json_encode(ids()), "\n"; });
--EXPECT--
~y made
~x -- 300
~x made
~y -- 300
first
~x ~y second
~z none
-- 300
still
~kept 
-- 300
-
made made -- 300
~unused after
-- 300
~a int
~b float
~c null
-- 300
~i [1,1]
-- 150
