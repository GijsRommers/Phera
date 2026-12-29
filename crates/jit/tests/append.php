<?php
function fillRange($a, $i, $limit) {
    for (; $i < $limit; $i++) {
        $a[] = $i;
    }
    return [$i, count($a), $a[0], $a[array_key_last($a)]];
}

function scaled(int $limit): array {
    $out = [];
    for ($i = 0; $i < $limit; $i++) {
        $out[] = $i * 3;
    }
    return $out;
}

class Record {
    public $item;
    function __construct($item = 9) { $this->item = $item; }
}
function pairOf($x) { return [$x, $x]; }
function viaName($x) { return pairOf($x); }

$xs = [];
for ($i = 0; $i < 300000; $i++) {
    $xs[] = $i;
}
echo count($xs), '/', $xs[65536], '/', $xs[299999], '/', $i, "\n";
$scaled = scaled(210000);
echo $scaled[0], '/', $scaled[99999], '/', $scaled[209999], "\n";
$copy = [88];
echo json_encode(fillRange($copy, -4, 190000)), '/', json_encode($copy), "\n";
$sum = 0;
$plus = fn($x) => $x + 2;
$alias = function ($n) use (&$sum) { $sum += $n; };
for ($j = 0; $j < 40; ++$j) {
    $record = new Record($plus($j));
    $alias(viaName($record->item)[1]);
}
echo $sum, '/', (new Record)->item, "\n";
$ref = 0;
$counter =& $ref;
$ys = [];
for (; $counter < 1000; $counter++) { $ys[] = $counter; }
echo count($ys), '/', $ref, "\n";
function testOverflow() {
    try {
        fillRange([PHP_INT_MAX => true], 0, 3);
    } catch (Error $e) {
        echo $e->getMessage(), '/', $e->getTrace()[0]['function'], "\n";
    }
}
testOverflow();

class Marker {
    public function __construct(public $id) {}
    public function __destruct() { echo "drop ", $this->id, "\n"; }
}
function replace($x) {
    $record = new Record(new Marker($x));
    $record->__construct(new Marker($x + 1));
    echo "after replacement\n";
}
replace(40);
function warnFrom($record) { return $record->missing; }
set_error_handler(function ($level, $message) use ($plus) {
    echo $level, '/', $message, '/', $plus(10), "\n";
    return true;
});
warnFrom(new Record());
restore_error_handler();
function invokeTwice($fn, $x) { return $fn($fn($x)); }
echo invokeTwice($plus, 12), "\n";
function forwardValue($x) { return possible($x); }
function forwardAlias(&$x) { return modify($x); }
if (isset($argv)) {
    function possible($x) { return $x * 3; }
    function modify(&$x) { $x++; return $x; }
}
$x = 6;
echo forwardValue(4), "/", forwardAlias($x), "/", $x, "\n";
