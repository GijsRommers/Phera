--TEST--
Sending through yield from preserves whether the delegate was rewound independently
--FILE--
<?php
function numbers() {
    for ($i = 0; $i < 9; ++$i) yield $i;
}
function relay($items) {
    yield from $items;
}
function advance($g) {
    for ($i = 0; $i < 4; ++$i) $g->send($i);
}
function checkRewind($g) {
    try {
        $g->rewind();
        echo "ok ", $g->current(), "\n";
    } catch (Exception $e) {
        echo $e->getMessage(), "\n";
    }
}
foreach ([true, false] as $prime) {
    $leaf = numbers();
    $outer = relay($leaf);
    if ($prime) $leaf->rewind();
    $outer->rewind();
    advance($outer);
    checkRewind($leaf);
    checkRewind($outer);
}
?>
--EXPECT--
ok 4
Cannot rewind a generator that was already run
Cannot rewind a generator that was already run
Cannot rewind a generator that was already run
