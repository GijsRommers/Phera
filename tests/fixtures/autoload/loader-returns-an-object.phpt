--TEST--
What a loader returns is released before the load goes on
--FILE--
<?php
class Returned {
    function __construct(private string $name, private bool $throws = false) {}
    function __destruct() {
        echo "destruct {$this->name}\n";
        foreach (debug_backtrace() as $frame) echo '  ', $frame['class'] ?? '', $frame['type'] ?? '', $frame['function'], ' ', $frame['line'] ?? '-', "\n";
        if ($this->throws) throw new Exception("from {$this->name}");
    }
}
function returned() {
    return new Returned(...func_get_args());
}
function gen() {
    try { yield 1; } finally { echo "finally\n"; }
}
function declareIt($name) {
    eval("class $name { const C = 1; static function f() { return 'f'; } function __construct() { echo 'construct $name', \"\\n\"; } }");
}
function with(callable $code, callable ...$loaders) {
    foreach ($loaders as $loader) spl_autoload_register($loader);
    try {
        $code();
    } catch (Throwable $e) {
        do {
            echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), "\n", preg_replace('/^(#\d+) .*[\/\\\\]/m', '$1 ', $e->getTraceAsString()), "\n";
        } while ($e = $e->getPrevious());
    } finally {
        foreach ($loaders as $loader) spl_autoload_unregister($loader);
    }
    echo "--\n";
}
foreach ([false, true] as $throws) {
    $n = $throws ? 'B' : 'A';
    // Another loader comes after it.
    with(
        function () use ($n) { new ("{$n}1"); echo "after\n"; },
        function ($name) use ($throws) { echo "first $name\n"; return returned('of first', $throws); },
        function ($name) { echo "second $name\n"; declareIt($name); return returned('of second'); },
    );
    // It declares the class.
    with(
        function () use ($n) { new ("{$n}2"); echo "after\n"; },
        function ($name) use ($throws) { echo "only $name\n"; declareIt($name); return returned('of only', $throws); },
    );
    // It declares nothing.
    with(
        function () use ($n) { new ("{$n}3"); echo "after\n"; },
        function ($name) use ($throws) { echo "only $name\n"; return returned('of only', $throws); },
    );
    with(
        function () use ($n) { var_dump(class_exists("{$n}4")); echo "after\n"; },
        function ($name) use ($throws) { echo "only $name\n"; return returned('of only', $throws); },
        function ($name) use ($throws) { echo "second $name\n"; declareIt($name); return returned('of second', $throws); },
    );
    with(
        function () use ($n) { echo ("{$n}5")::f(), "\n"; echo constant("{$n}5::C"), "\n"; },
        function ($name) use ($throws) { echo "only $name\n"; declareIt($name); return [returned('in an array', $throws)]; },
    );
    // A class that needs the class.
    with(
        function () use ($n) { eval("class {$n}6 extends {$n}7 {}"); echo "after\n"; },
        function ($name) use ($throws) { echo "only $name\n"; declareIt($name); return returned('of only', $throws); },
    );
    // What the loader has in variables goes first.
    with(
        function () use ($n) { new ("{$n}8"); echo "after\n"; },
        function ($name) use ($throws) { $local = returned('local'); declareIt($name); return returned('result', $throws); },
    );
}
// It is not the last owner.
$kept = null;
with(
    function () { new C1; echo "after\n"; },
    function ($name) use (&$kept) { $kept = returned('kept'); return $kept; },
    function ($name) { declareIt($name); },
);
$kept = null;
// A generator that waits in a `try`.
with(
    function () { new C2; echo "after\n"; },
    function ($name) { echo "first\n"; $g = gen(); $g->current(); return $g; },
    function ($name) { echo "second\n"; declareIt($name); $g = gen(); $g->current(); return $g; },
);
// A loader in a loader.
with(
    function () { new D1; echo "after\n"; },
    function ($name) { echo "> $name\n"; if ($name === 'D1') new D2; declareIt($name); echo "< $name\n"; return returned("of $name"); },
);
--EXPECTF--
first A1
destruct of first
  Returned->__destruct 36
  {closure:%s:36} 22
  with 35
second A1
destruct of second
  Returned->__destruct 36
  {closure:%s:36} 22
  with 35
construct A1
after
--
only A2
destruct of only
  Returned->__destruct 42
  {closure:%s:42} 22
  with 41
construct A2
after
--
only A3
destruct of only
  Returned->__destruct 47
  {closure:%s:47} 22
  with 46
Error: Class "A3" not found 47
#0 loader-returns-an-object.php:47}()
#1 loader-returns-an-object.php(46): with(Object(Closure), Object(Closure))
#2 {main}
--
only A4
destruct of only
  Returned->__destruct -
  class_exists 51
  {closure:%s:51} 22
  with 50
second A4
destruct of second
  Returned->__destruct -
  class_exists 51
  {closure:%s:51} 22
  with 50
bool(true)
after
--
only A5
destruct in an array
  Returned->__destruct 56
  {closure:%s:56} 22
  with 55
f
1
--
only A7
destruct of only
  Returned->__destruct 1
  eval 61
  {closure:%s:61} 22
  with 60
after
--
destruct local
  Returned->__destruct 66
  {closure:%s:66} 22
  with 65
destruct result
  Returned->__destruct 66
  {closure:%s:66} 22
  with 65
construct A8
after
--
first B1
destruct of first
  Returned->__destruct 36
  {closure:%s:36} 22
  with 35
Exception: from of first 7
#0 loader-returns-an-object.php(36): Returned->__destruct()
#1 loader-returns-an-object.php:36}()
#2 loader-returns-an-object.php(35): with(Object(Closure), Object(Closure), Object(Closure))
#3 {main}
--
only B2
destruct of only
  Returned->__destruct 42
  {closure:%s:42} 22
  with 41
Exception: from of only 7
#0 loader-returns-an-object.php(42): Returned->__destruct()
#1 loader-returns-an-object.php:42}()
#2 loader-returns-an-object.php(41): with(Object(Closure), Object(Closure))
#3 {main}
--
only B3
destruct of only
  Returned->__destruct 47
  {closure:%s:47} 22
  with 46
Exception: from of only 7
#0 loader-returns-an-object.php(47): Returned->__destruct()
#1 loader-returns-an-object.php:47}()
#2 loader-returns-an-object.php(46): with(Object(Closure), Object(Closure))
#3 {main}
--
only B4
destruct of only
  Returned->__destruct -
  class_exists 51
  {closure:%s:51} 22
  with 50
Exception: from of only 7
#0 [internal function]: Returned->__destruct()
#1 loader-returns-an-object.php(51): class_exists('B4')
#2 loader-returns-an-object.php:51}()
#3 loader-returns-an-object.php(50): with(Object(Closure), Object(Closure), Object(Closure))
#4 {main}
--
only B5
destruct in an array
  Returned->__destruct 56
  {closure:%s:56} 22
  with 55
Exception: from in an array 7
#0 loader-returns-an-object.php(56): Returned->__destruct()
#1 loader-returns-an-object.php:56}()
#2 loader-returns-an-object.php(55): with(Object(Closure), Object(Closure))
#3 {main}
--
only B7
destruct of only
  Returned->__destruct 1
  eval 61
  {closure:%s:61} 22
  with 60
Exception: from of only 7
#0 loader-returns-an-object.php(61) : eval()'d code(1): Returned->__destruct()
#1 loader-returns-an-object.php(61): eval()
#2 loader-returns-an-object.php:61}()
#3 loader-returns-an-object.php(60): with(Object(Closure), Object(Closure))
#4 {main}
--
destruct local
  Returned->__destruct 66
  {closure:%s:66} 22
  with 65
destruct result
  Returned->__destruct 66
  {closure:%s:66} 22
  with 65
Exception: from result 7
#0 loader-returns-an-object.php(66): Returned->__destruct()
#1 loader-returns-an-object.php:66}()
#2 loader-returns-an-object.php(65): with(Object(Closure), Object(Closure))
#3 {main}
--
construct C1
after
--
destruct kept
  Returned->__destruct 77
first
finally
second
finally
construct C2
after
--
> D1
> D2
< D2
destruct of D2
  Returned->__destruct 87
  {closure:%s:87} 86
  {closure:%s:86} 22
  with 85
construct D2
< D1
destruct of D1
  Returned->__destruct 86
  {closure:%s:86} 22
  with 85
construct D1
after
--
