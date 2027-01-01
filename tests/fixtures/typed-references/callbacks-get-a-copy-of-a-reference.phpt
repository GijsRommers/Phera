--TEST--
Callbacks that take their parameters by value leave the variables behind references alone
--FILE--
<?php
// A built-in gives a callback that takes its parameters by value a copy of an
// element that is a reference. Converting or changing the parameter must not
// reach the variable behind it.
ob_start(fn($text) => str_replace(__FILE__, 'FILE', $text));
class Typed { public int $number = 5; public int|string $either = 7; public ?float $half = 1.5; }

function strings(string $a = '', string $b = '') { $r = strcmp($a, $b); $a .= 'changed'; $b = null; return $r; }
function untyped($a = null, $b = null) { $r = strcmp((string) $a, (string) $b); $a = 'changed'; $b = []; return $r; }
function floats(float $a = 0.0, float $b = 0.0) { $r = $a <=> $b; $a = -1.0; $b += 3; return $r; }
function rest(string ...$all) { $r = strcmp($all[0], $all[1] ?? ''); $all[0] = 'changed'; $all = []; return $r; }
function mixedRest($a, ...$all) { $r = strcmp((string) $a, (string) ($all[0] ?? '')); $all[0] = 'changed'; $a = 0; return $r; }
function surplus(string $a) { $r = strcmp($a, (string) func_get_args()[1] ?? ''); $a = 'x'; return $r; }
function lastByReference(string $a = '', $b = '', &$c = null) { $r = strcmp($a, (string) $b); $a = 'x'; $b = 'y'; $c = 1; return $r; }
function steps(string $a = '', string $b = '') { yield $a; }
class Callbacks
{
    public function method(string $a = '', string $b = '') { return strings($a, $b); }
    public static function staticMethod(string $a = '', string $b = '') { return strings($a, $b); }
    public function __invoke(string $a = '', string $b = '') { return strings($a, $b); }
    public function __call($name, $arguments) { $r = untyped(...$arguments); $arguments[0] = 'changed'; return $r; }
    public static function __callStatic($name, $arguments) { $r = untyped(...$arguments); $arguments[0] = 'changed'; return $r; }
}

$object = new Callbacks;
$captured = 'captured';
$callbacks = [
    'strings' => 'strings', 'untyped' => 'untyped', 'floats' => 'floats', 'rest' => 'rest', 'mixed rest' => 'mixedRest',
    'surplus' => 'surplus', 'last by reference' => 'lastByReference', 'generator' => 'steps',
    'arrow' => fn(string $a = '', string $b = '') => strcmp($a, $b),
    'closure' => function (string $a = '', string $b = '') use ($captured) { $r = strcmp($a, $b); $a = $captured; $b = 1; return $r; },
    'method' => [$object, 'method'], 'static method' => 'Callbacks::staticMethod', 'static pair' => ['Callbacks', 'staticMethod'],
    'invoked' => $object, 'magic' => [$object, 'magic'], 'static magic' => ['Callbacks', 'magicToo'],
    'first class' => strings(...), 'first class method' => $object->method(...), 'first class magic' => $object->magic(...),
    'native' => 'strcmp', 'native class' => strcmp(...),
];
$uses = [
    'usort' => function ($list, $call) { usort($list, $call); return count($list); },
    'uasort' => function ($list, $call) { uasort($list, $call); return count($list); },
    'uksort' => function ($list, $call) { uksort($list, $call); return count($list); },
    'array_map' => fn($list, $call) => count(array_map($call, $list)),
    'array_map, two' => fn($list, $call) => count(array_map($call, $list, $list)),
    'array_map, three' => fn($list, $call) => count(array_map($call, $list, $list, $list)),
    'array_filter' => fn($list, $call) => array_keys(array_filter($list, $call)),
    'array_filter, both' => fn($list, $call) => array_keys(array_filter($list, $call, ARRAY_FILTER_USE_BOTH)),
    'array_reduce' => fn($list, $call) => gettype(array_reduce($list, $call, '')),
    'array_reduce, carry' => function ($list, $call) { $carry = 5; $slot = [&$carry]; array_reduce($list, $call, $slot[0]); return $carry; },
    'array_walk' => function ($list, $call) { return array_walk($list, $call); },
    'array_walk, more' => function ($list, $call) { $more = 3; $slot = [&$more]; array_walk($list, $call, $slot[0]); return $more; },
    'array_walk_recursive' => function ($list, $call) { $list = [$list]; return array_walk_recursive($list, $call); },
    'array_find' => fn($list, $call) => gettype(array_find($list, $call)),
    'array_any' => fn($list, $call) => array_any($list, $call),
    'array_all' => fn($list, $call) => array_all($list, $call),
    'array_udiff' => fn($list, $call) => count(array_udiff($list, $list, $call)),
    'array_udiff_assoc' => fn($list, $call) => count(array_udiff_assoc($list, $list, $call)),
    'array_uintersect' => fn($list, $call) => count(array_uintersect($list, $list, $call)),
    'array_diff_ukey' => fn($list, $call) => count(array_diff_ukey($list, $list, $call)),
    'call_user_func' => fn($list, $call) => gettype(call_user_func($call, $list[0], $list[1])),
    'call_user_func_array' => fn($list, $call) => gettype(call_user_func_array($call, [&$list[0], &$list[1]])),
    'unpacked' => fn($list, $call) => gettype($call(...$list)),
    'iterator_apply' => fn($list, $call) => iterator_apply(new ArrayIterator([1, 2]), $call, $list),
    'ArrayObject' => function ($list, $call) { $o = new ArrayObject($list); $o->uasort($call); return count($o); },
    'ArrayIterator' => function ($list, $call) { $o = new ArrayIterator($list); $o->uksort($call); return count($o); },
    'CallbackFilterIterator' => fn($list, $call) => iterator_count(new CallbackFilterIterator(new ArrayIterator($list), $call)),
];
set_error_handler(function ($level, $message) { echo "[$message]"; return true; });

foreach ($uses as $use => $run) {
    foreach ($callbacks as $kind => $callback) {
        if ($use === 'CallbackFilterIterator' && ($kind === 'magic' || $kind === 'static magic')) continue;
        for ($round = 0; $round < 2; $round++) {
            $typed = new Typed; $plain = 9; $text = '3'; $null = 4;
            $list = [&$typed->number, &$plain, &$typed->either, &$text, &$typed->half, 2];
            try {
                $result = json_encode($run($list, $callback));
            } catch (Throwable $error) {
                $result = get_class($error) . ': ' . $error->getMessage();
            }
            if ($round) echo "$use, $kind: $result";
            $left = [$typed->number, $typed->either, $typed->half, $plain, $text];
            echo $left === [5, 7, 1.5, 9, '3'] ? '' : ' CHANGED ' . json_encode($left), $round ? "\n" : '';
            unset($list);
        }
    }
}
// Parameters that take a reference still get the variable.
$typed = new Typed; $plain = 9;
$list = [&$typed->number, &$plain, 2];
array_walk($list, function (&$value, $key) { $value = $value + 1; });
usort($list, function (&$a, &$b) { $a += 10; return $b <=> $a; });
array_walk($list, function (int &$value, string $key) { $value++; });
var_dump($typed->number, $plain, $list[2] ?? null);
try { array_walk($list, function (string &$value) { $value .= '!'; }); } catch (TypeError $error) { echo $error->getMessage(), "\n"; }
var_dump($typed->number, $plain);
// A reference in the subject or in the matches.
$subject = 5; $subjects = [&$subject];
echo json_encode(preg_replace_callback('/\d/', function (array $match) { $match[0] .= 'x'; return $match[0]; }, $subjects)), "\n";
var_dump($subject);
spl_autoload_register(function (string $class) { echo "[$class]"; $class = 'changed'; });
$name = 'Missing'; $reference = &$name; class_exists($reference); var_dump($name);
register_shutdown_function(strings(...), ...[&$typed->number, &$plain]);
register_shutdown_function(function () use ($typed, &$plain) { var_dump($typed->number, $plain); });
--EXPECT--
usort, strings: 6
usort, untyped: 6
usort, floats: 6
usort, rest: 6
usort, mixed rest: 6
usort, surplus: 6
usort, last by reference: 6
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]usort, generator: 6
usort, arrow: 6
usort, closure: 6
usort, method: 6
usort, static method: 6
usort, static pair: 6
usort, invoked: 6
usort, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
usort, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
usort, first class: 6
usort, first class method: 6
usort, first class magic: 6
usort, native: 6
usort, native class: 6
uasort, strings: 6
uasort, untyped: 6
uasort, floats: 6
uasort, rest: 6
uasort, mixed rest: 6
uasort, surplus: 6
uasort, last by reference: 6
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]uasort, generator: 6
uasort, arrow: 6
uasort, closure: 6
uasort, method: 6
uasort, static method: 6
uasort, static pair: 6
uasort, invoked: 6
uasort, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
uasort, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
uasort, first class: 6
uasort, first class method: 6
uasort, first class magic: 6
uasort, native: 6
uasort, native class: 6
uksort, strings: 6
uksort, untyped: 6
uksort, floats: 6
uksort, rest: 6
uksort, mixed rest: 6
uksort, surplus: 6
uksort, last by reference: 6
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]uksort, generator: 6
uksort, arrow: 6
uksort, closure: 6
uksort, method: 6
uksort, static method: 6
uksort, static pair: 6
uksort, invoked: 6
uksort, magic: 6
uksort, static magic: 6
uksort, first class: 6
uksort, first class method: 6
uksort, first class magic: 6
uksort, native: 6
uksort, native class: 6
array_map, strings: 6
array_map, untyped: 6
array_map, floats: 6
array_map, rest: 6
array_map, mixed rest: 6
[Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1]array_map, surplus: 6
array_map, last by reference: 6
array_map, generator: 6
array_map, arrow: 6
array_map, closure: 6
array_map, method: 6
array_map, static method: 6
array_map, static pair: 6
array_map, invoked: 6
array_map, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_map, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_map, first class: 6
array_map, first class method: 6
array_map, first class magic: 6
array_map, native: ArgumentCountError: strcmp() expects exactly 2 arguments, 1 given
array_map, native class: ArgumentCountError: strcmp() expects exactly 2 arguments, 1 given
array_map, two, strings: 6
array_map, two, untyped: 6
array_map, two, floats: 6
array_map, two, rest: 6
array_map, two, mixed rest: 6
array_map, two, surplus: 6
array_map, two, last by reference: 6
array_map, two, generator: 6
array_map, two, arrow: 6
array_map, two, closure: 6
array_map, two, method: 6
array_map, two, static method: 6
array_map, two, static pair: 6
array_map, two, invoked: 6
array_map, two, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_map, two, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_map, two, first class: 6
array_map, two, first class method: 6
array_map, two, first class magic: 6
array_map, two, native: 6
array_map, two, native class: 6
array_map, three, strings: 6
array_map, three, untyped: 6
array_map, three, floats: 6
array_map, three, rest: 6
array_map, three, mixed rest: 6
array_map, three, surplus: 6
[lastByReference(): Argument #3 ($c) must be passed by reference, value given] CHANGED [1,1,1,1,1][lastByReference(): Argument #3 ($c) must be passed by reference, value given]array_map, three, last by reference: 6 CHANGED [1,1,1,1,1]
array_map, three, generator: 6
array_map, three, arrow: 6
array_map, three, closure: 6
array_map, three, method: 6
array_map, three, static method: 6
array_map, three, static pair: 6
array_map, three, invoked: 6
array_map, three, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_map, three, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_map, three, first class: 6
array_map, three, first class method: 6
array_map, three, first class magic: 6
array_map, three, native: ArgumentCountError: strcmp() expects exactly 2 arguments, 3 given
array_map, three, native class: ArgumentCountError: strcmp() expects exactly 2 arguments, 3 given
array_filter, strings: [0,1,2,3,4,5]
array_filter, untyped: [0,1,2,3,4,5]
array_filter, floats: [0,1,2,3,4,5]
array_filter, rest: [0,1,2,3,4,5]
array_filter, mixed rest: [0,1,2,3,4,5]
[Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1][Undefined array key 1]array_filter, surplus: [0,1,2,3,4,5]
array_filter, last by reference: [0,1,2,3,4,5]
array_filter, generator: [0,1,2,3,4,5]
array_filter, arrow: [0,1,2,3,4,5]
array_filter, closure: [0,1,2,3,4,5]
array_filter, method: [0,1,2,3,4,5]
array_filter, static method: [0,1,2,3,4,5]
array_filter, static pair: [0,1,2,3,4,5]
array_filter, invoked: [0,1,2,3,4,5]
array_filter, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_filter, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_filter, first class: [0,1,2,3,4,5]
array_filter, first class method: [0,1,2,3,4,5]
array_filter, first class magic: [0,1,2,3,4,5]
array_filter, native: ArgumentCountError: strcmp() expects exactly 2 arguments, 1 given
array_filter, native class: ArgumentCountError: strcmp() expects exactly 2 arguments, 1 given
array_filter, both, strings: [0,1,2,4,5]
array_filter, both, untyped: [0,1,2,4,5]
array_filter, both, floats: [0,1,2,4,5]
array_filter, both, rest: [0,1,2,4,5]
array_filter, both, mixed rest: [0,1,2,4,5]
array_filter, both, surplus: [0,1,2,4,5]
array_filter, both, last by reference: [0,1,2,4,5]
array_filter, both, generator: [0,1,2,3,4,5]
array_filter, both, arrow: [0,1,2,4,5]
array_filter, both, closure: [0,1,2,4,5]
array_filter, both, method: [0,1,2,4,5]
array_filter, both, static method: [0,1,2,4,5]
array_filter, both, static pair: [0,1,2,4,5]
array_filter, both, invoked: [0,1,2,4,5]
array_filter, both, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_filter, both, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_filter, both, first class: [0,1,2,4,5]
array_filter, both, first class method: [0,1,2,4,5]
array_filter, both, first class magic: [0,1,2,4,5]
array_filter, both, native: [0,1,2,4,5]
array_filter, both, native class: [0,1,2,4,5]
array_reduce, strings: "integer"
array_reduce, untyped: "integer"
array_reduce, floats: TypeError: floats(): Argument #1 ($a) must be of type float, string given
array_reduce, rest: "integer"
array_reduce, mixed rest: "integer"
array_reduce, surplus: "integer"
array_reduce, last by reference: "integer"
array_reduce, generator: TypeError: steps(): Argument #1 ($a) must be of type string, Generator given
array_reduce, arrow: "integer"
array_reduce, closure: "integer"
array_reduce, method: "integer"
array_reduce, static method: "integer"
array_reduce, static pair: "integer"
array_reduce, invoked: "integer"
array_reduce, magic: "integer"
array_reduce, static magic: "integer"
array_reduce, first class: "integer"
array_reduce, first class method: "integer"
array_reduce, first class magic: "integer"
array_reduce, native: "integer"
array_reduce, native class: "integer"
array_reduce, carry, strings: 5
array_reduce, carry, untyped: 5
array_reduce, carry, floats: 5
array_reduce, carry, rest: 5
array_reduce, carry, mixed rest: 5
array_reduce, carry, surplus: 5
array_reduce, carry, last by reference: 5
array_reduce, carry, generator: TypeError: steps(): Argument #1 ($a) must be of type string, Generator given
array_reduce, carry, arrow: 5
array_reduce, carry, closure: 5
array_reduce, carry, method: 5
array_reduce, carry, static method: 5
array_reduce, carry, static pair: 5
array_reduce, carry, invoked: 5
array_reduce, carry, magic: 5
array_reduce, carry, static magic: 5
array_reduce, carry, first class: 5
array_reduce, carry, first class method: 5
array_reduce, carry, first class magic: 5
array_reduce, carry, native: 5
array_reduce, carry, native class: 5
array_walk, strings: true
array_walk, untyped: true
array_walk, floats: true
array_walk, rest: true
array_walk, mixed rest: true
array_walk, surplus: true
array_walk, last by reference: true
array_walk, generator: true
array_walk, arrow: true
array_walk, closure: true
array_walk, method: true
array_walk, static method: true
array_walk, static pair: true
array_walk, invoked: true
array_walk, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_walk, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_walk, first class: true
array_walk, first class method: true
array_walk, first class magic: true
array_walk, native: true
array_walk, native class: true
array_walk, more, strings: 3
array_walk, more, untyped: 3
array_walk, more, floats: 3
array_walk, more, rest: 3
array_walk, more, mixed rest: 3
array_walk, more, surplus: 3
[lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given]array_walk, more, last by reference: 3
array_walk, more, generator: 3
array_walk, more, arrow: 3
array_walk, more, closure: 3
array_walk, more, method: 3
array_walk, more, static method: 3
array_walk, more, static pair: 3
array_walk, more, invoked: 3
array_walk, more, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_walk, more, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_walk, more, first class: 3
array_walk, more, first class method: 3
array_walk, more, first class magic: 3
array_walk, more, native: ArgumentCountError: strcmp() expects exactly 2 arguments, 3 given
array_walk, more, native class: ArgumentCountError: strcmp() expects exactly 2 arguments, 3 given
array_walk_recursive, strings: true
array_walk_recursive, untyped: true
array_walk_recursive, floats: true
array_walk_recursive, rest: true
array_walk_recursive, mixed rest: true
array_walk_recursive, surplus: true
array_walk_recursive, last by reference: true
array_walk_recursive, generator: true
array_walk_recursive, arrow: true
array_walk_recursive, closure: true
array_walk_recursive, method: true
array_walk_recursive, static method: true
array_walk_recursive, static pair: true
array_walk_recursive, invoked: true
array_walk_recursive, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_walk_recursive, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_walk_recursive, first class: true
array_walk_recursive, first class method: true
array_walk_recursive, first class magic: true
array_walk_recursive, native: true
array_walk_recursive, native class: true
array_find, strings: "integer"
array_find, untyped: "integer"
array_find, floats: "integer"
array_find, rest: "integer"
array_find, mixed rest: "integer"
array_find, surplus: "integer"
array_find, last by reference: "integer"
array_find, generator: "integer"
array_find, arrow: "integer"
array_find, closure: "integer"
array_find, method: "integer"
array_find, static method: "integer"
array_find, static pair: "integer"
array_find, invoked: "integer"
array_find, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_find, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_find, first class: "integer"
array_find, first class method: "integer"
array_find, first class magic: "integer"
array_find, native: "integer"
array_find, native class: "integer"
array_any, strings: true
array_any, untyped: true
array_any, floats: true
array_any, rest: true
array_any, mixed rest: true
array_any, surplus: true
array_any, last by reference: true
array_any, generator: true
array_any, arrow: true
array_any, closure: true
array_any, method: true
array_any, static method: true
array_any, static pair: true
array_any, invoked: true
array_any, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_any, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_any, first class: true
array_any, first class method: true
array_any, first class magic: true
array_any, native: true
array_any, native class: true
array_all, strings: false
array_all, untyped: false
array_all, floats: false
array_all, rest: false
array_all, mixed rest: false
array_all, surplus: false
array_all, last by reference: false
array_all, generator: true
array_all, arrow: false
array_all, closure: false
array_all, method: false
array_all, static method: false
array_all, static pair: false
array_all, invoked: false
array_all, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_all, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_all, first class: false
array_all, first class method: false
array_all, first class magic: false
array_all, native: false
array_all, native class: false
array_udiff, strings: 0
array_udiff, untyped: 0
array_udiff, floats: 0
array_udiff, rest: 0
array_udiff, mixed rest: 0
array_udiff, surplus: 0
array_udiff, last by reference: 0
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]array_udiff, generator: 6
array_udiff, arrow: 0
array_udiff, closure: 0
array_udiff, method: 0
array_udiff, static method: 0
array_udiff, static pair: 0
array_udiff, invoked: 0
array_udiff, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_udiff, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_udiff, first class: 0
array_udiff, first class method: 0
array_udiff, first class magic: 0
array_udiff, native: 0
array_udiff, native class: 0
array_udiff_assoc, strings: 0
array_udiff_assoc, untyped: 0
array_udiff_assoc, floats: 0
array_udiff_assoc, rest: 0
array_udiff_assoc, mixed rest: 0
array_udiff_assoc, surplus: 0
array_udiff_assoc, last by reference: 0
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]array_udiff_assoc, generator: 6
array_udiff_assoc, arrow: 0
array_udiff_assoc, closure: 0
array_udiff_assoc, method: 0
array_udiff_assoc, static method: 0
array_udiff_assoc, static pair: 0
array_udiff_assoc, invoked: 0
array_udiff_assoc, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_udiff_assoc, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_udiff_assoc, first class: 0
array_udiff_assoc, first class method: 0
array_udiff_assoc, first class magic: 0
array_udiff_assoc, native: 0
array_udiff_assoc, native class: 0
array_uintersect, strings: 6
array_uintersect, untyped: 6
array_uintersect, floats: 6
array_uintersect, rest: 6
array_uintersect, mixed rest: 6
array_uintersect, surplus: 6
array_uintersect, last by reference: 6
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]array_uintersect, generator: 0
array_uintersect, arrow: 6
array_uintersect, closure: 6
array_uintersect, method: 6
array_uintersect, static method: 6
array_uintersect, static pair: 6
array_uintersect, invoked: 6
array_uintersect, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_uintersect, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
array_uintersect, first class: 6
array_uintersect, first class method: 6
array_uintersect, first class magic: 6
array_uintersect, native: 6
array_uintersect, native class: 6
array_diff_ukey, strings: 0
array_diff_ukey, untyped: 0
array_diff_ukey, floats: 0
array_diff_ukey, rest: 0
array_diff_ukey, mixed rest: 0
array_diff_ukey, surplus: 0
array_diff_ukey, last by reference: 0
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]array_diff_ukey, generator: 6
array_diff_ukey, arrow: 0
array_diff_ukey, closure: 0
array_diff_ukey, method: 0
array_diff_ukey, static method: 0
array_diff_ukey, static pair: 0
array_diff_ukey, invoked: 0
array_diff_ukey, magic: 0
array_diff_ukey, static magic: 0
array_diff_ukey, first class: 0
array_diff_ukey, first class method: 0
array_diff_ukey, first class magic: 0
array_diff_ukey, native: 0
array_diff_ukey, native class: 0
call_user_func, strings: "integer"
call_user_func, untyped: "integer"
call_user_func, floats: "integer"
call_user_func, rest: "integer"
call_user_func, mixed rest: "integer"
call_user_func, surplus: "integer"
call_user_func, last by reference: "integer"
call_user_func, generator: "object"
call_user_func, arrow: "integer"
call_user_func, closure: "integer"
call_user_func, method: "integer"
call_user_func, static method: "integer"
call_user_func, static pair: "integer"
call_user_func, invoked: "integer"
call_user_func, magic: "integer"
call_user_func, static magic: "integer"
call_user_func, first class: "integer"
call_user_func, first class method: "integer"
call_user_func, first class magic: "integer"
call_user_func, native: "integer"
call_user_func, native class: "integer"
call_user_func_array, strings: "integer"
call_user_func_array, untyped: "integer"
call_user_func_array, floats: "integer"
call_user_func_array, rest: "integer"
call_user_func_array, mixed rest: "integer"
call_user_func_array, surplus: "integer"
call_user_func_array, last by reference: "integer"
call_user_func_array, generator: "object"
call_user_func_array, arrow: "integer"
call_user_func_array, closure: "integer"
call_user_func_array, method: "integer"
call_user_func_array, static method: "integer"
call_user_func_array, static pair: "integer"
call_user_func_array, invoked: "integer"
call_user_func_array, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
call_user_func_array, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
call_user_func_array, first class: "integer"
call_user_func_array, first class method: "integer"
call_user_func_array, first class magic: "integer"
call_user_func_array, native: "integer"
call_user_func_array, native class: "integer"
unpacked, strings: "integer"
unpacked, untyped: "integer"
unpacked, floats: "integer"
unpacked, rest: "integer"
unpacked, mixed rest: "integer"
unpacked, surplus: "integer"
 CHANGED [5,1,1.5,9,"3"]unpacked, last by reference: "integer" CHANGED [5,1,1.5,9,"3"]
unpacked, generator: "object"
unpacked, arrow: "integer"
unpacked, closure: "integer"
unpacked, method: "integer"
unpacked, static method: "integer"
unpacked, static pair: "integer"
unpacked, invoked: "integer"
unpacked, magic: "integer"
unpacked, static magic: "integer"
unpacked, first class: "integer"
unpacked, first class method: "integer"
unpacked, first class magic: "integer"
unpacked, native: ArgumentCountError: strcmp() expects exactly 2 arguments, 6 given
unpacked, native class: ArgumentCountError: strcmp() expects exactly 2 arguments, 6 given
iterator_apply, strings: 2
iterator_apply, untyped: 2
iterator_apply, floats: 2
iterator_apply, rest: 2
iterator_apply, mixed rest: 2
iterator_apply, surplus: 2
 CHANGED [5,1,1.5,9,"3"]iterator_apply, last by reference: 2 CHANGED [5,1,1.5,9,"3"]
iterator_apply, generator: 2
iterator_apply, arrow: 2
iterator_apply, closure: 2
iterator_apply, method: 2
iterator_apply, static method: 2
iterator_apply, static pair: 2
iterator_apply, invoked: 2
iterator_apply, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
iterator_apply, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
iterator_apply, first class: 2
iterator_apply, first class method: 2
iterator_apply, first class magic: 2
iterator_apply, native: ArgumentCountError: strcmp() expects exactly 2 arguments, 6 given
iterator_apply, native class: ArgumentCountError: strcmp() expects exactly 2 arguments, 6 given
ArrayObject, strings: 6
ArrayObject, untyped: 6
ArrayObject, floats: 6
ArrayObject, rest: 6
ArrayObject, mixed rest: 6
ArrayObject, surplus: 6
ArrayObject, last by reference: 6
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]ArrayObject, generator: 6
ArrayObject, arrow: 6
ArrayObject, closure: 6
ArrayObject, method: 6
ArrayObject, static method: 6
ArrayObject, static pair: 6
ArrayObject, invoked: 6
ArrayObject, magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
ArrayObject, static magic: TypeError: Cannot assign string to reference held by property Typed::$number of type int
ArrayObject, first class: 6
ArrayObject, first class method: 6
ArrayObject, first class magic: 6
ArrayObject, native: 6
ArrayObject, native class: 6
ArrayIterator, strings: 6
ArrayIterator, untyped: 6
ArrayIterator, floats: 6
ArrayIterator, rest: 6
ArrayIterator, mixed rest: 6
ArrayIterator, surplus: 6
ArrayIterator, last by reference: 6
[Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int][Object of class Generator could not be converted to int]ArrayIterator, generator: 6
ArrayIterator, arrow: 6
ArrayIterator, closure: 6
ArrayIterator, method: 6
ArrayIterator, static method: 6
ArrayIterator, static pair: 6
ArrayIterator, invoked: 6
ArrayIterator, magic: 6
ArrayIterator, static magic: 6
ArrayIterator, first class: 6
ArrayIterator, first class method: 6
ArrayIterator, first class magic: 6
ArrayIterator, native: 6
ArrayIterator, native class: 6
CallbackFilterIterator, strings: 5
CallbackFilterIterator, untyped: 5
CallbackFilterIterator, floats: 5
CallbackFilterIterator, rest: TypeError: rest(): Argument #3 must be of type string, ArrayIterator given
CallbackFilterIterator, mixed rest: 5
CallbackFilterIterator, surplus: 5
[lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given][lastByReference(): Argument #3 ($c) must be passed by reference, value given]CallbackFilterIterator, last by reference: 5
CallbackFilterIterator, generator: 6
CallbackFilterIterator, arrow: 5
CallbackFilterIterator, closure: 5
CallbackFilterIterator, method: 5
CallbackFilterIterator, static method: 5
CallbackFilterIterator, static pair: 5
CallbackFilterIterator, invoked: 5
CallbackFilterIterator, first class: 5
CallbackFilterIterator, first class method: 5
CallbackFilterIterator, first class magic: 5
CallbackFilterIterator, native: ArgumentCountError: strcmp() expects exactly 2 arguments, 3 given
CallbackFilterIterator, native class: ArgumentCountError: strcmp() expects exactly 2 arguments, 3 given
[{closure:FILE:90}(): Argument #2 ($b) must be passed by reference, value given]int(17)
int(21)
int(4)
{closure:FILE:93}(): Argument #1 ($value) must be of type string, int given
int(17)
int(21)
["5x"]
int(5)
[Missing]string(7) "Missing"
int(17)
int(21)
