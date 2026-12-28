--TEST--
Characters of strings, lengths, counts and type checks in loops, with the unusual value too
--FILE--
<?php
// Characters of strings, lengths, counts and type checks in loops: with the unusual value too.
class Bag implements Countable, ArrayAccess { public function count(): int { echo "counted\n"; return 7; } public function offsetExists(mixed $o): bool { return true; } public function offsetGet(mixed $o): mixed { return "bag $o"; } public function offsetSet(mixed $o, mixed $v): void {} public function offsetUnset(mixed $o): void {} }
set_error_handler(function (int $no, string $text, string $file, int $line) { echo "[$line] $text\n"; return true; });
function letters(string $s, array $at): string { $out = ''; foreach ($at as $i) { $c = $s[$i]; $out .= $c . '|'; if ($c === 'e') { $out .= 'E'; } $c .= '!'; $out .= $c; } return $out . $s; }
echo letters('hello', [0, 1, -1, 4]), "\n", letters(str_repeat('ab', 40) . "\0é", [0, 80, 81, -1]) === '' ? '' : 'long', "\n";
echo letters('abc', [1, 3, -4, 0]), "\n";
foreach (['1', '01', 1.0, true, null, 'x', '1x', [], new Bag] as $i) { try { var_dump(letters('abc', [$i])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; } }
function any(mixed $base, mixed $i): mixed { return $base[$i]; }
foreach ([[['a', 'b'], 1], ['text', 2], [new Bag, 3], [null, 1], [12, 0], [['k' => 'v'], 'k'], ['', 0]] as [$b, $i]) { try { var_dump(any($b, $i)); } catch (Throwable $e) { echo $e->getMessage(), "\n"; } }
function parts(mixed $from): void { [$first, $second] = $from; var_dump($first, $second); }
parts('ab'); parts(['x', 'y']); parts(null);
$s = 'xyz'; $r = &$s; $c = $r[1]; $c[0] = 'Q'; echo $c, $s, "\n"; $s[1] = $s[0]; echo $s, $r[-1], "\n";
$keys = ['5' => 'five', 'q' => 'cue']; $digits = 'q5'; echo $keys[$digits[0]], $keys[$digits[1]], "\n"; $n = '7a'[0]; var_dump($n + 1, $n === '7', $n == 7, [$n => 1]);
function sizes(mixed $v): void {
    try { var_dump(count($v)); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
    try { var_dump(strlen($v)); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
    var_dump(is_string($v), is_array($v), is_int($v), is_null($v), is_bool($v), is_object($v), is_float($v), is_numeric($v), is_scalar($v), is_iterable($v), is_callable($v));
}
$hole = [1, 2, 3]; unset($hole[1]);
foreach ([[], [1, 2], $hole, ['a' => 1], 'strlen', '12', '', 5, 1.5, true, null, new Bag, fn() => 1] as $v) { sizes($v); }
function has(mixed $k, mixed $in): void { try { var_dump(array_key_exists($k, $in)); } catch (Throwable $e) { echo $e->getMessage(), "\n"; } }
foreach ([0, '1', 'k', 1.7, null, true, 'none', []] as $k) { has($k, ['zero', 'one', 'k' => null, '' => 1]); } has('k', 'text');
$row = ['k' => 1]; $also = &$row; has('k', $also); $u = &$row['k']; var_dump(array_key_exists('k', $row), count($also), is_int($u));

// A string gives its characters to a read, but not to a list.
function lists(array $values): void {
    foreach ($values as $value) {
        for ($i = 0; $i < 3; $i++) {
            [$first, $second] = $value;
            ['a' => $named] = $value;
            var_dump($first, $second, $named);
        }
    }
}
set_error_handler(function (int $level, string $message): bool { echo "  [$message]\n"; return true; });
lists([[1, 2, 'a' => 3], 'text', str_repeat('ab', 2), '', null, 5, new ArrayObject(['x', 'y', 'a' => 'z'])]);
--EXPECT--
h|h!e|Ee!o|o!o|o!hello
long
[5] Uninitialized string offset 3
[5] Uninitialized string offset -4
b|b!|!|!a|a!abc
string(7) "b|b!abc"
string(7) "b|b!abc"
[5] String offset cast occurred
string(7) "b|b!abc"
[5] String offset cast occurred
string(7) "b|b!abc"
[5] String offset cast occurred
string(7) "a|a!abc"
TypeError: Cannot access offset of type string on string
[5] Illegal string offset "1x"
string(7) "b|b!abc"
TypeError: Cannot access offset of type array on string
TypeError: Cannot access offset of type Bag on string
string(1) "b"
string(1) "x"
string(5) "bag 3"
[9] Trying to access array offset on null
NULL
[9] Trying to access array offset on int
NULL
string(1) "v"
[9] Uninitialized string offset 0
string(0) ""
[11] Cannot use string as array
[11] Cannot use string as array
NULL
NULL
string(1) "x"
string(1) "y"
NULL
NULL
Qxyz
xxzz
cuefive
int(8)
bool(true)
bool(true)
array(1) {
  [7]=>
  int(1)
}
int(0)
strlen(): Argument #1 ($string) must be of type string, array given
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
int(2)
strlen(): Argument #1 ($string) must be of type string, array given
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
int(2)
strlen(): Argument #1 ($string) must be of type string, array given
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
int(1)
strlen(): Argument #1 ($string) must be of type string, array given
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
count(): Argument #1 ($value) must be of type Countable|array, string given
int(6)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(true)
count(): Argument #1 ($value) must be of type Countable|array, string given
int(2)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(true)
bool(false)
bool(false)
count(): Argument #1 ($value) must be of type Countable|array, string given
int(0)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
count(): Argument #1 ($value) must be of type Countable|array, int given
int(1)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(true)
bool(false)
bool(false)
count(): Argument #1 ($value) must be of type Countable|array, float given
int(3)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
count(): Argument #1 ($value) must be of type Countable|array, true given
int(1)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
count(): Argument #1 ($value) must be of type Countable|array, null given
[17] strlen(): Passing null to parameter #1 ($string) of type string is deprecated
int(0)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
counted
int(7)
strlen(): Argument #1 ($string) must be of type string, Bag given
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
count(): Argument #1 ($value) must be of type Countable|array, Closure given
strlen(): Argument #1 ($string) must be of type string, Closure given
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(true)
bool(true)
bool(true)
bool(true)
[22] Implicit conversion from float 1.7 to int loses precision
bool(true)
[22] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
bool(true)
bool(true)
bool(false)
Cannot access offset of type array on array
array_key_exists(): Argument #2 ($array) must be of type array, string given
bool(true)
bool(true)
int(1)
bool(true)
int(1)
int(2)
int(3)
int(1)
int(2)
int(3)
int(1)
int(2)
int(3)
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
  [Cannot use string as array]
  [Cannot use string as array]
  [Cannot use string as array]
NULL
NULL
NULL
NULL
NULL
NULL
NULL
NULL
NULL
NULL
NULL
NULL
  [Cannot use int as array]
  [Cannot use int as array]
  [Cannot use int as array]
NULL
NULL
NULL
  [Cannot use int as array]
  [Cannot use int as array]
  [Cannot use int as array]
NULL
NULL
NULL
  [Cannot use int as array]
  [Cannot use int as array]
  [Cannot use int as array]
NULL
NULL
NULL
string(1) "x"
string(1) "y"
string(1) "z"
string(1) "x"
string(1) "y"
string(1) "z"
string(1) "x"
string(1) "y"
string(1) "z"
