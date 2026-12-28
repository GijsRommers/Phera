--TEST--
Live SPL iteration observes aliases and holes and queue release preserves destructor order
--FILE--
<?php
$ref = 2;
foreach ([new ArrayObject([1, &$ref]), new ArrayIterator([1, &$ref])] as $a) {
    $a[] = 3;
    $a[] = 4;
    $a[] = 5;
    $copy = $a->getArrayCopy();
    foreach ($a as $k => $v) {
        echo "$k=$v ";
        if ($k === 0) {
            $ref = 20;
            unset($a[2]);
            $a[] = 6;
        }
    }
    echo "|", json_encode($copy), "\n";
}
class Watch {
    public function __construct(public int $n) {}
    public function __destruct() {echo "drop ", $this->n, "\n";}
}
$q = new SplQueue;
for ($i = 1; $i <= 3; ++$i) $q->enqueue(new Watch($i));
$q->rewind();
$q->dequeue();
unset($q);
--EXPECT--
0=1 1=20 3=4 4=5 5=6 |[1,20,3,4,5]
0=1 1=20 3=4 4=5 5=6 |[1,20,3,4,5]
drop 1
drop 3
drop 2
