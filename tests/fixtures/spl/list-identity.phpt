--TEST--
SPL list cursors follow elements through shifts, insertions and reused slots
--FILE--
<?php
foreach ([new SplQueue, new SplStack, new SplDoublyLinkedList] as $list) {
    foreach ([PHP_INT_MIN, 8, 8, PHP_INT_MAX] as $n) $list->push($n);
    echo get_class($list), ' ', $list->bottom(), ' ', $list->top(), "\n";
    $list->rewind();
    $list->next();
    $list->unshift(-10);
    $list->push("tail");
    echo $list->current(), ' ', $list->shift(), ' ', $list->pop(), "\n";
    $copy = clone $list;
    $list[1] = 'updated';
    echo json_encode(iterator_to_array($list)), "\n";
    echo json_encode(iterator_to_array(unserialize(serialize($copy)))), "\n";
    while (!$list->isEmpty()) echo $list->pop(), ' ';
    echo "|\n";
    $list->push(7);
    echo $list->pop(), "\n";
}
$queue = new SplQueue;
for ($i = 0; $i < 9; $i++) $queue->enqueue($i);
for ($i = 0; $i < 5; $i++) $queue->dequeue();
foreach ($queue as $key => $value) {
    echo "$key=$value ";
    if ($key === 0) $queue->enqueue('last');
}
echo "|\n";
$queue->setIteratorMode(SplQueue::IT_MODE_DELETE);
foreach ($queue as $value) echo $value, ' ';
echo '|', count($queue), "\n";
$list = new SplDoublyLinkedList;
foreach (['a', 'b', 'c', 'd'] as $v) $list->push($v);
$list->rewind();
$list->next();
$list->shift();
echo $list->current(), ' ';
$list->pop();
$list->push('e');
$list->add(1, 'x');
$list->next();
echo $list->current(), ' ';
unset($list[2]);
$list->next();
echo $list->current(), "\n";
--EXPECT--
SplQueue -9223372036854775808 9223372036854775807
8 -10 tail
[-9223372036854775808,"updated",8,9223372036854775807]
[-9223372036854775808,8,8,9223372036854775807]
9223372036854775807 8 updated -9223372036854775808 |
7
SplStack -9223372036854775808 9223372036854775807
8 -10 tail
{"3":9223372036854775807,"2":"updated","1":8,"0":-9223372036854775808}
{"3":9223372036854775807,"2":8,"1":8,"0":-9223372036854775808}
9223372036854775807 updated 8 -9223372036854775808 |
7
SplDoublyLinkedList -9223372036854775808 9223372036854775807
8 -10 tail
[-9223372036854775808,"updated",8,9223372036854775807]
[-9223372036854775808,8,8,9223372036854775807]
9223372036854775807 8 updated -9223372036854775808 |
7
0=5 1=6 2=7 3=8 4=last |
5 6 7 8 last |0
b x e
