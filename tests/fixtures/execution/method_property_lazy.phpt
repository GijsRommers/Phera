--TEST--
A warmed property calculation still initializes a lazy receiver on first read
--FILE--
<?php
class CounterValue {
    public int $n = 0;
    public function next(): int { return $this->n + 1; }
}
function sumNext(CounterValue $value) {
    $sum = 0;
    for ($i=0; $i<2000; ++$i) $sum += $value->next();
    return $sum;
}
function readNext(CounterValue $value) {
    try { echo $value->next(), "\n"; } finally {}
}
$r = new ReflectionClass(CounterValue::class);
$initializer = function ($o) { echo "init\n"; $o->n = 41; };
$ordinary = new CounterValue;
echo sumNext($ordinary), "\n";
echo sumNext($r->newLazyGhost($initializer)), "\n";
readNext($ordinary);
readNext($ordinary);
readNext($r->newLazyGhost($initializer));
--EXPECT--
2000
init
84000
1
1
init
42
