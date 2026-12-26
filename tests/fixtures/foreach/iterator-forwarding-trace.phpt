--TEST--
Forwarded SPL methods appear in live traces and leave no frames behind
--FILE--
<?php
function frames(array $trace): void {
    foreach ($trace as $frame) {
        echo $frame['class'], $frame['type'], $frame['function'],
            isset($frame['file']) ? " from PHP\n" : " internal\n";
    }
}
class TracedRows implements Iterator {
    public function rewind(): void { frames(debug_backtrace()); }
    public function valid(): bool { return false; }
    public function current(): mixed { return null; }
    public function key(): mixed { return null; }
    public function next(): void {}
}
foreach (new LimitIterator(new IteratorIterator(new TracedRows)) as $row) {}
$limit = new LimitIterator(new ArrayIterator([1]));
try {
    $limit->seek(7);
} catch (OutOfBoundsException $e) {
    frames($e->getTrace());
}
var_dump(debug_backtrace());
--EXPECT--
TracedRows->rewind internal
IteratorIterator->rewind internal
LimitIterator->rewind from PHP
ArrayIterator->seek internal
LimitIterator->seek from PHP
array(0) {
}
