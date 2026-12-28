--TEST--
A suspended loop keeps the current key and value through a break, a long traversal and reference yields
--FILE--
<?php
function descending($start, $end) {
    for ($i = $start; $i >= $end; --$i) yield $i => $i;
    return $i;
}
function relay($items) {
    return yield from $items;
}
$leaf = descending(9, 3);
$view = relay(relay($leaf));
$total = 0;
foreach ($view as $key => $value) {
    $total += $value;
    if ($value === 5) break;
}
echo "$total $key $value ", $leaf->key(), ' ', $view->current(), "\n";
$view->next();
echo $view->key(), ' ', $view->current(), "\n";
$view->next();
$view->next();
echo $leaf->getReturn(), ' ', $view->getReturn(), "\n";

function increasing($start, $limit) {
    for ($i = $start; $i < $limit; $i++) yield $i;
    return $i;
}
function sum($source) {
    $sum = 0;
    foreach ($source as $value) $sum += $value;
    echo "$sum $value ", $source->getReturn(), "\n";
}
sum(relay(increasing(1, 100003)));
sum(increasing(1, '5'));

function keyed($source) {
    $sum = PHP_INT_MAX - 2;
    $seen = 0;
    foreach ($source as $key => $value) {
        ++$seen;
        $sum += $value;
    }
    var_dump(is_float($sum), $seen, $key, $value);
}
keyed(relay(increasing(1, 6)));

function &aliases(&$values) {
    for ($i = 0; $i < 3; ++$i) yield $values[$i];
}
$values = [2, 4, 6];
foreach (aliases($values) as &$value) $value += 3;
unset($value);
echo implode(',', $values), "\n";
--EXPECT--
35 5 5 5 5
4 4
2 2
5000250003 100002 100003
10 4 5
bool(true)
int(5)
int(4)
int(5)
5,7,9
