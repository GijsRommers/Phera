--TEST--
Nested calls resume positional arguments once across coercion, aliases, exceptions, unpacking and yield
--FILE--
<?php
function computed($n) {
    $values = [$n];
    return $values[0];
}
function collect_values(int $n, float $weight, $data = [], $label = 'default') {
    $data[] = $n;
    echo func_num_args(), ':', json_encode([$weight, $data, $label]), "\n";
}
function append_value($n, &$data, $suffix) {
    $data[] = $n + $suffix;
}
function delayed($n) {
    collect_values(computed($n), yield 'weight', computed([$n+1]));
}
$data = [1];
$alias =& $data;
for ($i = 1; $i <= 2; ++$i) {
    collect_values(computed("2"), $i, $alias);
    collect_values(computed($i), computed(0.5), ...[[$i], "item"]);
    try {
        collect_values(computed([]), computed(2), $data);
    } catch (TypeError $e) {
        echo explode(', called in', $e->getMessage())[0], "\n";
    }
    append_value(computed($i), $data, computed(10));
    echo json_encode($alias), "\n";
}
$g = delayed(20);
echo $g->current(), "\n";
$g->send(2);
--EXPECT--
3:[1,[1,2],"default"]
4:[0.5,[1,1],"item"]
collect_values(): Argument #1 ($n) must be of type int, array given
[1,11]
3:[2,[1,11,2],"default"]
4:[0.5,[2,2],"item"]
collect_values(): Argument #1 ($n) must be of type int, array given
[1,11,12]
weight
3:[2,[21,20],"default"]
