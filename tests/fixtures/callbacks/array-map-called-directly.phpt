--TEST--
array_map called with its arguments in place answers and fails as in PHP
--FILE--
<?php
namespace App {

function trace($frames) {
    $parts = [];
    foreach ($frames as $frame) {
        $name = ($frame['class'] ?? '') . ($frame['type'] ?? '') . preg_replace('/\{closure.*\}/', '{closure}', $frame['function']);
        $parts[] = $name . ':' . ($frame['line'] ?? '-') . json_encode($frame['args'] ?? []);
    }
    return implode(' < ', array_slice($parts, 0, 3));
}

function show($label, $call) {
    try {
        $result = json_encode($call());
    } catch (\Throwable $error) {
        $message = preg_replace(['/\{closure.*?\}(?=\()/', '/, called in .*/'], ['{closure}', ''], $error->getMessage());
        $result = get_class($error) . ": $message [" . trace($error->getTrace()) . ']';
    }
    echo "$label: $result\n";
}

function boom($x) { if ($x == 2) { throw new \Exception("at $x"); } return $x; }

class Model {
    public $list = [1, 2];
    private function hidden($x) { return -$x; }
    static function name($x) { return static::class . $x; }
    function run() { return \array_map([$this, 'hidden'], $this->list); }
    function names() { return \array_map('App\Child::name', $this->list); }
}
class Child extends Model {}

$list = [1, 2, 3];
$map = ['x' => 4, 'y' => 5];
$one = fn($x) => $x + 1;
$count = fn(...$x) => count($x);

show('no arguments', fn() => \array_map());
show('one argument', fn() => \array_map($one));
show('list', fn() => \array_map($one, $list));
show('keys', fn() => \array_map($one, $map));
show('two arrays', fn() => \array_map($count, $list, $map));
show('three arrays', fn() => \array_map($count, $list, $map, [1]));
show('four arrays', fn() => \array_map($count, $list, $map, [1], [1, 2, 3, 4, 5]));
show('no callback', fn() => \array_map(null, $map));
show('no callback, two arrays', fn() => \array_map(null, $list, $map));
show('empty', fn() => \array_map($one, []));
show('empty, bad callback', fn() => \array_map('nope', []));
show('not an array', fn() => \array_map($one, 1));
show('second not an array', fn() => \array_map($one, $list, 1));
show('not callable', fn() => \array_map(5, $list));
show('named', fn() => \array_map(array: $list, callback: $one));
show('spread', fn() => \array_map(...[$one, $list]));
show('trim', fn() => \array_map('trim', [' a ', 'b ', 3]));
show('trim of an array', fn() => \array_map('trim', [[1]]));
show('strtoupper', fn() => \array_map('strtoupper', ['q' => 'a']));
show('str_repeat', fn() => \array_map('str_repeat', ['a', 'b'], [2, 3]));
show('too few', fn() => \array_map('str_repeat', ['a']));
show('by name', fn() => \array_map('App\boom', [1, 2]));
show('throws below', fn() => \array_map(fn($x) => boom($x), [1, 2]));
show('type', fn() => \array_map(fn(int $x) => $x, [1, 'x']));
show('leaf overflow', fn() => \array_map(fn($x) => $x + 1, [PHP_INT_MAX]));
show('leaf error', fn() => \array_map(fn($x) => $x % 0, [1]));
show('private method', fn() => (new Child)->run());
show('static method', fn() => (new Child)->names());
show('nested', fn() => \array_map(fn($row) => \array_map(fn($x) => $x * 10, $row), [[1, 2], [3]]));
show('as an argument', fn() => array_sum(\array_map($one, \array_map($one, $list))));

$list = \array_map($one, $list);
echo json_encode($list), "\n";
$object = new \stdClass;
$object->list = [1, 2];
$object->list = \array_map(function ($x) use ($object) { $object->list = null; return $x; }, $object->list);
echo json_encode($object), "\n";

function numbers($list) {
    foreach (\array_map(fn($x) => $x * 2, $list) as $key => $value) {
        yield $key => \array_map(function ($x) use ($value) { return $x + $value; }, $list);
    }
}
foreach (numbers([1, 2]) as $key => $value) { echo $key, json_encode($value), ' '; }
echo "\n";
$fiber = new \Fiber(fn() => \array_map(function ($x) { return \Fiber::suspend($x) . $x; }, ['a', 'b']));
$seen = $fiber->start();
while (!$fiber->isTerminated()) { echo $seen, ' '; $seen = $fiber->resume('r'); }
echo json_encode($fiber->getReturn()), "\n";

class Loud {
    function __construct(public $name) {}
    function __destruct() { echo "~$this->name "; }
}
\array_map(fn($x) => null, [new Loud('unused')]);
echo "| ";
$kept = new Loud('replaced');
$kept = \array_map($one, [1]);
echo "| ";
$kept = \array_map(function ($x) { return new Loud("$x->name again"); }, [new Loud('first')]);
echo "| ";
$kept = null;
echo "|\n";

function site($list) { return array_map(fn($x) => $x + 1, $list); }
function variable($callback, $list) { return array_map($callback, $list); }
echo json_encode([site([1]), variable($one, [1])]), "\n";
eval('namespace App; function array_map($callback, $list) { return "own"; }');
echo json_encode([site([1]), variable($one, [1])]), "\n";
echo json_encode((function ($callback, $list) { return array_map($callback, $list); })($one, [1])), "\n";
}
--EXPECT--
no arguments: ArgumentCountError: array_map() expects at least 2 arguments, 0 given [array_map:39[] < {closure}:15[] < App\show:39["no arguments",{}]]
one argument: ArgumentCountError: array_map() expects at least 2 arguments, 1 given [array_map:40[{}] < {closure}:15[] < App\show:40["one argument",{}]]
list: [2,3,4]
keys: {"x":5,"y":6}
two arrays: [2,2,2]
three arrays: [3,3,3]
four arrays: [4,4,4,4,4]
no callback: {"x":4,"y":5}
no callback, two arrays: [[1,4],[2,5],[3,null]]
empty: []
empty, bad callback: TypeError: array_map(): Argument #1 ($callback) must be a valid callback or null, function "nope" not found or invalid function name [array_map:49["nope",[]] < {closure}:15[] < App\show:49["empty, bad callback",{}]]
not an array: TypeError: array_map(): Argument #2 ($array) must be of type array, int given [array_map:50[{},1] < {closure}:15[] < App\show:50["not an array",{}]]
second not an array: TypeError: array_map(): Argument #3 must be of type array, int given [array_map:51[{},[1,2,3],1] < {closure}:15[] < App\show:51["second not an array",{}]]
not callable: TypeError: array_map(): Argument #1 ($callback) must be a valid callback or null, no array or string given [array_map:52[5,[1,2,3]] < {closure}:15[] < App\show:52["not callable",{}]]
named: [2,3,4]
spread: [2,3,4]
trim: ["a","b","3"]
trim of an array: TypeError: trim(): Argument #1 ($string) must be of type string, array given [trim:-[[1]] < array_map:56["trim",[[1]]] < {closure}:15[]]
strtoupper: {"q":"A"}
str_repeat: ["aa","bbb"]
too few: ArgumentCountError: str_repeat() expects exactly 2 arguments, 1 given [str_repeat:-["a"] < array_map:59["str_repeat",["a"]] < {closure}:15[]]
by name: Exception: at 2 [App\boom:-[2] < array_map:60["App\\boom",[1,2]] < {closure}:15[]]
throws below: Exception: at 2 [App\boom:61[2] < {closure}:-[2] < array_map:61[{},[1,2]]]
type: TypeError: {closure}(): Argument #1 ($x) must be of type int, string given [{closure}:-["x"] < array_map:62[{},[1,"x"]] < {closure}:15[]]
leaf overflow: [9.223372036854776e+18]
leaf error: DivisionByZeroError: Modulo by zero [{closure}:-[1] < array_map:64[{},[1]] < {closure}:15[]]
private method: [-1,-2]
static method: ["App\\Child1","App\\Child2"]
nested: [[10,20],[30]]
as an argument: 12
[2,3,4]
{"list":[1,2]}
0[3,4] 1[5,6] 
a b ["ra","rb"]
~unused | ~replaced | ~first | ~first again |
[[2],[2]]
[[2],[2]]
"own"
