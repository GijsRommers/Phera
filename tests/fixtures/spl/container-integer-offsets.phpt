--TEST--
SPL container offsets preserve null checks, bounds, order and method overrides
--FILE--
<?php
foreach ([new SplFixedArray(3),new SplDoublyLinkedList,new SplQueue,new SplStack] as $a) {
    if (!($a instanceof SplFixedArray)) foreach ([null,null,null] as $v) $a[]=$v;
    echo get_class($a), "\n";
    $n = 8; $alias =& $n;
    $a[0]=$alias; $a[1]=null; $a[2]=['v'=>2]; $n=9;
    foreach ([0,1,2,-1,3,'0'] as $i) {
        echo "$i ", (int)isset($a[$i]), (int)$a->offsetExists($i), " ";
        try { echo json_encode([$a[$i], $a->offsetGet($i)]); } catch (Throwable $e) {echo get_class($e), ' ', $e->getMessage();}
        echo "\n";
    }
    try { $a[3]=11; } catch (Throwable $e) {echo get_class($e), ' ', $e->getMessage(), "\n";}
    if ($a instanceof SplDoublyLinkedList && get_class($a)==='SplDoublyLinkedList') $a->setIteratorMode(2);
    foreach ($a as $k=>$v) echo "$k=",json_encode($v)," ";
    echo "|",json_encode([$a[0],$a[2]]),"\n";
}
class CustomFixed extends SplFixedArray {
    public function offsetGet(mixed $i): mixed {echo "read "; return parent::offsetGet($i);}
    public function offsetSet(mixed $i, mixed $v): void {echo "write "; parent::offsetSet($i,$v);}
}
$a=new CustomFixed(1);
$a[0]=42;
echo $a[0],"\n";
--EXPECT--
SplFixedArray
0 11 [8,8]
1 00 [null,null]
2 11 [{"v":2},{"v":2}]
-1 00 OutOfBoundsException Index invalid or out of range
3 00 OutOfBoundsException Index invalid or out of range
0 11 [8,8]
OutOfBoundsException Index invalid or out of range
0=8 1=null 2={"v":2} |[8,{"v":2}]
SplDoublyLinkedList
0 11 [8,8]
1 11 [null,null]
2 11 [{"v":2},{"v":2}]
-1 00 OutOfRangeException SplDoublyLinkedList::offsetGet(): Argument #1 ($index) is out of range
3 00 OutOfRangeException SplDoublyLinkedList::offsetGet(): Argument #1 ($index) is out of range
0 11 [8,8]
OutOfRangeException SplDoublyLinkedList::offsetSet(): Argument #1 ($index) is out of range
2={"v":2} 1=null 0=8 |[{"v":2},8]
SplQueue
0 11 [8,8]
1 11 [null,null]
2 11 [{"v":2},{"v":2}]
-1 00 OutOfRangeException SplDoublyLinkedList::offsetGet(): Argument #1 ($index) is out of range
3 00 OutOfRangeException SplDoublyLinkedList::offsetGet(): Argument #1 ($index) is out of range
0 11 [8,8]
OutOfRangeException SplDoublyLinkedList::offsetSet(): Argument #1 ($index) is out of range
0=8 1=null 2={"v":2} |[8,{"v":2}]
SplStack
0 11 [8,8]
1 11 [null,null]
2 11 [{"v":2},{"v":2}]
-1 00 OutOfRangeException SplDoublyLinkedList::offsetGet(): Argument #1 ($index) is out of range
3 00 OutOfRangeException SplDoublyLinkedList::offsetGet(): Argument #1 ($index) is out of range
0 11 [8,8]
OutOfRangeException SplDoublyLinkedList::offsetSet(): Argument #1 ($index) is out of range
2=8 1=null 0={"v":2} |[8,{"v":2}]
write read 42
