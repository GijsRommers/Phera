<?php
// Included from inside a function: the loop shares the caller's variables.
for ($j = 0; $j < $n; $j++) {
    $total += $j;
    $obj->add($j);
}
$fromInclude = $j;
