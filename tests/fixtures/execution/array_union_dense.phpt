--TEST--
Dense array unions preserve aliases, cursor, append keys and destructor order
--FILE--
<?php
function combine($left, $right) { return $left + $right; }
class Item {
    function __construct(private string $id) {}
    function __destruct() { echo "drop $this->id\n"; }
}
$x = 1;
$left = [&$x, new Item('left'), 'wins'];
next($left);
$right = [2 => 'loses', 'item' => new Item('right'), 'ref' => &$x, 7 => [1], 'hole' => null];
unset($right['hole']);
$out = combine($left, $right);
$out[0]++;
$out[7][] = 2;
$out[] = 9;
echo json_encode([key($out), array_keys($out), $out[2], $out['ref'], $right[7], $out[7]]), "\n";
unset($left, $right);
echo "held\n";
unset($out);
$left = ['a', 'b'];
$alias =& $left[0];
unset($alias);
$right = [99, 98, 97, 96];
$other =& $right[2];
unset($other);
end($left);
next($left);
$out = combine($left, $right);
$alias =& $left[0];
$alias = 'c';
$other =& $right[2];
$other = 3;
echo json_encode([key($out), $out, $left, $right]), "\n";
$left = [-2 => 'first', -1 => 'second'];
$right = [-2 => 0, -1 => 1, 0 => 2];
next($left);
$out = combine($left, $right);
$out[] = 3;
echo json_encode([key($out), $out]), "\n";

$right = ['field' => 42];
$alias =& $right['field'];
unset($alias);
$packed = combine(range(0, 9), $right);
$map = combine(['other' => 1], $right);
$assigned = [];
$assigned += $right;
$alias =& $right['field'];
$alias = 5;
echo json_encode([$packed['field'], $map['field'], $assigned['field'], $right['field']]), "\n";

$history = [20 => 'old'];
unset($history[20]);
foreach ([[7 => 1], [8 => 1], ['k' => 1, 0 => 2]] as $right) {
    $out = combine($history, $right);
    $out[] = 2;
    echo array_key_last($out), "\n";
}
--EXPECT--
[1,[0,1,2,"item","ref",7,8],"wins",2,[1],[1,2]]
held
drop left
drop right
[0,["a","b",97,96],["c","b"],[99,98,3,96]]
[-1,{"-2":"first","-1":"second","0":2,"1":3}]
[42,42,42,5]
8
21
21
