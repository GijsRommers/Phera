--TEST--
Nested generator foreach resumes at calls, exhaustion and array delegation
--FILE--
<?php
function source() {
    yield 'a' => 1;
    yield 'b' => 2;
    echo "call\n";
    yield 'c' => 3;
    return 'done';
}
function relay($items) {
    foreach ($items as $k => $v) yield $k => $v + 1;
}
$inner = source();
$outer = relay($inner);
foreach ($outer as $k => $v) {
    echo "$k=$v/", $inner->key(), '=', $inner->current(), "\n";
}
echo $inner->getReturn(), "\n";
function entries(&$r) {
    yield from [1, 2, &$r, 4];
    yield 5;
}
$r = 3;
foreach (relay(entries($r)) as $v) {
    if ($v === 3) $r = 30;
    echo "$v\n";
}
$chain = [10, 20, 30];
for ($n = 0; $n < 12; ++$n) $chain = relay($chain);
foreach ($chain as $v) echo "$v\n";
?>
--EXPECT--
a=2/a=1
b=3/b=2
call
c=4/c=3
done
2
3
31
5
6
22
32
42
