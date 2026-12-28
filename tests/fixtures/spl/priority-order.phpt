--TEST--
Integer heap ties and mixed priorities keep the serialized and extracted order
--FILE--
<?php
$q = new SplPriorityQueue;
$q->setExtractFlags(SplPriorityQueue::EXTR_BOTH);
foreach ([5, 5, PHP_INT_MIN, PHP_INT_MAX, 5, 6, 3, 5] as $k => $p) $q->insert($k, $p);
echo json_encode($q->top()), ' ', json_encode($q->extract()), "\n";
$copy = clone $q;
echo json_encode($q->__serialize()), "\n";
$q->insert('str', '5');
$q->insert(88, 5.5);
while ($q->valid()) echo json_encode($q->extract()), "\n";
foreach (unserialize(serialize($copy)) as $k => $pair) echo "$k=", json_encode($pair), "\n";
$q->setExtractFlags(SplPriorityQueue::EXTR_PRIORITY);
$q->insert(2, 4);
echo $q->extract(), "\n";
--EXPECT--
{"data":3,"priority":9223372036854775807} {"data":3,"priority":9223372036854775807}
[[],{"flags":3,"heap_elements":[{"data":5,"priority":6},{"data":0,"priority":5},{"data":7,"priority":5},{"data":1,"priority":5},{"data":4,"priority":5},{"data":2,"priority":-9223372036854775808},{"data":6,"priority":3}]}]
{"data":5,"priority":6}
{"data":88,"priority":5.5}
{"data":"str","priority":"5"}
{"data":1,"priority":5}
{"data":0,"priority":5}
{"data":4,"priority":5}
{"data":7,"priority":5}
{"data":6,"priority":3}
{"data":2,"priority":-9223372036854775808}
6={"data":5,"priority":6}
5={"data":0,"priority":5}
4={"data":1,"priority":5}
3={"data":4,"priority":5}
2={"data":7,"priority":5}
1={"data":6,"priority":3}
0={"data":2,"priority":-9223372036854775808}
4
