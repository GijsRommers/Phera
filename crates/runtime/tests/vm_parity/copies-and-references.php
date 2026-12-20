<?php
// Arrays and strings are copied when they are written; `&` shares them.

function appended(array $items): int
{
    $items[] = 'more';
    return count($items);
}

function append(array &$items, mixed $value): void
{
    $items[] = $value;
}

function &first(array &$items): mixed
{
    return $items[0];
}

$a = [1, 2, 3];
$b = $a;
$b[] = 4;
$a[0] = 9;
echo implode(',', $a), '|', implode(',', $b), "\n";

$a = ['x' => ['y' => 1]];
$b = $a;
$b['x']['y']++;
$b['x']['z'] = 5;
var_dump($a, $b);

// A reference inside an array is shared by its copies.
$inner = &$a['x'];
$copy = $a;
$inner['y'] = 100;
var_dump($copy['x']['y'], $a['x']['y']);
unset($inner);
$a['x']['y'] = 7;
var_dump($copy['x']['y']);

$text = 'abcdefgh';
$longer = $text;
$longer .= 'i';
$longer[0] = 'Z';
echo $text, ' ', $longer, ' ', $longer[-1], "\n";
$short = 'abc';
$short[5] = 'x';
var_dump($short);
for ($i = 0; $i < 5; $i++) {
    $text .= $text;
    $kept[] = $text;
}
var_dump(array_map('strlen', $kept), substr($kept[1], 0, 10));

$queue = [1];
echo appended($queue), count($queue), "\n";
append($queue, 2);
append($queue, 3);
echo implode(',', $queue), "\n";
$head = &first($queue);
$head = 'head';
echo $queue[0], "\n";
unset($head);

$i = 1;
$j = &$i;
$j++;
echo $i, $j, "\n";
unset($j);
$j = 5;
echo $i, "\n";

foreach ($queue as $key => &$value) {
    $value = "$value-$key";
}
unset($value);
print_r($queue);

// By value the loop sees the array as it was, by reference as it grows.
$list = [1, 2, 3];
foreach ($list as $value) {
    if ($value === 2) {
        $list[] = 4;
    }
}
echo count($list), "\n";
foreach ($list as &$value) {
    if (count($list) < 7) {
        $list[] = $value * 10;
    }
}
unset($value);
echo implode(',', $list), "\n";
foreach ($list as $key => &$value) {
    if ($key === 1) {
        unset($list[2], $list[3]);
    }
    echo $key, ' ';
}
unset($value);
echo "\n";

$mixed = [5 => 'a', 'b', '7' => 'c', 'k' => 'd', true => 'f', -3 => 'g'];
unset($mixed[6]);
$mixed[] = 'n';
print_r($mixed);
[$p, [1 => $q]] = [1, [2, 3]];
['k' => $r] = ['k' => 4];
echo $p, $q, $r, "\n";
[$p, $q] = [$q, $p];
echo $p, $q, "\n";

$big = [];
for ($i = 0; $i < 100; $i++) {
    $big["k$i"] = $i;
}
unset($big['k50']);
foreach ($big as $key => $value) {
    if ($value > 48 && $value < 53) {
        echo $key, ' ';
    }
}
echo count($big), isset($big['k99']) ? 'y' : 'n', isset($big['k50']) ? 'y' : 'n', "\n";
var_dump([1, 2] + [5, 6, 7], [1, 2] == [1 => 2, 0 => 1], [1, 2] === [1 => 2, 0 => 1], [...[1, 2], ...['k' => 3], 4]);

$counter = 0;
$count = function () use (&$counter): int {
    return ++$counter;
};
$count();
$count();
$value = 3;
$fixed = fn(int $times): int => $value * $times;
$value = 100;
echo $counter, ' ', $fixed(2), "\n";

$sorted = ['b' => 2, 'a' => 1, 'c' => 3];
$before = $sorted;
ksort($sorted);
uasort($before, fn($x, $y) => $y <=> $x);
echo json_encode([$sorted, $before]), "\n";
