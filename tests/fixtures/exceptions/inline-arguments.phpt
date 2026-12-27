--TEST--
A deferred exception trace snapshots a live reference before the first read
--FILE--
<?php
class SnapshotException extends Exception {}
function snapshot(&$value) {
    $value[] = 1;
    $e = new SnapshotException();
    $value[] = 2;
    return $e;
}
function missing($value) {
    unset($value);
    return new SnapshotException();
}
function emptyFrame() {
    return new SnapshotException();
}

$value = [];
$e = snapshot($value);
echo str_contains($e->getTraceAsString(), 'snapshot(Array)') ? "array\n" : "missing\n";
$trace = $e->getTrace();
$trace[0]['args'][0][] = 3;
echo json_encode([$value, $trace[0]['args'], $e->getTrace()[0]['args']]), "\n";
echo json_encode([missing('a')->getTrace()[0]['args'], emptyFrame()->getTrace()[0]['args']]), "\n";
--EXPECT--
array
[[1,2],[[1,3]],[[1]]]
[[null],[]]
