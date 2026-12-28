--TEST--
Elements that a loop by reference did not get to are plain in every built-in function
--FILE--
<?php
// Until a loop by reference gets to an element, a function that puts the references of an array in another finds a plain value.
class Loud { function __construct(public $name) {} function __destruct() { echo "drop {$this->name}\n"; } }
function one() { $a = [1, 2]; foreach ($a as &$v) { $b = $a; break; } return $a; }
function touched(&$x) {}
function up(&$x) { $x++; return true; }
function second($c, &$x) { $x++; }
function both(&$x, &$y) { return [$x, $y]; }

$a = [1, 2]; foreach ($a as &$v) { $b = array_pad($a, 3, 0); break; } $a[1] = 9; echo $b[1], "\n";
$a = [1, 2]; foreach ($a as &$v) { $b = array_pad($a, -3, 0); break; } $a[1] = 9; echo $b[2], "\n";
$a = ['x' => 1, 'y' => 2]; foreach ($a as &$v) { $b = array_pad($a, 3, 0); break; } $a['y'] = 9; echo $b['y'], "\n";
$a = [1, 2]; foreach ($a as &$v) { $b = preg_grep('/./', $a); break; } $a[1] = 9; echo $b[1], "\n";
$a = [1, 2]; foreach ($a as &$v) { $b = $a; uksort($b, fn($x, $y) => $x <=> $y); break; } $a[1] = 9; echo $b[1], "\n";
$a = ['a', 'b']; foreach ($a as &$v) { $b = mb_convert_encoding($a, 'UTF-8', 'UTF-8'); break; } $a[1] = 9; echo $b[1], "\n";

echo "However many loops ended since:\n";
$a = one(); for ($i = 0; $i < 1000; $i++) one();
$b = array_map(null, $a, [0, 0]); $a[1] = 9; echo $b[1][0], "\n";
$kept = []; for ($i = 0; $i < 1000; $i++) $kept[] = one();
foreach ($kept as $i => $a) { $b = array_pad($a, 3, 0); $a[1] = 9; if ($b[1] !== 2) echo "wrong at $i\n"; }

echo "A reference that was there before the loop stays one:\n";
$a = [1, 2]; foreach ($a as &$v) {} unset($v);
foreach ($a as &$v) { $b = $a; unset($b); break; } unset($v);
$c = preg_grep('/./', $a); $a[1] = 5; echo $c[1], "\n";

echo "And one that the body takes:\n";
$a = [1, 2]; foreach ($a as &$v) { $b = $a; unset($b); $x = &$a[1]; unset($x); break; } unset($v);
$c = array_pad($a, 3, 0); $a[1] = 5; echo $c[1], "\n";
$a = [1, 2]; foreach ($a as &$v) { $b = $a; unset($b); touched($a[1]); break; } unset($v);
$c = array_pad($a, 3, 0); $a[1] = 5; echo $c[1], "\n";

echo "Destructors:\n";
$a = [1, new Loud('second')]; foreach ($a as &$v) { $b = array_pad($a, 3, 0); break; }
$a[1] = 9; echo "before\n"; unset($b); echo "after\n";
$a = [1, new Loud('kept')]; foreach ($a as &$v) { $b = $a; break; }
$a[1] = 9; echo "before\n"; unset($b); echo "after\n";

echo "By-reference parameters:\n";
set_error_handler(function ($level, $message) { echo $message, "\n"; return true; });
$a = [1, 2]; foreach ($a as &$v) { echo json_encode(call_user_func_array('both', $a)), "\n"; break; }
$a = [1, 2]; foreach ($a as &$v) { echo json_encode(array_filter($a, 'up')), "\n"; break; }
$a = [1, 2]; foreach ($a as &$v) { array_reduce($a, 'second'); array_find($a, 'up'); break; }
echo json_encode($a), "\n";
--EXPECT--
2
2
2
2
2
b
However many loops ended since:
2
A reference that was there before the loop stays one:
5
And one that the body takes:
5
5
Destructors:
before
drop second
after
before
drop kept
after
By-reference parameters:
both(): Argument #2 ($y) must be passed by reference, value given
[1,2]
up(): Argument #1 ($x) must be passed by reference, value given
[2,2]
second(): Argument #2 ($x) must be passed by reference, value given
[3,2]
