<?php
declare(strict_types=1);
namespace NativeTest;

function bound($v) { return is_array($v); }
function deferred($read, $v) { if ($read) return is_array($v); return -1; }
function size($v) { return count($v); }
function length($v) { return strlen($v); }
function begins($v) { return str_starts_with($v, "a\0"); }
function includes($v, $needle) { return \str_contains($v, $needle); }
function stringValue($v) { return is_string($v); }
function integerValue($v) { return is_int($v); }
function floatValue($v) { return is_float($v); }
function boolValue($v) { return is_bool($v); }
function nullValue($v) { return is_null($v); }
function objectValue($v) { return is_object($v); }
function sum($a) {
    $s = 0;
    foreach ($a as $v) $s += $v;
    return $s;
}
function keyed($a) {
    $s = 0;
    foreach ($a as $k => $v) $s += $v;
    return [$s, $k ?? null, $v ?? null];
}
function mutate($a) {
    foreach ($a as $k => $v) {
        $a[$k] = $v + 1;
        $a[] = $v;
    }
    return $a;
}
function change(&$a) {
    foreach ($a as &$v) $v++;
    unset($v);
}
class Pair {
    function __construct(public string $name, public array $data = []) {}
    function first($a, array $b) { return $a; }
    function forward($a, $b) { return $this->first($a, $b); }
    function passSelf($b) { return second($b, $this); }
}
class Defaults { public array $data = [3]; }
class Loud {
    function __construct() { echo "construct\n"; }
    function __destruct() { echo "destroy\n"; }
}
function create($name) { return new Pair($name); }
function defaults() { return new Defaults; }
function loud($flag) { if ($flag) return new Loud; return null; }
function second(array $a, $b) { return $b; }
function project($a, $b) { return second($b, $a); }
class Counted implements \Countable {
    function count(): int { echo "callback "; return sum([3, 5]); }
}

$pair = new Pair('seed');
for ($i = 0; $i < 64; ++$i) $log[] = bound([]);
for ($i = 0; $i < 64; ++$i) $log[] = deferred(false, []);
if ($i) { function is_array($v) { return 'shadow'; } }
var_dump(bound([]), deferred(true, []));
for ($i = 0; $i < 64; ++$i) $log[] = size([1, 2]);
for ($i = 0; $i < 64; ++$i) $log[] = length("a\0b");
for ($i = 0; $i < 64; ++$i) $log[] = begins("a\0b");
for ($i = 0; $i < 64; ++$i) $log[] = includes("a\0b", "\0b");
for ($i = 0; $i < 64; ++$i) $log[] = sum([1, 2, 4]);
for ($i = 0; $i < 64; ++$i) $log[] = keyed(['a'=>1, 7=>2, 'last'=>4]);
for ($i = 0; $i < 64; ++$i) $log[] = mutate([1, 2]);
for ($i = 0; $i < 64; ++$i) $log[] = create('pair')->name;
for ($i = 0; $i < 64; ++$i) $log[] = defaults()->data;
for ($i = 0; $i < 64; ++$i) $log[] = project('text', []);
for ($i = 0; $i < 64; ++$i) $log[] = $pair->forward(['x'], []);
for ($i = 0; $i < 64; ++$i) $log[] = ($pair->passSelf([]) === $pair);
for ($i = 0; $i < 64; ++$i) $log[] = loud(false);
for ($i = 0; $i < 64; ++$i) {
    foreach ([null, false, 1, 0.0, '0', [], $pair] as $v) {
        $log[] = [stringValue($v), integerValue($v), floatValue($v), boolValue($v), nullValue($v), objectValue($v)];
    }
}
echo md5(serialize($log)), "\n";
var_dump(size(new Counted), begins('a'), includes('abc', ''), project($pair, []) === $pair);
foreach ([fn()=>size(null), fn()=>length([]), fn()=>includes([], ''), fn()=>create(null),
          fn()=>project('ok', null), fn()=>$pair->forward('ok', null)] as $fail) {
    try { $fail(); } catch (\TypeError $e) {
        echo $e->getMessage(), "\n", $e->getTrace()[0]['function'], "\n";
    }
}
$x = 2;
$a = ['first'=>1, 'ref'=>&$x, 'last'=>4];
$b = $a;
var_dump(keyed($a), mutate($a), $x, $b);
change($a);
unset($x);
$c = project($a, []);
$c['ref'] = 42;
var_dump($a, $b, $c);
unset($a['ref'], $b['ref'], $c['ref']);
$original = [1, 2]; $original[1] = &$v; $v = 5; unset($v);
$copy = $pair->forward($original, []); $copy[1] = 100;
var_dump($original, $copy);
$holes = ['x'=>1, 'y'=>2, 'z'=>3];
unset($holes['y']);
var_dump(keyed($holes), keyed([]), sum([]), sum([1, 2, '3', 4]), sum(new \ArrayIterator([3, 4])));
var_dump(sum(range(1, 5000)), keyed([1, 2.5, 3]));
$one = defaults(); $one->data[] = 9;
var_dump(defaults()->data);
loud(true);
