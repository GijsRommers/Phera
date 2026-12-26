--TEST--
SPL heaps keep iteration and extraction order across breaks and mixed priorities
--FILE--
<?php
foreach ([new SplMinHeap, new SplMaxHeap] as $h) {
    $x = 4;
    $alias =& $x;
    $h->insert($alias);
    $x = 10;
    foreach ([PHP_INT_MIN, PHP_INT_MAX, 0, 4, -1] as $v) $h->insert($v);
    $copy = clone $h;
    echo get_class($h), " ", $h->extract(), " ", $h->top(), "\n";
    foreach ($h as $key => $v) {
        echo "$key=$v ";
        if ($key === 3) break;
    }
    echo "|", $h->count(), " ", $h->extract(), "\n";
    foreach ($copy as $key => $v) echo "$key=$v ";
    echo "|", $copy->count(), "\n";
    try { $copy->extract(); } catch (RuntimeException $e) { echo $e->getMessage(), "\n"; }
}
$h = new SplMaxHeap;
foreach ([1, 2, 3, 4] as $n) $h->insert($n);
foreach ($h as $key => $v) {
    echo "$key=$v ";
    if ($v === 4) $h->insert("3.5");
}
echo "|", $h->count(), "\n";
$q = new SplPriorityQueue;
foreach (['a', 'b', 'c', 'd'] as $s) $q->insert($s, 8);
foreach ($q as $k => $v) {
    echo $k, "=", json_encode($v), " ";
    $q->setExtractFlags($k === 3 ? SplPriorityQueue::EXTR_PRIORITY : SplPriorityQueue::EXTR_BOTH);
}
echo "|", $q->count(), "\n";
class Inverted extends SplMinHeap {
    protected function compare(mixed $a, mixed $b): int {
        echo "compare($a,$b) ";
        return $a <=> $b;
    }
}
$h = new Inverted;
$h->insert(1);
$h->insert(2);
echo $h->extract(), " ", $h->extract(), "\n";
$h = new SplMinHeap;
foreach (["20", "001", "2e0", (string)10, "a", "1.5"] as $v) $h->insert($v);
echo $h->extract(), " ";
foreach ($h as $v) echo "$v ";
echo "|\n";
$q = new SplPriorityQueue;
foreach (["9", "10", "9", 5, "12", "15.5"] as $i => $p) $q->insert($i, $p);
echo $q->extract(), " ";
foreach ($q as $k => $v) echo "$k=$v ";
echo "|\n";
--EXPECT--
SplMinHeap -9223372036854775808 -1
4=-1 3=0 |4 0
5=-9223372036854775808 4=-1 3=0 2=4 1=4 0=9223372036854775807 |0
Can't extract from an empty heap
SplMaxHeap 9223372036854775807 4
4=4 3=4 |4 4
5=9223372036854775807 4=4 3=4 2=0 1=-1 0=-9223372036854775808 |0
Can't extract from an empty heap
3=4 3=3.5 2=3 1=2 0=1 |0
3="a" 2=8 1={"data":"c","priority":8} 0={"data":"b","priority":8} |0
compare(1,2) 2 1
001 1.5 2e0 10 20 a |
5 4=4 3=1 2=0 1=2 0=3 |
