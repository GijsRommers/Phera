--TEST--
A callback can scan the same pattern while alternating empty matches and anchored retries
--FILE--
<?php
$pattern = '/(?:|([ab]))/';
$result = preg_replace_callback($pattern, function ($outer) use ($pattern) {
    preg_match_all($pattern, 'b', $nested, PREG_SET_ORDER | PREG_OFFSET_CAPTURE);
    echo $outer[0][1], ':', $outer[1][0] ?? '-', ':', $nested[1][1][0], "\n";
    return '[' . $outer[0][0] . ']';
}, 'ab', -1, $count, PREG_OFFSET_CAPTURE);
echo $result, ' ', $count, "\n";
?>
--EXPECT--
0:-:b
0:a:b
1:-:b
1:b:b
2:-:b
[][a][][b][] 5
