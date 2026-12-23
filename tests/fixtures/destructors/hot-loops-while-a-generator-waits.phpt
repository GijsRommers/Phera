--TEST--
hot-loops-while-a-generator-waits
--FILE--
<?php
function rows($name) { try { yield 1; yield 2; } finally { echo "finally $name\n"; } }
function started($name) { $rows = rows($name); $rows->current(); return $rows; }
function counting(int $n) { $held = new stdClass; for ($i = 0; $i < $n; $i++) { $held = $i % 300 == 299 ? started("held $i") : new stdClass; yield $i; } }
class Pool { public array $rows = []; public $one; function take($i) { $row = $this->rows[$i]; unset($this->rows[$i]); return $row; } }
function work(int $n) { $s = 0; $o = new Pool; for ($i = 0; $i < $n; $i++) { $o->one = [$i]; $s += $o->one[0]; } return $s; }
$waiting = started("waiting");
echo work(2000), "\n";
$pool = new Pool;
for ($i = 0; $i < 1000; $i++) { $pool->rows[$i] = $i % 333 == 0 ? started("pool $i") : new stdClass; }
for ($i = 0; $i < 1000; $i++) {
    $row = $pool->take($i);
    if ($i % 333 == 0) { echo "took $i\n"; }
    if ($i % 333 == 1) { echo "replaced $i\n"; }
}
foreach (counting(700) as $i) { if ($i % 300 < 1) { echo "at $i\n"; } }
for ($i = 0; $i < 900; $i++) { $pool->one = $i % 450 == 0 ? started("one $i") : null; if ($i % 450 == 1) { echo "one over $i\n"; } }
$waiting = null;
echo work(2000), "\nend\n";
--EXPECT--
1999000
took 0
finally pool 0
replaced 1
took 333
finally pool 333
replaced 334
took 666
finally pool 666
replaced 667
took 999
at 0
finally held 299
at 300
finally held 599
at 600
finally one 0
one over 1
finally one 450
one over 451
finally waiting
1999000
end
finally pool 999
