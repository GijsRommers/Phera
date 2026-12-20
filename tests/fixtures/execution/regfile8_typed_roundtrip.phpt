--TEST--
Typed calls preserve scalar values, widening, overflow and literal boolean errors
--FILE--
<?php
declare(strict_types=1);

final class Reader {
    public function relay(int|float|false|null $x): int|float|false|null {
        return $x;
    }
    public function number(float $x): float {
        return $x;
    }
}

function fromLocal(Reader $reader, $x) {
    $out = $reader->relay($x);
    $x = 0;
    return $out;
}
function asFloat($x): float { return $x; }
function limited($x): false|null { return $x; }

$r = new Reader;
foreach ([false, null, -7, 1 << 47, PHP_INT_MAX, 0.25, -0.0] as $v) {
    $result = fromLocal($r, $v);
    var_dump($result);
}
var_dump($r->number(42), asFloat(42), limited(null), limited(false));
foreach ([true, 0, '0'] as $bad) {
    try { limited($bad); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
try { fromLocal($r, true); } catch (TypeError $e) { echo get_class($e), "\n"; }

function plusOne($x) { return $x + 1; }
var_dump(plusOne((1 << 47) - 1), plusOne(PHP_INT_MAX) === (float) PHP_INT_MAX);

function takeString(string $x) {}
try { takeString(false); } catch (TypeError $e) {
    echo explode(', called in ', $e->getMessage())[0], "\n";
}
class BadString {
    public function __toString() { return true; }
}
try { echo new BadString; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
bool(false)
NULL
int(-7)
int(140737488355328)
int(9223372036854775807)
float(0.25)
float(-0)
float(42)
float(42)
NULL
bool(false)
limited(): Return value must be of type ?false, true returned
limited(): Return value must be of type ?false, int returned
limited(): Return value must be of type ?false, string returned
TypeError
int(140737488355328)
bool(true)
takeString(): Argument #1 ($x) must be of type string, false given
BadString::__toString(): Return value must be of type string, true returned
