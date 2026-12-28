--TEST--
Keyed filters preserve extra arguments, sparse keys and references
--FILE--
<?php
function exercise() {
    $shared = 3;
    $items = [-4 => 10, 'drop' => 20, 'saved' => &$shared, 9 => 0];
    unset($items['drop']);
    $kept = array_filter($items, function ($v) use (&$shared, &$items) {
        $key = func_get_arg(1);
        echo $key, '=', $v, ' ', func_num_args(), "\n";
        if ($key === -4) { $shared++; unset($items['saved']); $items[] = 12; }
        return $v;
    }, ARRAY_FILTER_USE_BOTH);
    $shared = 70;
    echo json_encode($kept), "\n";
    $keys = array_filter($kept, function ($key) {
        echo gettype($key), ' ', $key, "\n";
        return is_string($key);
    }, ARRAY_FILTER_USE_KEY);
    $keys['saved']++;
    echo $shared, "\n";
    $a = range(5, 10);
    unset($a[2], $a[4]);
    echo json_encode(array_filter($a, fn($v, $k) => $k % 2, ARRAY_FILTER_USE_BOTH)), "\n";
    echo array_find_key($a, fn($v, $k) => $v === 8 && $k === 3), "\n";
    try {
        array_filter($a, function ($value, $key) {
            if ($key === 3) throw new Exception("stop");
            echo $value, ' ';
            return true;
        }, ARRAY_FILTER_USE_BOTH);
    } catch (Exception $e) { echo $e->getMessage(), "\n"; }
}
exercise();
exercise();
--EXPECT--
-4=10 2
saved=4 2
9=0 2
{"-4":10,"saved":70}
integer -4
string saved
71
{"1":6,"3":8,"5":10}
3
5 6 stop
-4=10 2
saved=4 2
9=0 2
{"-4":10,"saved":70}
integer -4
string saved
71
{"1":6,"3":8,"5":10}
3
5 6 stop
