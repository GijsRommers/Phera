--TEST--
Heap comparator frames, reentrant writes and queue destruction during iteration
--FILE--
<?php
class TraceMaxHeap extends SplMaxHeap {
    protected function compare(mixed $a, mixed $b): int {
        $caller = debug_backtrace(0, 2)[1] ?? null;
        if ($caller) echo $caller['class'], $caller['type'], $caller['function'], ' ';
        echo "$a,$b\n";
        return $a <=> $b;
    }
}
$heap = new TraceMaxHeap;
foreach ([1, 2, 3] as $n) $heap->insert($n);
$copy = clone $heap;
$heap->extract();
foreach ($copy as $n) echo "$n\n";
class CallbackHeap extends SplMaxHeap {
    protected function compare(mixed $a, mixed $b): int {
        echo __METHOD__, " ", $a, " ", $b, "\n";
        try { $this->insert(7); }
        catch (RuntimeException $e) { echo $e->getMessage(), "\n"; }
        throw new LogicException("comparison");
    }
}
$h = new CallbackHeap;
$h->insert(1);
try { $h->insert(3); } catch (Throwable $e) {
    echo get_class($e), ' ', $e->getMessage(), ' ', implode('/', array_column($e->getTrace(), 'function')), "\n";
}
var_dump($h->isCorrupted());
try { $h->extract(); } catch (RuntimeException $e) { echo $e->getMessage(), "\n"; }
class Marker {
    public function __construct(public int $id) {}
    public function __destruct() { echo "drop $this->id\n"; }
}
$q = new SplPriorityQueue;
$q->setExtractFlags(SplPriorityQueue::EXTR_PRIORITY);
$q->insert(new Marker(1), 1);
$q->insert(new Marker(2), 3);
$q->insert('end', 2);
foreach ($q as $k => $v) { echo "$k=$v\n"; }
echo "done\n";
--EXPECT--
SplHeap->insert 1,2
SplHeap->insert 2,3
SplHeap->extract 2,1
SplHeap->extract 2,2
3
2,1
2,2
2
1
CallbackHeap::compare 1 3
Heap cannot be changed when it is already being modified.
LogicException comparison compare/insert
bool(true)
Heap is corrupted, heap properties are no longer ensured.
2=3
drop 2
1=2
0=1
drop 1
done
