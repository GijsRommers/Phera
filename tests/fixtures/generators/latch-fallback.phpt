--TEST--
A resumed generator applies a loop update once if the comparison needs coercion
--FILE--
<?php
function advanceTo(&$limit) {
    for ($i = 0; $i < $limit; $i++) {
        yield $i;
    }
    return $i;
}
$limit = 6;
$source = advanceTo($limit);
foreach ($source as $i) {
    echo "$i\n";
    if ($i === 1) $limit = '3';
}
echo $source->getReturn(), "\n";
?>
--EXPECT--
0
1
2
3
