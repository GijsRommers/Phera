--TEST--
SplPriorityQueue preserves extraction order and flags as priority types change
--FILE--
<?php
$queue = new SplPriorityQueue;
$queue->insert('first', 10);
$queue->insert('second', 10);
$queue->insert('third', 10);
$queue->insert('last', 7);
$queue->setExtractFlags(SplPriorityQueue::EXTR_BOTH);
echo json_encode($queue->extract()), "\n";
$queue->insert('mixed', '11');
echo json_encode($queue->extract()), "\n";
while (!$queue->isEmpty()) {
    echo json_encode($queue->extract()), "\n";
}
$queue->insert('value', 5);
$queue->setExtractFlags(SplPriorityQueue::EXTR_PRIORITY);
var_dump($queue->extract());
try {
    $queue->extract();
} catch (RuntimeException $e) {
    echo $e->getMessage(), "\n";
}
--EXPECT--
{"data":"first","priority":10}
{"data":"mixed","priority":"11"}
{"data":"second","priority":10}
{"data":"third","priority":10}
{"data":"last","priority":7}
int(5)
Can't extract from an empty heap
