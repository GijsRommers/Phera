--TEST--
strtr() with pairs takes the longest match and reads each key and value once
--FILE--
<?php
echo strtr('Hi all', ['Hi' => 'Hello', 'Hello' => 'Hi', 'a' => 'A', 'all' => 'world']), "\n";
echo strtr('abcabc', ['a' => 'ab', 'ab' => 'x', 'abc' => 'y', 'bc' => 'z']), "\n";
echo strtr('1 and 12 and 123', [1 => 'one', 12 => 'twelve']), "\n";
var_dump(strtr('keep', ['x' => 'y']), strtr('', ['x' => 'y']), strtr('keep', []));
echo strtr('n:t:f:1.5', ['n' => null, 't' => true, 'f' => false, '1.5' => 2.25]), "|\n";
// More pairs than a short list, with keys that share their first letters.
$pairs = [];
for ($i = 0; $i < 300; $i++) {
    $pairs["{k$i}"] = "<$i>";
}
echo strtr('{k1}{k12}{k123}{k299}{k300}{k', $pairs), "\n";
echo strtr("\0a\xff", ["\0" => 'zero', "\xff" => 'last']), "\n";
class Word { function __toString(): string { echo '[read]'; return 'W'; } }
echo strtr('a-b', ['a' => new Word, 'z' => new Word]), "\n";
echo strtr('abc', ['' => 'x', 'a' => 'y']), "\n";
var_dump(strtr('abc', ['' => 'x']));
$list = ['a' => ['x']];
echo strtr('abc', $list), "\n";
try {
    strtr('abc', 'b');
} catch (Throwable $e) {
    echo $e::class, ': ', $e->getMessage(), "\n";
}
--EXPECTF--
Hello world
yy
one and twelve and twelve3
string(4) "keep"
string(0) ""
string(4) "keep"
:1::2.25|
<1><12><123><299>{k300}{k
zeroalast
[read]W-b

Warning: strtr(): Ignoring replacement of empty string in %s on line 16
ybc

Warning: strtr(): Ignoring replacement of empty string in %s on line 17
string(3) "abc"

Warning: Array to string conversion in %s on line 19
Arraybc
TypeError: strtr(): Argument #2 ($from) must be of type array, string given
