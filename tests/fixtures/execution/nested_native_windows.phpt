--TEST--
Nested native argument windows preserve resume points, reference updates and late shadowing
--FILE--
<?php
namespace NestedCalls;
function edit($text, $needle, $insert, &$offset) {
    $out = mb_substr($text, 0, $offset).$insert.mb_substr($text, $offset + mb_strlen($needle));
    $offset += mb_strlen((string)$insert) - 1;
    $n = mb_strlen($out);
    return "$out/$offset/$n";
}
function compute($input, $key, $delta) {
    $prefix = mb_substr($input, 0, 1);
    $out = $prefix.mb_substr($input, $delta + mb_strlen($key));
    $n = mb_strlen($out);
    return "$out ($n)";
}
function first($text) {
    $a = mb_substr($text, 0, 1);
    return $a.mb_substr($text, mb_strlen($a));
}
function later($text, $stop) {
    $x = mb_substr($text, 0, 1);
    if ($stop) return $x;
    return $x.substr($text, mb_strlen($x));
}
for ($i=0; $i<3; ++$i) {
    $p=1;
    echo edit('a☺éz', '☺', 'ab', $p), " ", $p, "\n";
    echo edit('xyz', 'z', 42, $p), " ", $p, "\n";
    echo compute("café", 'a', 1), "\n";
    echo compute("abcd", 'x', '1'), "\n";
    echo first("é☺a"), "\n";
    try { compute('test', [], 0); } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
}
echo later("xyz", true), "\n";
if (true) { function substr($s, $n) { echo "once\n"; return "[$s:$n]"; } }
echo later("xyz", false), "\n";
--EXPECT--
aabéz/2/5 2
xy42/3/4 3
cfé (3)
acd (3)
é☺a
mb_strlen(): Argument #1 ($string) must be of type string, array given
aabéz/2/5 2
xy42/3/4 3
cfé (3)
acd (3)
é☺a
mb_strlen(): Argument #1 ($string) must be of type string, array given
aabéz/2/5 2
xy42/3/4 3
cfé (3)
acd (3)
é☺a
mb_strlen(): Argument #1 ($string) must be of type string, array given
x
once
x[xyz:1]
