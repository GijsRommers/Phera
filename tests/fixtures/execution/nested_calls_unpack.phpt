--TEST--
Nested method argument order, unpack rollback and builtin return checks
--FILE--
<?php
class Recorder {
    function __construct(public string $id) {}
    function show($left, $right) {
        echo "$this->id $left $right\n";
    }
    function consume(&$first, $second) {
        $first .= $second;
    }
}
function replaceReceiver(&$target) {
    $target = new Recorder('new');
    echo "replace\n";
    return 'first';
}
function effect($value) {
    echo "$value\n";
    return $value;
}
function fail() {
    throw new RuntimeException("inner failed");
}
function &aliasOf(&$local) {
    return $local;
}
function exercise() {
    $target = new Recorder('original');
    $target->show(replaceReceiver($target), effect('second'));
    $target->show(effect(1), effect(2));
    $local = 'alias';
    $target->consume(aliasOf($local), effect('!'));
    echo "$local\n";
    try {
        $target->missing(effect('unreachable'));
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
    try {
        $target->show(effect('before'), fail());
    } catch (RuntimeException $e) {
        echo $e->getMessage(), "\n";
    }
    $target->show(effect('after'), 'done');
}
exercise();

function joinArgs(string $first, string $next, string $last = '!') {
    return $first . $next . $last;
}
function forward(...$args) {
    return joinArgs(...$args);
}
function change(&$a, &$b) {
    $a .= '+';
    $b .= '-';
}
function typed(int $x, int $y) {
    return $x + $y;
}
function width($s): int { return strlen($s); }
function countElems($a): int { return count($a); }
function badReturn($s): array { return strtolower($s); }
class Measure {
    function size($s): int { return strlen($s); }
    function countItems($items) { return count($items); }
    function identity($s) { return $s; }
    function add(int $a, int $b) { return $a + $b; }
}
class Sequence implements Countable {
    function count(): int {
        echo "count callback\n";
        return 42;
    }
}
$m = new Measure();
$values = ['a', 'skip', 'b'];
unset($values[1]);
echo joinArgs(...$values), "\n";
echo joinArgs('prefix', ...$values), "\n";
echo joinArgs(...['q'], ...['r'], ...[]), "\n";
echo joinArgs('z', ...['last' => '.', 'next' => 'z']), "\n";
echo forward(...$values), "\n";
$ref = 'B';
$alias = ['a', &$ref];
echo joinArgs(...$alias), "\n";
change(...$alias);
echo $alias[0], $ref, "\n";
echo typed(...[7, '5']), "\n";
try { typed(...[7, []]); } catch (TypeError $e) { echo "type error\n"; }
echo typed(...[3, 5]), "\n";
echo $m->add(...[1, 2]), "\n";
echo $m->add(5, $m->size('abc')), "\n";
echo $m->size($m->identity(str_repeat('A', 3))), "\n";
echo width(str_repeat('x', 4)), "\n";
echo countElems($values), "\n";
echo $m->countItems(new Sequence()), "\n";
try { badReturn("X"); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { width([]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
replace
second
original first second
1
2
new 1 2
!
alias!
Call to undefined method Recorder::missing()
before
inner failed
after
new after done
ab!
prefixab
qr!
zz.
ab!
aB!
a+B-
12
type error
8
3
8
3
4
2
count callback
42
badReturn(): Return value must be of type array, string returned
strlen(): Argument #1 ($string) must be of type string, array given
