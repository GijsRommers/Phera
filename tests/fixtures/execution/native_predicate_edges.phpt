--TEST--
Native predicates preserve aliases, short-circuit branches and PHP warning reentry
--FILE--
<?php
namespace Predicate;

function classify($s) {
    $m = ['old'];
    $alias =& $m;
    for ($i = 0; $i < 2; ++$i) {
        if (preg_match('/^(\\d+)/', $s, $m) && is_numeric($s)) {
            echo "number ", $alias[1], "\n";
        } elseif (!is_numeric($s) && preg_match('/[a-z]/', $s, $m)) {
            echo "text ", $alias[0], "\n";
        } else {
            echo "other ", count($alias), "\n";
        }
    }
    $pos = strpos($s, 'a');
    echo $pos ? 'later ' : 'first or absent ';
    var_dump($pos);
    $first = mb_substr($s, 0, 1);
    if ($first === 'a') echo "A\n";
    elseif ($first === 'b') echo "B\n";
    elseif ($first !== '0') echo "neither\n";
    else echo "zero\n";
}

function invalid($pattern, $s, &$out) {
    if (preg_match($pattern, $s, $out)) echo "hit\n";
    else echo "miss\n";
}
foreach (['0', 'a', 'ba', ''] as $s) classify($s);
set_error_handler(function ($severity, $message) {
    echo 'warning ', is_numeric('42') ? 'once' : 'bad', "\n";
    return true;
});
$m = ['old'];
invalid('/a/', 'a', $m);
invalid('/[/', 'a', $m);
var_dump($m);
restore_error_handler();
--EXPECT--
number 0
number 0
first or absent bool(false)
zero
text a
text a
first or absent int(0)
A
text b
text b
later int(1)
B
other 0
other 0
first or absent bool(false)
neither
hit
warning once
miss
array(1) {
  [0]=>
  string(1) "a"
}
