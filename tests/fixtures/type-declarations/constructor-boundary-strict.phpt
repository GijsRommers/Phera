--TEST--
Constructor arguments and property stores widen integers independently
--FILE--
<?php
declare(strict_types=1);

class Measurements {
    public readonly float $distance;
    public int|float $rate;
    public function __construct(int $distance, float $rate, public int|float $unit, public ?float $default = 7) {
        $this->distance = $distance;
        $this->rate = $rate;
    }
}
function measure(int $n) {
    for ($i = 0; $i < $n; ++$i) {
        $m = new Measurements($i, 2, 3);
    }
    return $m;
}
$m = measure(1000);
var_dump($m->distance, $m->rate, $m->unit, $m->default);
$m = new Measurements(rate: 4, distance: 5, default: null, unit: 6.5);
var_dump($m->distance, $m->rate, $m->unit, $m->default);
try { $m->distance = 9; } catch (Error $e) { echo "readonly\n"; }

class Narrow {
    public int $n;
    public function __construct(float $n, public bool $ok = true) { $this->n = $n; }
}
class NeedsInt {
    public float $n;
    public function __construct(int $n) { $this->n = $n; }
}
try { new Narrow(3); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { new NeedsInt(4.0); } catch (TypeError $e) { echo "parameter\n"; }
--EXPECT--
float(999)
float(2)
int(3)
float(7)
float(5)
float(4)
float(6.5)
NULL
readonly
Cannot assign float to property Narrow::$n of type int
parameter
