<?php
// Built-ins called again and again, while a debugger is connected.
function run() {
    $list = [3, 1, 2];
    for ($i = 0; $i < 3; $i++) {
        $first = reset($list);
        $last = end($list);
        $key = key($list);
        echo $first, $last, $key, strlen("text$i"), max($first, $i), " ";
        sort($list);
        preg_match('/(\d)/', "a$i", $found);
        echo $found[1], array_pop($list), array_push($list, 9), str_repeat("x", times: 2), max(...$list), "\n";
        $object = new ArrayObject($list);
        echo count($object), json_encode(next($list)), intdiv("7", 2), "\n";
    }
}
run();
$list = [5, 6];
$x = reset($list); $x = reset($list); $y = next($list); $y = next($list);
echo $x, json_encode($y), "\n";
foreach ([1, 2] as $i) {
    try { echo array_combine([$i], []); } catch (ValueError $error) { echo get_class($error), count($error->getTrace()), "\n"; }
}
