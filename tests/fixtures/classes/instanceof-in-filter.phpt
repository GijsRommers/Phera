--TEST--
Named instanceof on scalars, references and interface implementations in a callback
--FILE--
<?php
interface Marker {}
class Marked implements Marker {}
function matchesMarker(&$v) {
    if ($v instanceof Marker) return 'yes';
    return 'no';
}
function selectInstances() {
    $items = [null, 0, 'Marked', [], new stdClass, new Marked];
    foreach ($items as &$v) {
        echo matchesMarker($v), ',';
    }
    unset($v);
    echo "\n";
    $kept = array_filter($items, fn ($v) => $v instanceof Marker, ARRAY_FILTER_USE_BOTH);
    echo json_encode(array_keys($kept)), "\n";
}
selectInstances();
selectInstances();
--EXPECT--
no,no,no,no,no,yes,
[5]
no,no,no,no,no,yes,
[5]
