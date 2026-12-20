--TEST--
Typed heap argument rollback leaves caller strings, arrays and objects intact
--FILE--
<?php
declare(strict_types=1);
class Payload {
    public int $weight = 10;
}
class OtherPayload extends Payload {}
class Receiver {
    function score(string $s, array $a, Payload $p, string $suffix): int {
        return strlen($s) + count($a) + $p->weight + strlen($suffix);
    }
    static function change(string $s, array $a, Payload $p, string $suffix): int {
        $a[] = $suffix;
        $s .= $suffix;
        return strlen($s) + count($a) + $p->weight;
    }
}
function runCalls($receiver, $text, $items, $object, $suffix) {
    $sum = 0;
    for ($i = 0; $i < 3000; ++$i) {
        $sum += $receiver->score($text, $items, $object, $suffix);
        $sum += Receiver::change($text, $items, $object, $suffix);
    }
    return $sum;
}
$r = new Receiver;
$s = str_repeat('ab', 7);
$ref =& $s;
$items = [2,3];
$other = new OtherPayload;
foreach ([[$other, $s], [new stdClass, $s], [$other, 123], [$other, $s]] as [$obj, $suffix]) {
    try { echo runCalls($r, $ref, $items, $obj, $suffix), "\n"; }
    catch (TypeError $e) { echo explode(', called in', $e->getMessage())[0], "\n"; }
}
echo $s, ' ', count($items), ' ', $other->weight, "\n";
--EXPECT--
243000
Receiver::score(): Argument #3 ($p) must be of type Payload, stdClass given
Receiver::score(): Argument #4 ($suffix) must be of type string, int given
243000
ababababababab 2 10
