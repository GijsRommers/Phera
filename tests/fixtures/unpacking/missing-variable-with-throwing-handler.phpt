--TEST--
Unpacking, delegating to and including a missing variable is refused after its handler threw
--FILE--
<?php
// PHP refuses the null of a variable that was never assigned even when the
// handler of the warning threw: that exception becomes the previous one.
function show($name, $run) {
    echo $name, ': ';
    try {
        var_dump($run());
    } catch (Throwable $e) {
        echo get_class($e), ' ', $e->getMessage(), ' on line ', $e->getLine();
        for ($p = $e->getPrevious(); $p; $p = $p->getPrevious()) echo ', previous ', get_class($p), ' ', $p->getMessage();
        echo "\n";
    }
}
function count_all(...$all) { return count($all); }
class Counter { public $n; function __construct(...$all) { $this->n = count($all); } static function of(...$all) { return count($all); } }
$runs = [
    'array' => function () { return [...$nope]; },
    'array between' => function () { return [1, ...$nope, 2]; },
    'function' => function () { return count_all(...$nope); },
    'after an argument' => function () { return count_all(1, ...$nope); },
    'built-in' => function () { return max(...$nope); },
    'constructor' => function () { return new Counter(...$nope); },
    'static method' => function () { return Counter::of(...$nope); },
    'delegation' => function () { return iterator_to_array((function () { yield from $nope; })()); },
    'include' => function () { return include $nope; },
    'require' => function () { return require $nope; },
    'property' => function () { $o = new stdClass; return [...$o->nope]; },
    'element' => function () { $a = []; return count_all(...$a['nope']); },
    'foreach' => function () { foreach ($nope as $x); },
    'integer in an array' => function () { $x = 5; return [...$x]; },
    'object in an array' => function () { $x = new stdClass; return [...$x]; },
    'integer in a call' => function () { $x = 5; return count_all(...$x); },
    'reference' => function () { $x = [1, 2]; $y = &$x; return [0, ...$y]; },
    'generator' => function () { $x = (function () { yield 1; yield 2; })(); return [0, ...$x]; },
    'empty path' => function () { return include ''; },
];
echo "Reported\n";
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
foreach ($runs as $name => $run) show($name, $run);
echo "Thrown\n";
set_error_handler(function ($level, $message) { throw new Exception($message); });
foreach ($runs as $name => $run) show($name, $run);
?>
--EXPECT--
Reported
array: [Undefined variable $nope] Error Only arrays and Traversables can be unpacked, null given on line 17
array between: [Undefined variable $nope] Error Only arrays and Traversables can be unpacked, null given on line 18
function: [Undefined variable $nope] TypeError Only arrays and Traversables can be unpacked, null given on line 19
after an argument: [Undefined variable $nope] TypeError Only arrays and Traversables can be unpacked, null given on line 20
built-in: [Undefined variable $nope] TypeError Only arrays and Traversables can be unpacked, null given on line 21
constructor: [Undefined variable $nope] TypeError Only arrays and Traversables can be unpacked, null given on line 22
static method: [Undefined variable $nope] TypeError Only arrays and Traversables can be unpacked, null given on line 23
delegation: [Undefined variable $nope] Error Can use "yield from" only with arrays and Traversables on line 24
include: [Undefined variable $nope] ValueError Path must not be empty on line 25
require: [Undefined variable $nope] ValueError Path must not be empty on line 26
property: [Undefined property: stdClass::$nope] Error Only arrays and Traversables can be unpacked, null given on line 27
element: [Undefined array key "nope"] TypeError Only arrays and Traversables can be unpacked, null given on line 28
foreach: [Undefined variable $nope] [foreach() argument must be of type array|object, null given] NULL
integer in an array: Error Only arrays and Traversables can be unpacked, int given on line 30
object in an array: TypeError Only arrays and Traversables can be unpacked, stdClass given on line 31
integer in a call: TypeError Only arrays and Traversables can be unpacked, int given on line 32
reference: array(3) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
}
generator: array(3) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
}
empty path: ValueError Path must not be empty on line 35
Thrown
array: Error Only arrays and Traversables can be unpacked, null given on line 17, previous Exception Undefined variable $nope
array between: Error Only arrays and Traversables can be unpacked, null given on line 18, previous Exception Undefined variable $nope
function: TypeError Only arrays and Traversables can be unpacked, null given on line 19, previous Exception Undefined variable $nope
after an argument: TypeError Only arrays and Traversables can be unpacked, null given on line 20, previous Exception Undefined variable $nope
built-in: TypeError Only arrays and Traversables can be unpacked, null given on line 21, previous Exception Undefined variable $nope
constructor: TypeError Only arrays and Traversables can be unpacked, null given on line 22, previous Exception Undefined variable $nope
static method: TypeError Only arrays and Traversables can be unpacked, null given on line 23, previous Exception Undefined variable $nope
delegation: Error Can use "yield from" only with arrays and Traversables on line 24, previous Exception Undefined variable $nope
include: ValueError Path must not be empty on line 25, previous Exception Undefined variable $nope
require: ValueError Path must not be empty on line 26, previous Exception Undefined variable $nope
property: Exception Undefined property: stdClass::$nope on line 41
element: Exception Undefined array key "nope" on line 41
foreach: Exception Undefined variable $nope on line 41
integer in an array: Error Only arrays and Traversables can be unpacked, int given on line 30
object in an array: TypeError Only arrays and Traversables can be unpacked, stdClass given on line 31
integer in a call: TypeError Only arrays and Traversables can be unpacked, int given on line 32
reference: array(3) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
}
generator: array(3) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
}
empty path: ValueError Path must not be empty on line 35
