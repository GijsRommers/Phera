--TEST--
A throw caught in a loop, through functions, methods and finally blocks
--FILE--
<?php
// Exceptions caught in the same frame, in callers, inside and around loops.
class A extends Exception {} class B extends A {} final class NotThrowable {}
function fail($k, ...$more) { $local = [$k]; if ($k % 3 == 0) throw new A("a$k", $k); if ($k % 3 == 1) throw new B("b$k"); throw new TypeError("t$k"); }
function middle($k) { foreach ([1, 2] as $x) { fail($k, $x); } }
function plain($k) { return fail($k) + 1; }
class C { public $v = 1; function __construct($k) { $this->v = 2; if ($k) fail($k); } function m($k) { return plain($k); } static function s($k) { return (new self(0))->m($k); } function __toString(): string { fail(1); } function __get($n) { fail(2); } }
function report($e) { echo get_class($e), ' ', $e->getMessage(), ' ', $e->getLine(), ' ', substr_count($e->getTraceAsString(), "\n"), "\n"; }
function run($round) {
    $log = [];
    for ($i = 0; $i < 6; $i++) {
        try { fail($i); } catch (B $e) { $log[] = "B$i"; } catch (A | TypeError $e) { $log[] = get_class($e) . $i; }
        try { middle($i); } catch (Throwable $e) { report($e); }
        try { echo "arg ", strlen('x' . plain($i)), "\n"; } catch (Throwable $e) { report($e); }
        try { $o = [1, new C($i + 1), 3]; } catch (Throwable $e) { report($e); }
        try { C::s($i); } catch (Exception $e) { report($e); } catch (Error $e) { echo 'error '; report($e); }
        foreach (['x' => 1, 'y' => 2] as $k => $v) {
            try { if ($v == 2) continue; foreach ([10, 20] as $w) { if ($w == 20) throw new A("$k$v$w"); } } catch (A $e) { report($e); }
            echo "$k$v ";
        }
        echo "\n";
        try { try { fail($i); } catch (B $e) { throw new A('again', 5, $e); } } catch (Throwable $e) { report($e); if ($e->getPrevious()) report($e->getPrevious()); }
        try { try { fail($i); } finally { echo "finally $i\n"; } } catch (Throwable $e) { report($e); }
        try { array_map('plain', [$i]); } catch (Throwable $e) { report($e); }
        try { @fail($i); } catch (Throwable $e) { report($e); }
        echo @$undefined, "still quiet?\n";
        try { echo new C(0); } catch (Throwable $e) { report($e); }
        try { echo (new C(0))->nope; } catch (Throwable $e) { report($e); }
        $f = function () use ($i) { fail($i); }; try { $f(); } catch (Throwable $e) { report($e); }
    }
    echo implode(',', $log), "\n";
    return $round;
}
run(1);
set_error_handler(function ($n, $m) { echo "[$m]\n"; return true; });
run(2);
try { throw new NotThrowable; } catch (Error $e) { report($e); }
try { throw 5; } catch (Error $e) { report($e); }
function &gen($n) { for ($i = 0; $i < $n; $i++) { try { yield $i; if ($i == 1) throw new A('in generator'); } catch (B $e) { echo 'no'; } } }
try { foreach (gen(3) as $v) echo $v; } catch (A $e) { report($e); }
class D { public function __construct(public $n) {} function __destruct() { echo "~{$this->n} "; } }
function holds($n) { $a = new D("$n a"); $b = new D("$n b"); fail($n); }
for ($i = 0; $i < 4; $i++) { try { $x = new D("x$i"); holds($i); } catch (Exception $e) { echo 'caught '; } catch (Error $e) { echo 'error '; } echo "next\n"; unset($e); }
function deep($n) { if ($n == 0) throw new A('bottom'); return deep($n - 1); }
try { deep(50); } catch (A $e) { report($e); }
function nested($n) { try { if ($n == 0) throw new B('b'); nested($n - 1); } catch (TypeError $e) { echo 'never'; } }
try { nested(5); } catch (A $e) { report($e); }
function rethrow() { try { fail(3); } catch (A $e) { throw $e; } }
for ($i = 0; $i < 3; $i++) try { rethrow(); } catch (A $e) { report($e); }
$ref = new A('ref'); $r = &$ref; try { throw $r; } catch (A $e) { var_dump($e === $ref); }
--EXPECT--
A a0 4 3
arg A a0 4 3
B b1 4 3
A a0 4 5
A x120 18 1
x1 
A a0 4 2
finally 0
A a0 4 2
A a0 4 4
A a0 4 2
still quiet?
B b1 4 3
TypeError t2 4 3
A a0 4 3
B b1 4 3
arg B b1 4 3
TypeError t2 4 3
B b1 4 5
A x120 18 1
x1 
A again 22 1
B b1 4 2
finally 1
B b1 4 2
B b1 4 4
B b1 4 2
still quiet?
B b1 4 3
TypeError t2 4 3
B b1 4 3
TypeError t2 4 3
arg TypeError t2 4 3
A a3 4 3
error TypeError t2 4 5
A x120 18 1
x1 
TypeError t2 4 2
finally 2
TypeError t2 4 2
TypeError t2 4 4
TypeError t2 4 2
still quiet?
B b1 4 3
TypeError t2 4 3
TypeError t2 4 3
A a3 4 3
arg A a3 4 3
B b4 4 3
A a3 4 5
A x120 18 1
x1 
A a3 4 2
finally 3
A a3 4 2
A a3 4 4
A a3 4 2
still quiet?
B b1 4 3
TypeError t2 4 3
A a3 4 3
B b4 4 3
arg B b4 4 3
TypeError t5 4 3
B b4 4 5
A x120 18 1
x1 
A again 22 1
B b4 4 2
finally 4
B b4 4 2
B b4 4 4
B b4 4 2
still quiet?
B b1 4 3
TypeError t2 4 3
B b4 4 3
TypeError t5 4 3
arg TypeError t5 4 3
A a6 4 3
error TypeError t5 4 5
A x120 18 1
x1 
TypeError t5 4 2
finally 5
TypeError t5 4 2
TypeError t5 4 4
TypeError t5 4 2
still quiet?
B b1 4 3
TypeError t2 4 3
TypeError t5 4 3
A0,B1,TypeError2,A3,B4,TypeError5
A a0 4 3
arg A a0 4 3
B b1 4 3
A a0 4 5
A x120 18 1
x1 
A a0 4 2
finally 0
A a0 4 2
A a0 4 4
A a0 4 2
[Undefined variable $undefined]
still quiet?
B b1 4 3
TypeError t2 4 3
A a0 4 3
B b1 4 3
arg B b1 4 3
TypeError t2 4 3
B b1 4 5
A x120 18 1
x1 
A again 22 1
B b1 4 2
finally 1
B b1 4 2
B b1 4 4
B b1 4 2
[Undefined variable $undefined]
still quiet?
B b1 4 3
TypeError t2 4 3
B b1 4 3
TypeError t2 4 3
arg TypeError t2 4 3
A a3 4 3
error TypeError t2 4 5
A x120 18 1
x1 
TypeError t2 4 2
finally 2
TypeError t2 4 2
TypeError t2 4 4
TypeError t2 4 2
[Undefined variable $undefined]
still quiet?
B b1 4 3
TypeError t2 4 3
TypeError t2 4 3
A a3 4 3
arg A a3 4 3
B b4 4 3
A a3 4 5
A x120 18 1
x1 
A a3 4 2
finally 3
A a3 4 2
A a3 4 4
A a3 4 2
[Undefined variable $undefined]
still quiet?
B b1 4 3
TypeError t2 4 3
A a3 4 3
B b4 4 3
arg B b4 4 3
TypeError t5 4 3
B b4 4 5
A x120 18 1
x1 
A again 22 1
B b4 4 2
finally 4
B b4 4 2
B b4 4 4
B b4 4 2
[Undefined variable $undefined]
still quiet?
B b1 4 3
TypeError t2 4 3
B b4 4 3
TypeError t5 4 3
arg TypeError t5 4 3
A a6 4 3
error TypeError t5 4 5
A x120 18 1
x1 
TypeError t5 4 2
finally 5
TypeError t5 4 2
TypeError t5 4 4
TypeError t5 4 2
[Undefined variable $undefined]
still quiet?
B b1 4 3
TypeError t2 4 3
TypeError t5 4 3
A0,B1,TypeError2,A3,B4,TypeError5
Error Cannot throw objects that do not implement Throwable 37 0
Error Can only throw objects 38 0
01A in generator 39 1
~0 a ~0 b caught next
~x0 ~1 a ~1 b caught next
~x1 ~2 a ~2 b error next
~x2 ~3 a ~3 b caught next
A bottom 44 51
B b 46 6
A a3 4 2
A a3 4 2
A a3 4 2
bool(true)
~x3
