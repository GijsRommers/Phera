--TEST--
Array union preserves references, cursor, COW, append position and destructor timing
--FILE--
<?php
class Token {
    function __destruct() { echo "drop\n"; }
}
function mergeKeys($left, $right) { return $left + $right; }
$cell = 'a';
$left = [0 => 'wins', 'x' => &$cell, 4 => new Token];
next($left);
$right = [0 => 'loses', 'y' => &$cell, 5 => ['base']];
$union = mergeKeys($left, $right);
$union['x'] .= 'b';
$union[5][] = 'copy';
echo key($left), '/', key($union), ' ', $union[0], ' ', $union['y'], ' ', $right['y'], "\n";
echo json_encode([$right[5], $union[5], array_keys($union)]), "\n";
unset($left, $right);
echo "held\n";
unset($union);
$empty = [9 => 0];
unset($empty[9]);
$after = mergeKeys($empty, ['k' => 1]);
$after[] = 'new';
echo json_encode(array_keys($after)), "\n";
try { mergeKeys([], 1); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
x/x wins ab ab
[["base"],["base","copy"],[0,"x",4,"y",5]]
held
drop
["k",10]
Unsupported operand types: array + int
