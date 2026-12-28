--TEST--
Sending and throwing into a delegated loop preserves the last yield and return value
--FILE--
<?php
function accept($n) {
    $sum = 0;
    try {
        for ($i = 0; $i < $n; ++$i) $sum += yield $i;
    } catch (LogicException $error) {
        echo $error->getMessage(), " at $i\n";
        yield 'caught' => $sum;
    } finally {
        echo "finally $i\n";
    }
    return $sum;
}
function relay($items) {
    return yield from $items;
}
$inner = accept(10);
$outer = relay(relay($inner));
$outer->rewind();
for ($i = 1; $i < 5; ++$i) $outer->send($i);
echo $outer->key(), ' ', $inner->current(), "\n";
echo $outer->send('6'), "\n";
echo $outer->throw(new LogicException('stop')), ' ', $outer->key(), "\n";
$outer->next();
echo $inner->getReturn(), ' ', $outer->getReturn(), "\n";
$g = accept(3);
$g->rewind();
for ($i = 0; $i < 3; ++$i) $g->send($i);
echo $g->getReturn(), "\n";
--EXPECT--
4 4
5
stop at 5
16 caught
finally 5
16 16
finally 3
3
